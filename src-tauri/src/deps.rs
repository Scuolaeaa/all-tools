//! Harici bileşenler (FFmpeg, yt-dlp, gallery-dl): bulma, sürüm okuma, tek tıkla kurma/güncelleme.

use std::{
    env::consts::{EXE_SUFFIX, OS},
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::{
    jobs::{Done, Jobs, Lane},
    net, proc, CmdResult, OrStr,
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Dep {
    #[serde(rename = "ffmpeg")]
    Ffmpeg,
    #[serde(rename = "yt-dlp")]
    YtDlp,
    #[serde(rename = "gallery-dl")]
    GalleryDl,
}

impl Dep {
    pub const ALL: [Dep; 3] = [Dep::Ffmpeg, Dep::YtDlp, Dep::GalleryDl];

    pub fn bin(self) -> &'static str {
        match self {
            Dep::Ffmpeg => "ffmpeg",
            Dep::YtDlp => "yt-dlp",
            Dep::GalleryDl => "gallery-dl",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Dep::Ffmpeg => "FFmpeg",
            Dep::YtDlp => "yt-dlp",
            Dep::GalleryDl => "gallery-dl",
        }
    }

    fn url(self) -> Result<&'static str> {
        Ok(match (self, OS) {
            (Dep::Ffmpeg, "windows") => {
                "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"
            }
            (Dep::YtDlp, "windows") => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
            (Dep::YtDlp, "macos") => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos",
            (Dep::YtDlp, "linux") => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux",
            // Gerçek adres kurulum anında GitHub API ile bulunur (bkz. resolve_url)
            (Dep::GalleryDl, "windows" | "linux" | "macos") => "github:mikf/gallery-dl",
            _ => bail!("{} bu işletim sisteminde otomatik kurulamıyor; paket yöneticinizle kurun.", self.label()),
        })
    }

    /// İndirme adresini çözer. gallery-dl her sürümde derlenmiş dosya yayınlamadığından,
    /// dosyası olan en yeni resmî sürüm seçilir; yoksa projenin resmî build deposuna düşülür.
    async fn resolve_url(self) -> Result<String> {
        let url = self.url()?;
        if !url.starts_with("github:") {
            return Ok(url.to_string());
        }
        let (asset, fallback) = match OS {
            "windows" => ("gallery-dl.exe", "gallery-dl_windows.exe"),
            "macos" => ("", "gallery-dl_macos"),
            _ => ("gallery-dl.bin", "gallery-dl_linux"),
        };
        if !asset.is_empty() {
            if let Ok(Some(u)) = latest_asset("mikf/gallery-dl", asset).await {
                return Ok(u);
            }
        }
        Ok(format!("https://github.com/gdl-org/builds/releases/latest/download/{fallback}"))
    }
}

/// Belirtilen dosyayı içeren en yeni (ön sürüm olmayan) GitHub sürümünün indirme adresi.
async fn latest_asset(repo: &str, asset: &str) -> Result<Option<String>> {
    let body = net::client()
        .get(format!("https://api.github.com/repos/{repo}/releases?per_page=40"))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let releases: serde_json::Value = serde_json::from_slice(&body)?;
    Ok(releases
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["prerelease"].as_bool() != Some(true) && r["draft"].as_bool() != Some(true))
        .flat_map(|r| r["assets"].as_array().into_iter().flatten())
        .find(|a| a["name"].as_str() == Some(asset))
        .and_then(|a| a["browser_download_url"].as_str())
        .map(String::from))
}

pub fn app_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("toolbox"))
}

pub fn bin_dir(app: &AppHandle) -> PathBuf {
    app_dir(app).join("bin")
}

/// Önce uygulamanın kendi kopyası, yoksa PATH.
pub fn find(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let local = bin_dir(app).join(format!("{name}{EXE_SUFFIX}"));
    if local.is_file() {
        return Some(local);
    }
    which::which(name).ok()
}

pub fn require(app: &AppHandle, name: &str) -> Result<PathBuf> {
    find(app, name).ok_or_else(|| {
        anyhow!("{name} bulunamadı. Ayarlar → Bileşenler bölümünden tek tıkla kurabilirsiniz.")
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepStatus {
    id: Dep,
    name: &'static str,
    installed: bool,
    path: Option<String>,
    version: Option<String>,
    managed: bool,
}

async fn version_of(path: &Path, dep: Dep) -> Option<String> {
    let mut c = proc::cmd(path);
    c.arg(if dep == Dep::Ffmpeg { "-version" } else { "--version" });
    let out = tokio::time::timeout(Duration::from_secs(10), c.output()).await.ok()?.ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    let line = s.lines().next()?.trim();
    Some(match dep {
        // "ffmpeg version N-118000-g1234 Copyright ..." → "N-118000-g1234"
        Dep::Ffmpeg => line.split_whitespace().nth(2).unwrap_or(line).to_string(),
        _ => line.to_string(),
    })
}

#[tauri::command]
pub async fn deps_status(app: AppHandle) -> CmdResult<Vec<DepStatus>> {
    let futs = Dep::ALL.iter().map(|&d| {
        let app = app.clone();
        async move {
            let mut path = find(&app, d.bin());
            if d == Dep::Ffmpeg && find(&app, "ffprobe").is_none() {
                path = None;
            }
            let version = match &path {
                Some(p) => version_of(p, d).await,
                None => None,
            };
            let managed = path.as_ref().is_some_and(|p| p.starts_with(bin_dir(&app)));
            DepStatus {
                id: d,
                name: d.label(),
                installed: path.is_some(),
                path: path.map(|p| p.to_string_lossy().into_owned()),
                version,
                managed,
            }
        }
    });
    Ok(futures_util::future::join_all(futs).await)
}

#[tauri::command]
pub fn install_dep(app: AppHandle, jobs: State<'_, Jobs>, dep: Dep) -> CmdResult<String> {
    dep.url().s()?; // desteklenmeyen platformu hemen bildir
    Ok(jobs.spawn("deps", format!("{} indiriliyor", dep.label()), Lane::Net, move |ctx| async move {
        let dir = bin_dir(&app);
        tokio::fs::create_dir_all(&dir).await?;
        ctx.progress(None, Some("Sürüm bilgisi alınıyor…".into()));
        let url = dep.resolve_url().await?;
        let url = url.as_str();
        if url.ends_with(".zip") {
            let zip = dir.join("ffmpeg-download.zip");
            net::download_file(url, &zip, &ctx, (0.0, 0.9)).await?;
            ctx.progress(Some(0.93), Some("Arşivden çıkarılıyor…".into()));
            let (z, d) = (zip.clone(), dir.clone());
            tokio::task::spawn_blocking(move || extract_ffmpeg(&z, &d)).await??;
            let _ = tokio::fs::remove_file(&zip).await;
        } else {
            let dest = dir.join(format!("{}{EXE_SUFFIX}", dep.bin()));
            net::download_file(url, &dest, &ctx, (0.0, 1.0)).await?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755))?;
            }
        }
        Ok(Done::msg(format!("{} kuruldu", dep.label())))
    }))
}

fn extract_ffmpeg(zip_path: &Path, dir: &Path) -> Result<()> {
    let mut ar = zip::ZipArchive::new(std::fs::File::open(zip_path)?)?;
    let mut found = 0;
    for i in 0..ar.len() {
        let mut e = ar.by_index(i)?;
        let name = e.name().replace('\\', "/");
        let fname = name.rsplit('/').next().unwrap_or_default().to_string();
        if name.contains("/bin/") && (fname == "ffmpeg.exe" || fname == "ffprobe.exe") {
            let tmp = dir.join(format!("{fname}.part"));
            let mut out = std::fs::File::create(&tmp)?;
            std::io::copy(&mut e, &mut out)?;
            drop(out);
            std::fs::rename(&tmp, dir.join(&fname))?;
            found += 1;
        }
    }
    if found < 2 {
        bail!("Arşivde ffmpeg.exe / ffprobe.exe bulunamadı");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ağ testi: `cargo test -- --ignored`. Tüm bileşen adreslerinin gerçekten indirilebilir olduğunu doğrular.
    #[test]
    #[ignore]
    fn all_download_urls_resolve() {
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            for d in Dep::ALL {
                let url = d.resolve_url().await.unwrap();
                let st = net::client().head(&url).send().await.unwrap().status();
                println!("{:?} -> {url} [{st}]", d);
                assert!(st.is_success(), "{url} -> {st}");
            }
        });
    }
}
