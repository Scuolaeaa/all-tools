//! Dosya yolu yardımcıları ve dosya sistemi komutları.

use std::{
    fs::OpenOptions,
    path::{Path, PathBuf},
};

use anyhow::Result;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::{CmdResult, OrStr};

#[derive(Serialize, Clone)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub size: u64,
}

/// Bırakılan/seçilen yolları dosya listesine çevirir; klasörleri uzantı filtresiyle tarar.
#[tauri::command]
pub async fn collect_files(paths: Vec<String>, exts: Vec<String>) -> CmdResult<Vec<FileEntry>> {
    tokio::task::spawn_blocking(move || {
        let exts: Vec<String> = exts.iter().map(|e| e.trim_start_matches('.').to_ascii_lowercase()).collect();
        let mut out = Vec::new();
        for p in paths {
            walk(Path::new(&p), &exts, &mut out, 0);
        }
        out
    })
    .await
    .s()
}

fn walk(p: &Path, exts: &[String], out: &mut Vec<FileEntry>, depth: u32) {
    if out.len() >= 5000 {
        return;
    }
    if p.is_dir() {
        if depth > 6 {
            return;
        }
        if let Ok(rd) = std::fs::read_dir(p) {
            let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            entries.sort();
            for e in entries {
                walk(&e, exts, out, depth + 1);
            }
        }
        return;
    }
    let ok = exts.is_empty()
        || p.extension()
            .and_then(|e| e.to_str())
            .map(|e| exts.contains(&e.to_ascii_lowercase()))
            .unwrap_or(false);
    if ok {
        if let Ok(m) = p.metadata() {
            out.push(FileEntry {
                path: p.to_string_lossy().into_owned(),
                name: file_name(p),
                size: m.len(),
            });
        }
    }
}

pub fn default_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Toolbox")
}

#[tauri::command]
pub fn default_output_dir() -> String {
    default_dir().to_string_lossy().into_owned()
}

/// Çıktı klasörü: açıkça verilen > kaynağın yanı > varsayılan klasör.
pub fn out_dir(given: &Option<String>, source: Option<&Path>) -> Result<PathBuf> {
    let dir = match given.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => source
            .and_then(Path::parent)
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(default_dir),
    };
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Var olan dosyaların üzerine yazmamak için benzersiz bir ad seçer ve dosyayı atomik olarak oluşturup ayırır.
pub fn reserve(dir: &Path, stem: &str, ext: &str) -> Result<PathBuf> {
    let stem = sanitize(stem);
    for i in 0..10_000 {
        let name = if i == 0 { format!("{stem}.{ext}") } else { format!("{stem} ({i}).{ext}") };
        let p = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(_) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    anyhow::bail!("Uygun dosya adı bulunamadı")
}

pub fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "dosya".into())
}

pub fn file_name(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn ext_lower(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

pub fn sanitize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if r#"<>:"/\|?*"#.contains(c) || c.is_control() { '_' } else { c })
        .take(180)
        .collect();
    let cleaned = cleaned.trim().trim_end_matches('.').trim();
    if cleaned.is_empty() { "dosya".into() } else { cleaned.to_string() }
}

pub fn human(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{b} B") } else { format!("{v:.1} {}", U[i]) }
}

pub fn size_of(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}

/// "12.4 MB → 3.1 MB (−75%)"
pub fn size_change(before: u64, after: u64) -> String {
    if before == 0 {
        return human(after);
    }
    let pct = (after as f64 / before as f64 - 1.0) * 100.0;
    let sign = if pct <= 0.0 { "−" } else { "+" };
    format!("{} → {} ({sign}{:.0}%)", human(before), human(after), pct.abs())
}

#[tauri::command]
pub fn reveal_path(app: AppHandle, path: String) -> CmdResult<()> {
    app.opener().reveal_item_in_dir(&path).s()
}

#[tauri::command]
pub fn open_path(app: AppHandle, path: String) -> CmdResult<()> {
    app.opener().open_path(path, None::<&str>).s()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_and_reserve() {
        assert_eq!(sanitize(r#"a<b>:c"/d\e|f?g*"#), "a_b__c__d_e_f_g_");
        assert_eq!(sanitize("  ...  "), "dosya");
        let dir = std::env::temp_dir().join(format!("toolbox-fs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = reserve(&dir, "x", "png").unwrap();
        let b = reserve(&dir, "x", "png").unwrap();
        assert_ne!(a, b);
        assert!(b.to_string_lossy().ends_with("x (1).png"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human(512), "512 B");
        assert_eq!(human(1536), "1.5 KB");
        assert_eq!(size_change(1000, 250), "1000 B → 250 B (−75%)");
    }
}
