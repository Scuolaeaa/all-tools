//! İndirme araçları: yt-dlp (video/ses), gallery-dl (fotoğraf/galeri), küçük resim (thumbnail).

use std::{path::PathBuf, sync::LazyLock, time::Duration};

use anyhow::{anyhow, bail, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, State};

use crate::{
    deps,
    fsutil::{self, human},
    images,
    jobs::{Done, JobCtx, Jobs, Lane},
    net, proc, CmdResult, OrStr,
};

fn cookie_args(c: &mut tokio::process::Command, cookies: &Option<String>) {
    if let Some(b) = cookies.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        c.arg("--cookies-from-browser").arg(b);
    }
}

async fn ytdlp_json(app: &AppHandle, url: &str, cookies: &Option<String>, extra: &[&str]) -> Result<Value> {
    let mut c = proc::cmd(&deps::require(app, "yt-dlp")?);
    c.args(["-J", "--no-warnings", "--encoding", "utf-8"]).args(extra);
    cookie_args(&mut c, cookies);
    c.arg("--").arg(url);
    let out = tokio::time::timeout(Duration::from_secs(90), c.output())
        .await
        .map_err(|_| anyhow!("Zaman aşımı: bağlantı bilgisi alınamadı"))??;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("{}", proc::error_summary(err.lines()));
    }
    serde_json::from_slice(&out.stdout).context("yt-dlp çıktısı okunamadı")
}

// ───────────────────────────── Bağlantı bilgisi ─────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UrlInfo {
    title: String,
    thumbnail: Option<String>,
    duration: Option<f64>,
    uploader: Option<String>,
    site: Option<String>,
    is_playlist: bool,
    entries: Option<u64>,
    heights: Vec<u32>,
    webpage_url: String,
    has_video: bool,
}

#[tauri::command]
pub async fn url_info(app: AppHandle, url: String, cookies: Option<String>) -> CmdResult<UrlInfo> {
    async {
        let v = ytdlp_json(&app, url.trim(), &cookies, &["--flat-playlist", "--no-playlist"]).await?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from);

        let mut heights: Vec<u32> = v["formats"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["vcodec"].as_str() != Some("none"))
            .filter_map(|f| f["height"].as_u64())
            .map(|h| h as u32)
            .filter(|&h| h >= 144)
            .collect();
        heights.sort_unstable_by(|a, b| b.cmp(a));
        heights.dedup();

        let thumbnail = s("thumbnail").or_else(|| {
            v["thumbnails"].as_array().and_then(|t| t.last()).and_then(|t| t["url"].as_str()).map(String::from)
        });
        let is_playlist = v["_type"].as_str() == Some("playlist");
        let has_formats = v["formats"].as_array().is_some_and(|f| !f.is_empty());

        Ok::<_, anyhow::Error>(UrlInfo {
            title: s("title").unwrap_or_else(|| "Başlıksız".into()),
            thumbnail,
            duration: v["duration"].as_f64(),
            uploader: s("uploader").or_else(|| s("channel")).or_else(|| s("uploader_id")),
            site: s("extractor_key").or_else(|| s("ie_key")),
            is_playlist,
            entries: v["playlist_count"]
                .as_u64()
                .or_else(|| v["entries"].as_array().map(|e| e.len() as u64)),
            has_video: is_playlist || !has_formats || !heights.is_empty(),
            heights,
            webpage_url: s("webpage_url").unwrap_or(url),
        })
    }
    .await
    .s()
}

// ───────────────────────────── Video / Ses indirme ─────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DlOpts {
    url: String,
    /// video | audio
    mode: String,
    /// En fazla yükseklik (ör. 1080). None = en iyi
    quality: Option<u32>,
    /// mp4 | mkv | webm
    container: String,
    /// mp3 | m4a | opus | flac | wav
    audio_format: String,
    playlist: bool,
    subtitles: bool,
    metadata: bool,
    cookies: Option<String>,
    output_dir: Option<String>,
    title: Option<String>,
}

fn fmt_eta(s: u64) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn parse_progress(ctx: &JobCtx, rest: &str) {
    let p: Vec<Option<f64>> = rest.split_whitespace().map(|s| s.parse::<f64>().ok()).collect();
    let g = |i: usize| p.get(i).copied().flatten();
    let (done, total, speed, eta, idx, count) = (g(0), g(1).or(g(2)), g(3), g(4), g(5), g(6));

    let frac = match (done, total) {
        (Some(d), Some(t)) if t > 0.0 => Some((d / t).min(1.0)),
        _ => None,
    };
    let overall = match (frac, idx, count) {
        (Some(f), Some(i), Some(n)) if n > 1.0 => Some(((i - 1.0) + f) / n),
        (f, ..) => f,
    };
    let mut parts = Vec::new();
    if let (Some(i), Some(n)) = (idx, count) {
        if n > 1.0 {
            parts.push(format!("{}/{}", i as u64, n as u64));
        }
    }
    if let Some(d) = done {
        parts.push(match total {
            Some(t) => format!("{} / {}", human(d as u64), human(t as u64)),
            None => human(d as u64),
        });
    }
    if let Some(s) = speed {
        parts.push(format!("{}/sn", human(s as u64)));
    }
    if let Some(e) = eta {
        parts.push(format!("{} kaldı", fmt_eta(e as u64)));
    }
    if frac.is_some_and(|f| f >= 1.0) {
        parts = vec!["İşleniyor…".into()];
    }
    ctx.progress(overall, Some(parts.join(" · ")));
}

#[tauri::command]
pub fn download_media(app: AppHandle, jobs: State<'_, Jobs>, opts: DlOpts) -> CmdResult<String> {
    let ytdlp = deps::require(&app, "yt-dlp").s()?;
    let title = opts.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| opts.url.clone());
    let tool = if opts.mode == "audio" { "download-audio" } else { "download-media" };

    Ok(jobs.spawn(tool, title, Lane::Net, move |ctx| async move {
        let dir = fsutil::out_dir(&opts.output_dir, None)?;
        let ffmpeg = deps::find(&app, "ffmpeg");
        let audio = opts.mode == "audio";

        let mut c = proc::cmd(&ytdlp);
        c.args(["--newline", "--no-colors", "--encoding", "utf-8", "--no-mtime", "--progress"]);
        // Parçalı (DASH/HLS) akışlarda paralel indirme: belirgin hız artışı
        c.args(["--concurrent-fragments", "4"]);
        c.arg("--progress-template").arg(
            "download:@@P %(progress.downloaded_bytes)s %(progress.total_bytes)s %(progress.total_bytes_estimate)s \
             %(progress.speed)s %(progress.eta)s %(info.playlist_index)s %(info.playlist_count)s",
        );
        c.arg("--print").arg("after_move:@@F %(filepath)s");
        c.arg("-P").arg(&dir);
        c.arg("-o").arg(if opts.playlist {
            "%(playlist_title,playlist_id)s/%(playlist_index)03d - %(title).150B.%(ext)s"
        } else {
            "%(title).150B.%(ext)s"
        });
        c.arg(if opts.playlist { "--yes-playlist" } else { "--no-playlist" });
        if let Some(f) = &ffmpeg {
            c.arg("--ffmpeg-location").arg(f.parent().unwrap_or(f));
        }
        cookie_args(&mut c, &opts.cookies);

        if audio {
            if ffmpeg.is_some() {
                c.args(["-f", "ba/b", "-x", "--audio-quality", "0", "--audio-format"]).arg(&opts.audio_format);
                if opts.metadata {
                    c.arg("--embed-metadata");
                    if opts.audio_format != "wav" {
                        c.arg("--embed-thumbnail");
                    }
                }
            } else {
                c.args(["-f", "ba[ext=m4a]/ba/b"]);
            }
        } else {
            let res = opts.quality.map(|q| format!("res:{q}")).unwrap_or_else(|| "res".into());
            if ffmpeg.is_some() {
                // Aynı çözünürlükte en uyumlu kodek tercih edilir (mp4 → H.264/AAC)
                let sort = match opts.container.as_str() {
                    "webm" => format!("{res},vcodec:vp9,acodec:opus"),
                    "mp4" => format!("{res},vcodec:h264,acodec:aac"),
                    _ => res,
                };
                c.args(["-f", "bv*+ba/b", "-S"]).arg(&sort);
                c.arg("--merge-output-format").arg(&opts.container);
                if opts.container != "webm" {
                    c.arg("--remux-video").arg(&opts.container);
                }
                if opts.metadata {
                    c.args(["--embed-metadata", "--embed-chapters"]);
                    if opts.container != "webm" {
                        c.arg("--embed-thumbnail");
                    }
                }
                if opts.subtitles {
                    c.args(["--write-subs", "--sub-langs", "tr.*,tr,en.*,en", "--embed-subs"]);
                }
            } else {
                // FFmpeg yoksa birleştirme gerekmeyen tek dosya
                c.args(["-f", "b", "-S"]).arg(&res);
            }
        }
        c.arg("--").arg(&opts.url);

        let mut files: Vec<String> = Vec::new();
        proc::run(c, |_, line| {
            if let Some(rest) = line.strip_prefix("@@P ") {
                parse_progress(&ctx, rest);
            } else if let Some(f) = line.strip_prefix("@@F ") {
                files.push(f.trim().to_string());
            }
        })
        .await?;

        let size: u64 = files.iter().map(|f| fsutil::size_of(std::path::Path::new(f))).sum();
        let msg = match files.len() {
            0 => "Zaten indirilmiş olabilir".to_string(),
            1 => human(size),
            n => format!("{n} dosya · {}", human(size)),
        };
        let mut done = Done::files(&files).with_msg(msg);
        if ffmpeg.is_none() {
            done.message = Some(format!("{} · FFmpeg olmadığı için en yüksek kalite seçilemedi", done.message.unwrap_or_default()));
        }
        Ok(done)
    }))
}

// ───────────────────────────── Fotoğraf / galeri ─────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryOpts {
    url: String,
    cookies: Option<String>,
    output_dir: Option<String>,
}

#[tauri::command]
pub fn download_gallery(app: AppHandle, jobs: State<'_, Jobs>, opts: GalleryOpts) -> CmdResult<String> {
    let gdl = deps::require(&app, "gallery-dl").s()?;
    let title = opts.url.clone();
    Ok(jobs.spawn("download-gallery", title, Lane::Net, move |ctx| async move {
        let dir = fsutil::out_dir(&opts.output_dir, None)?;
        let mut c = proc::cmd(&gdl);
        c.arg("--dest").arg(&dir);
        cookie_args(&mut c, &opts.cookies);
        c.arg("--").arg(opts.url.trim());

        let mut files: Vec<String> = Vec::new();
        let res = proc::run(c, |src, line| {
            if src != proc::Src::Out {
                return;
            }
            // gallery-dl indirilen dosyanın yolunu yazar; atlananlar "# " ile başlar
            let path = line.strip_prefix("# ").unwrap_or(line).trim();
            if std::path::Path::new(path).is_absolute() {
                files.push(path.to_string());
                ctx.progress(None, Some(format!("{} dosya", files.len())));
            }
        })
        .await;

        match res {
            Err(e) if files.is_empty() => Err(e),
            Err(e) => Ok(Done::files(&files).with_msg(format!("{} dosya · bazı öğeler alınamadı: {e:#}", files.len()))),
            Ok(()) if files.is_empty() => bail!("Bu bağlantıda indirilebilir görsel bulunamadı"),
            Ok(()) => {
                let size: u64 = files.iter().map(|f| fsutil::size_of(std::path::Path::new(f))).sum();
                Ok(Done::files(&files).with_msg(format!("{} dosya · {}", files.len(), human(size))))
            }
        }
    }))
}

// ───────────────────────────── Küçük resim ─────────────────────────────

#[derive(Serialize)]
pub struct Thumb {
    url: String,
    width: Option<u32>,
    height: Option<u32>,
    label: String,
}

static YT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:youtu\.be/|youtube(?:-nocookie)?\.com/(?:watch\?(?:.*&)?v=|shorts/|embed/|live/|v/))([A-Za-z0-9_-]{11})")
        .unwrap()
});

pub fn youtube_id(url: &str) -> Option<String> {
    let url = url.trim();
    if url.len() == 11 && url.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Some(url.to_string());
    }
    YT_ID.captures(url).map(|c| c[1].to_string())
}

#[tauri::command]
pub async fn thumb_lookup(app: AppHandle, url: String) -> CmdResult<Vec<Thumb>> {
    async {
        let url = url.trim();
        if let Some(id) = youtube_id(url) {
            let cands = [
                ("maxresdefault", "En yüksek", 1280, 720),
                ("sddefault", "SD", 640, 480),
                ("hqdefault", "Yüksek", 480, 360),
                ("mqdefault", "Orta", 320, 180),
            ];
            let checks = cands.iter().map(|&(n, l, w, h)| {
                let u = format!("https://i.ytimg.com/vi/{id}/{n}.jpg");
                async move {
                    let ok = net::client().head(&u).send().await.map(|r| r.status().is_success()).unwrap_or(false);
                    ok.then(|| Thumb { url: u, width: Some(w), height: Some(h), label: format!("{l} · {w}×{h}") })
                }
            });
            let list: Vec<Thumb> = futures_util::future::join_all(checks).await.into_iter().flatten().collect();
            if !list.is_empty() {
                return Ok(list);
            }
        }

        let v = ytdlp_json(&app, url, &None, &["--no-playlist", "--skip-download"]).await?;
        let mut list: Vec<Thumb> = v["thumbnails"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| {
                let u = t["url"].as_str()?.to_string();
                let (w, h) = (t["width"].as_u64().map(|x| x as u32), t["height"].as_u64().map(|x| x as u32));
                let label = match (w, h) {
                    (Some(w), Some(h)) => format!("{w}×{h}"),
                    _ => "Kapak görseli".into(),
                };
                Some(Thumb { url: u, width: w, height: h, label })
            })
            .collect();
        if let Some(main) = v["thumbnail"].as_str() {
            if !list.iter().any(|t| t.url == main) {
                list.push(Thumb { url: main.into(), width: None, height: None, label: "Ana kapak".into() });
            }
        }
        list.sort_by_key(|t| std::cmp::Reverse(t.width.unwrap_or(10_000)));
        list.dedup_by(|a, b| a.url == b.url);
        list.truncate(8);
        if list.is_empty() {
            bail!("Bu bağlantı için küçük resim bulunamadı");
        }
        Ok(list)
    }
    .await
    .s()
}

#[tauri::command]
pub async fn save_image_url(url: String, format: String, name: Option<String>, output_dir: Option<String>) -> CmdResult<String> {
    async {
        let bytes = net::client().get(&url).send().await?.error_for_status()?.bytes().await?.to_vec();
        let dir = fsutil::out_dir(&output_dir, None)?;
        let stem = name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "kucuk-resim".into());
        tokio::task::spawn_blocking(move || -> Result<String> {
            let path: PathBuf = if format == "original" {
                let ext = image::guess_format(&bytes)
                    .ok()
                    .and_then(|f| f.extensions_str().first().copied())
                    .unwrap_or("jpg");
                let p = fsutil::reserve(&dir, &stem, ext)?;
                std::fs::write(&p, &bytes)?;
                p
            } else {
                let fmt = images::Fmt::parse(&format).ok_or_else(|| anyhow!("Bilinmeyen format: {format}"))?;
                let img = image::load_from_memory(&bytes).context("Görsel çözülemedi")?;
                let p = fsutil::reserve(&dir, &stem, fmt.ext())?;
                images::save(&img, &p, fmt, 95)?;
                p
            };
            Ok(path.to_string_lossy().into_owned())
        })
        .await?
    }
    .await
    .s()
}

#[cfg(test)]
mod tests {
    use super::youtube_id;

    #[test]
    fn parses_youtube_ids() {
        for u in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ?si=abc",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://m.youtube.com/watch?feature=share&v=dQw4w9WgXcQ",
            "https://music.youtube.com/watch?v=dQw4w9WgXcQ&list=RD",
            "dQw4w9WgXcQ",
        ] {
            assert_eq!(youtube_id(u).as_deref(), Some("dQw4w9WgXcQ"), "{u}");
        }
        assert_eq!(youtube_id("https://vimeo.com/123"), None);
    }
}
