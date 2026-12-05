//! FFmpeg tabanlı araçlar: dönüştürme, kesme, hedef boyuta sıkıştırma, GIF, kare yakalama.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, State};

use crate::{
    deps,
    fsutil::{self, file_name, size_change, size_of},
    jobs::{Done, JobCtx, Jobs, Lane},
    proc::{self, Src},
    CmdResult, OrStr,
};

pub const AUDIO_FORMATS: &[&str] = &["mp3", "m4a", "aac", "wav", "flac", "ogg", "opus"];

#[cfg(windows)]
const NULL_DEV: &str = "NUL";
#[cfg(not(windows))]
const NULL_DEV: &str = "/dev/null";

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub vcodec: Option<String>,
    pub acodec: Option<String>,
    pub bitrate: u64,
    pub size: u64,
    pub has_video: bool,
    pub has_audio: bool,
}

pub async fn probe(app: &AppHandle, path: &Path) -> Result<MediaInfo> {
    let mut c = proc::cmd(&deps::require(app, "ffprobe")?);
    c.args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"]).arg(path);
    let out = c.output().await?;
    if !out.status.success() {
        bail!("{} okunamadı: {}", file_name(path), String::from_utf8_lossy(&out.stderr).trim());
    }
    let v: Value = serde_json::from_slice(&out.stdout)?;
    let num = |x: &Value| x.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| x.as_f64());
    let mut info = MediaInfo {
        duration: num(&v["format"]["duration"]).unwrap_or(0.0),
        bitrate: num(&v["format"]["bit_rate"]).unwrap_or(0.0) as u64,
        size: size_of(path),
        ..Default::default()
    };
    for s in v["streams"].as_array().into_iter().flatten() {
        match s["codec_type"].as_str() {
            Some("video") if !info.has_video && s["disposition"]["attached_pic"].as_i64() != Some(1) => {
                info.has_video = true;
                info.width = s["width"].as_u64().unwrap_or(0) as u32;
                info.height = s["height"].as_u64().unwrap_or(0) as u32;
                info.vcodec = s["codec_name"].as_str().map(String::from);
                if let Some((a, b)) = s["avg_frame_rate"].as_str().and_then(|r| r.split_once('/')) {
                    if let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
                        if b > 0.0 {
                            info.fps = a / b;
                        }
                    }
                }
                if info.duration == 0.0 {
                    info.duration = num(&s["duration"]).unwrap_or(0.0);
                }
            }
            Some("audio") if !info.has_audio => {
                info.has_audio = true;
                info.acodec = s["codec_name"].as_str().map(String::from);
            }
            _ => {}
        }
    }
    Ok(info)
}

#[tauri::command]
pub async fn media_probe(app: AppHandle, path: String) -> CmdResult<MediaInfo> {
    probe(&app, Path::new(&path)).await.s()
}

/// FFmpeg argüman listesi kurucu.
#[derive(Default)]
struct Args(Vec<OsString>);

impl Args {
    fn a(&mut self, s: impl Into<OsString>) -> &mut Self {
        self.0.push(s.into());
        self
    }
    fn all(&mut self, xs: &[&str]) -> &mut Self {
        self.0.extend(xs.iter().map(OsString::from));
        self
    }
}

/// FFmpeg'i çalıştırır, `-progress` çıktısından ilerleme hesaplar.
async fn ffmpeg(app: &AppHandle, ctx: &JobCtx, args: Args, dur: f64, range: (f64, f64)) -> Result<()> {
    let mut c = proc::cmd(&deps::require(app, "ffmpeg")?);
    c.args(["-hide_banner", "-nostdin", "-y", "-loglevel", "error", "-nostats", "-progress", "pipe:1"])
        .args(&args.0);
    let mut speed = String::new();
    proc::run(c, |src, line| {
        if src != Src::Out {
            return;
        }
        if let Some(v) = line.strip_prefix("speed=") {
            speed = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("out_time_us=") {
            if let (Ok(us), true) = (v.trim().parse::<f64>(), dur > 0.0) {
                let p = (us / 1e6 / dur).clamp(0.0, 1.0);
                let msg = if speed.is_empty() || speed == "N/A" {
                    format!("%{:.0}", p * 100.0)
                } else {
                    format!("%{:.0} · {speed}", p * 100.0)
                };
                ctx.progress(Some(range.0 + p * (range.1 - range.0)), Some(msg));
            }
        }
    })
    .await
}

/// Hata durumunda yarım kalan çıktıyı siler.
async fn with_cleanup<T>(out: &Path, fut: impl std::future::Future<Output = Result<T>>) -> Result<T> {
    let r = fut.await;
    if r.is_err() {
        let _ = tokio::fs::remove_file(out).await;
    }
    r
}

// ───────────────────────────── Dönüştürme ─────────────────────────────

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertOpts {
    inputs: Vec<String>,
    format: String,
    /// copy | high | balanced | small
    quality: String,
    max_height: Option<u32>,
    #[serde(default)]
    normalize: bool,
    output_dir: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Q {
    High,
    Balanced,
    Small,
}

fn pick<T>(q: Q, h: T, b: T, s: T) -> T {
    match q {
        Q::High => h,
        Q::Balanced => b,
        Q::Small => s,
    }
}

fn can_copy(fmt: &str, info: &MediaInfo) -> bool {
    let v = info.vcodec.as_deref().unwrap_or("");
    let a = info.acodec.as_deref().unwrap_or("none");
    match fmt {
        "mkv" => true,
        "mp4" | "mov" | "m4v" => {
            matches!(v, "h264" | "hevc" | "av1" | "mpeg4")
                && matches!(a, "aac" | "mp3" | "alac" | "ac3" | "eac3" | "opus" | "none")
        }
        "webm" => matches!(v, "vp8" | "vp9" | "av1") && matches!(a, "opus" | "vorbis" | "none"),
        "mp3" => a == "mp3",
        "m4a" | "aac" => a == "aac",
        "opus" => a == "opus",
        "ogg" => a == "vorbis" || a == "opus",
        "flac" => a == "flac",
        _ => false,
    }
}

fn audio_codec(a: &mut Args, fmt: &str, q: Q) {
    match fmt {
        "mp3" => a.all(&["-c:a", "libmp3lame", "-q:a", pick(q, "0", "2", "5")]),
        "m4a" | "aac" | "mp4" | "mov" | "m4v" | "mkv" => a.all(&["-c:a", "aac", "-b:a", pick(q, "256k", "192k", "128k")]),
        "wav" => a.all(&["-c:a", "pcm_s16le"]),
        "flac" => a.all(&["-c:a", "flac", "-compression_level", "8"]),
        "ogg" => a.all(&["-c:a", "libvorbis", "-q:a", pick(q, "8", "6", "4")]),
        "opus" | "webm" => a.all(&["-c:a", "libopus", "-b:a", pick(q, "160k", "128k", "96k")]),
        "avi" => a.all(&["-c:a", "libmp3lame", "-q:a", pick(q, "0", "2", "5")]),
        _ => a,
    };
}

#[tauri::command]
pub fn media_convert(app: AppHandle, jobs: State<'_, Jobs>, opts: ConvertOpts) -> CmdResult<Vec<String>> {
    deps::require(&app, "ffmpeg").s()?;
    let mut ids = Vec::new();
    for input in opts.inputs.clone() {
        let (app, o) = (app.clone(), opts.clone());
        let title = file_name(Path::new(&input));
        ids.push(jobs.spawn("convert-media", title, Lane::Cpu, move |ctx| async move {
            convert_one(&app, &ctx, PathBuf::from(input), o).await
        }));
    }
    Ok(ids)
}

async fn convert_one(app: &AppHandle, ctx: &JobCtx, input: PathBuf, o: ConvertOpts) -> Result<Done> {
    let info = probe(app, &input).await?;
    let fmt = o.format.to_ascii_lowercase();
    let audio_only = AUDIO_FORMATS.contains(&fmt.as_str());
    if audio_only && !info.has_audio {
        bail!("Bu dosyada ses parçası yok");
    }
    if !audio_only && !info.has_video {
        bail!("Bu dosyada görüntü yok — bir ses formatı seçin");
    }

    let scale = o.max_height.filter(|&h| h > 0 && (info.height == 0 || h < info.height));
    let mut copy = o.quality == "copy" && scale.is_none() && !o.normalize && can_copy(&fmt, &info);
    let q = match o.quality.as_str() {
        "high" => Q::High,
        "small" => Q::Small,
        _ => Q::Balanced,
    };
    // Kayıpsız formatlarda kopyalama kontrolü gereksiz
    if fmt == "wav" {
        copy = false;
    }

    let dir = fsutil::out_dir(&o.output_dir, Some(&input))?;
    let out = fsutil::reserve(&dir, &fsutil::stem(&input), &fmt)?;

    let mut a = Args::default();
    a.a("-i").a(&input);
    if audio_only {
        a.all(&["-vn", "-map", "0:a:0", "-map_metadata", "0"]);
        if copy {
            a.all(&["-c:a", "copy"]);
        } else {
            audio_codec(&mut a, &fmt, q);
        }
    } else {
        a.all(&["-map", "0:v:0", "-map", "0:a?", "-map_metadata", "0"]);
        if copy {
            a.all(&["-c", "copy"]);
        } else {
            match fmt.as_str() {
                "webm" => {
                    a.all(&["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", pick(q, "28", "33", "38")]);
                    a.all(&["-row-mt", "1", "-deadline", "good", "-cpu-used", pick(q, "2", "3", "4")]);
                }
                "avi" => {
                    a.all(&["-c:v", "mpeg4", "-q:v", pick(q, "2", "4", "7")]);
                }
                _ => {
                    a.all(&["-c:v", "libx264", "-preset", pick(q, "slow", "medium", "medium")]);
                    a.all(&["-crf", pick(q, "18", "23", "28"), "-pix_fmt", "yuv420p"]);
                }
            }
            if let Some(h) = scale {
                a.a("-vf").a(format!("scale=-2:{h}:flags=lanczos"));
            }
            audio_codec(&mut a, &fmt, q);
        }
        if matches!(fmt.as_str(), "mp4" | "mov" | "m4v") {
            a.all(&["-movflags", "+faststart"]);
        }
    }
    if o.normalize && info.has_audio && !copy {
        a.a("-af").a("loudnorm=I=-16:TP=-1.5:LRA=11");
    }
    a.a(&out);

    with_cleanup(&out, ffmpeg(app, ctx, a, info.duration, (0.0, 1.0))).await?;
    let mut msg = size_change(info.size, size_of(&out));
    if copy {
        msg.push_str(" · yeniden kodlamadan");
    }
    Ok(Done::files([&out]).with_msg(msg))
}

// ───────────────────────────── Kesme ─────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimOpts {
    input: String,
    start: f64,
    end: f64,
    /// Kare hassasiyetinde (yeniden kodlayarak) kes
    precise: bool,
    output_dir: Option<String>,
}

#[tauri::command]
pub fn media_trim(app: AppHandle, jobs: State<'_, Jobs>, opts: TrimOpts) -> CmdResult<String> {
    deps::require(&app, "ffmpeg").s()?;
    if opts.end <= opts.start {
        return Err("Bitiş zamanı başlangıçtan sonra olmalı".into());
    }
    let title = file_name(Path::new(&opts.input));
    Ok(jobs.spawn("video-trim", title, Lane::Cpu, move |ctx| async move {
        let input = PathBuf::from(&opts.input);
        let info = probe(&app, &input).await?;
        let dur = opts.end - opts.start;
        let src_ext = fsutil::ext_lower(&input);
        let ext = if opts.precise && info.has_video { "mp4".to_string() } else { src_ext };
        let dir = fsutil::out_dir(&opts.output_dir, Some(&input))?;
        let out = fsutil::reserve(&dir, &format!("{}_kesit", fsutil::stem(&input)), &ext)?;

        let mut a = Args::default();
        a.a("-ss").a(format!("{:.3}", opts.start)).a("-i").a(&input).a("-t").a(format!("{dur:.3}"));
        a.all(&["-map", "0:v:0?", "-map", "0:a?", "-map_metadata", "0"]);
        if !opts.precise {
            a.all(&["-c", "copy", "-avoid_negative_ts", "make_zero"]);
        } else if info.has_video {
            a.all(&["-c:v", "libx264", "-preset", "fast", "-crf", "18", "-pix_fmt", "yuv420p"]);
            a.all(&["-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"]);
        }
        a.a(&out);
        with_cleanup(&out, ffmpeg(&app, &ctx, a, dur, (0.0, 1.0))).await?;
        Ok(Done::files([&out]).with_msg(format!("{} kesit · {}", fmt_time(dur), fsutil::human(size_of(&out)))))
    }))
}

fn fmt_time(s: f64) -> String {
    let t = s.max(0.0);
    let (h, m, sec) = ((t / 3600.0) as u64, ((t % 3600.0) / 60.0) as u64, t % 60.0);
    if h > 0 { format!("{h}:{m:02}:{sec:04.1}") } else { format!("{m}:{sec:04.1}") }
}

/// Belirli bir andaki kareyi PNG olarak kaydeder.
#[tauri::command]
pub async fn media_frame(app: AppHandle, path: String, time: f64, output_dir: Option<String>) -> CmdResult<String> {
    async {
        let input = PathBuf::from(&path);
        let dir = fsutil::out_dir(&output_dir, Some(&input))?;
        let stem = format!("{}_kare_{}", fsutil::stem(&input), fmt_time(time).replace([':', '.'], "-"));
        let out = fsutil::reserve(&dir, &stem, "png")?;
        let mut c = proc::cmd(&deps::require(&app, "ffmpeg")?);
        c.args(["-hide_banner", "-nostdin", "-y", "-loglevel", "error", "-ss"])
            .arg(format!("{time:.3}"))
            .arg("-i")
            .arg(&input)
            .args(["-frames:v", "1", "-update", "1"])
            .arg(&out);
        if let Err(e) = proc::run(c, |_, _| {}).await {
            let _ = std::fs::remove_file(&out);
            return Err(e);
        }
        Ok(out.to_string_lossy().into_owned())
    }
    .await
    .s()
}

// ───────────────────────────── Hedef boyuta sıkıştırma ─────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressOpts {
    input: String,
    target_mb: f64,
    max_height: Option<u32>,
    output_dir: Option<String>,
}

#[tauri::command]
pub fn media_compress(app: AppHandle, jobs: State<'_, Jobs>, opts: CompressOpts) -> CmdResult<String> {
    deps::require(&app, "ffmpeg").s()?;
    let title = file_name(Path::new(&opts.input));
    Ok(jobs.spawn("video-compress", title, Lane::Cpu, move |ctx| async move {
        let input = PathBuf::from(&opts.input);
        let info = probe(&app, &input).await?;
        if !info.has_video {
            bail!("Bu dosyada görüntü yok");
        }
        if info.duration <= 0.0 {
            bail!("Video süresi okunamadı");
        }
        // Konteyner payı için %4 boşluk bırak
        let total_k = opts.target_mb * 8192.0 / info.duration * 0.96;
        let audio_k = if !info.has_audio {
            0.0
        } else if total_k < 400.0 {
            48.0
        } else if total_k < 1000.0 {
            96.0
        } else {
            128.0
        };
        let video_k = total_k - audio_k;
        if video_k < 60.0 {
            let min_mb = (60.0 + audio_k) * info.duration / 8192.0 / 0.96;
            bail!("Hedef boyut bu uzunluktaki video için çok küçük (en az ~{min_mb:.1} MB)");
        }
        // Düşük bitrate'te çözünürlüğü otomatik düşür: daha az piksel = daha net görüntü
        let auto_h = if video_k < 400.0 {
            480
        } else if video_k < 1200.0 {
            720
        } else if video_k < 3500.0 {
            1080
        } else {
            u32::MAX
        };
        let h = opts.max_height.filter(|&h| h > 0).unwrap_or(auto_h).min(auto_h);
        let scale = (info.height > h).then_some(h);

        let tmp = std::env::temp_dir().join(format!("toolbox-2pass-{}", ctx.id));
        tokio::fs::create_dir_all(&tmp).await?;
        let log = tmp.join("pass");
        let dir = fsutil::out_dir(&opts.output_dir, Some(&input))?;
        let out = fsutil::reserve(&dir, &format!("{}_sikistirilmis", fsutil::stem(&input)), "mp4")?;

        let base = |a: &mut Args, pass: &str| {
            a.a("-i").a(&input).all(&["-map", "0:v:0", "-c:v", "libx264", "-preset", "medium"]);
            a.a("-b:v").a(format!("{video_k:.0}k"));
            a.a("-maxrate").a(format!("{:.0}k", video_k * 1.5)).a("-bufsize").a(format!("{:.0}k", video_k * 2.0));
            // ":v" şart: yoksa FFmpeg iki geçişi ses akışına da uygular ve olmayan log dosyasını arar
            a.all(&["-pix_fmt", "yuv420p", "-pass:v", pass, "-passlogfile:v"]).a(&log);
            if let Some(h) = scale {
                a.a("-vf").a(format!("scale=-2:{h}:flags=lanczos"));
            }
        };

        let res = with_cleanup(&out, async {
            let mut p1 = Args::default();
            base(&mut p1, "1");
            p1.all(&["-an", "-f", "null", NULL_DEV]);
            ffmpeg(&app, &ctx, p1, info.duration, (0.0, 0.45)).await?;

            let mut p2 = Args::default();
            base(&mut p2, "2");
            if info.has_audio {
                p2.all(&["-map", "0:a:0", "-c:a", "aac"]).a("-b:a").a(format!("{audio_k:.0}k"));
            }
            p2.all(&["-movflags", "+faststart"]).a(&out);
            ffmpeg(&app, &ctx, p2, info.duration, (0.45, 1.0)).await
        })
        .await;
        let _ = tokio::fs::remove_dir_all(&tmp).await;
        res?;

        let mut msg = size_change(info.size, size_of(&out));
        if let Some(h) = scale {
            msg.push_str(&format!(" · {h}p"));
        }
        Ok(Done::files([&out]).with_msg(msg))
    }))
}

// ───────────────────────────── GIF ─────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GifOpts {
    input: String,
    start: f64,
    duration: f64,
    fps: u32,
    /// 0 = orijinal genişlik
    width: u32,
    output_dir: Option<String>,
}

#[tauri::command]
pub fn media_gif(app: AppHandle, jobs: State<'_, Jobs>, opts: GifOpts) -> CmdResult<String> {
    deps::require(&app, "ffmpeg").s()?;
    let title = file_name(Path::new(&opts.input));
    Ok(jobs.spawn("gif", title, Lane::Cpu, move |ctx| async move {
        let input = PathBuf::from(&opts.input);
        let dir = fsutil::out_dir(&opts.output_dir, Some(&input))?;
        let out = fsutil::reserve(&dir, &fsutil::stem(&input), "gif")?;
        let fps = opts.fps.clamp(1, 50);
        let scale = if opts.width > 0 { format!(",scale={}:-1:flags=lanczos", opts.width) } else { String::new() };
        // Tek geçişte en uygun palet: renk bantlaşmasını ve dosya boyutunu azaltır
        let filter = format!(
            "[0:v]fps={fps}{scale},split[a][b];[a]palettegen=max_colors=256:stats_mode=diff[p];[b][p]paletteuse=dither=sierra2_4a:diff_mode=rectangle"
        );
        let mut a = Args::default();
        a.a("-ss").a(format!("{:.3}", opts.start)).a("-t").a(format!("{:.3}", opts.duration));
        a.a("-i").a(&input).a("-filter_complex").a(filter).all(&["-loop", "0"]).a(&out);
        with_cleanup(&out, ffmpeg(&app, &ctx, a, opts.duration, (0.0, 1.0))).await?;
        Ok(Done::files([&out]).with_msg(fsutil::human(size_of(&out))))
    }))
}
