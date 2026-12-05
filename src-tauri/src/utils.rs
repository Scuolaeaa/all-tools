//! Yardımcı araçlar: dosya özeti (hash) ve QR kod.

use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

use anyhow::{anyhow, Result};
use image::{Rgba, RgbaImage};
use qrcode::{Color, EcLevel, QrCode};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::Digest;

use crate::{fsutil::file_name, CmdResult, OrStr};

// ───────────────────────────── Hash ─────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HashResult {
    path: String,
    name: String,
    size: u64,
    hashes: BTreeMap<String, String>,
    error: Option<String>,
}

#[tauri::command]
pub async fn hash_files(paths: Vec<String>, algos: Vec<String>) -> CmdResult<Vec<HashResult>> {
    tokio::task::spawn_blocking(move || paths.par_iter().map(|p| hash_one(p, &algos)).collect()).await.s()
}

fn hash_one(p: &str, algos: &[String]) -> HashResult {
    let name = file_name(Path::new(p));
    match compute(p, algos) {
        Ok((size, hashes)) => HashResult { path: p.into(), name, size, hashes, error: None },
        Err(e) => HashResult { path: p.into(), name, size: 0, hashes: BTreeMap::new(), error: Some(format!("{e:#}")) },
    }
}

/// Dosya tek geçişte okunur; seçilen tüm algoritmalar aynı tampon üzerinden beslenir.
fn compute(p: &str, algos: &[String]) -> Result<(u64, BTreeMap<String, String>)> {
    let has = |a: &str| algos.iter().any(|x| x == a);
    let mut md5 = has("md5").then(md5::Md5::new);
    let mut sha1 = has("sha1").then(sha1::Sha1::new);
    let mut sha256 = has("sha256").then(sha2::Sha256::new);
    let mut sha512 = has("sha512").then(sha2::Sha512::new);
    let mut b3 = has("blake3").then(blake3::Hasher::new);

    let mut f = File::open(p)?;
    let mut buf = vec![0u8; 1 << 20];
    let mut size = 0u64;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        size += n as u64;
        if let Some(h) = md5.as_mut() {
            h.update(chunk);
        }
        if let Some(h) = sha1.as_mut() {
            h.update(chunk);
        }
        if let Some(h) = sha256.as_mut() {
            h.update(chunk);
        }
        if let Some(h) = sha512.as_mut() {
            h.update(chunk);
        }
        if let Some(h) = b3.as_mut() {
            h.update(chunk);
        }
    }
    let mut map = BTreeMap::new();
    if let Some(h) = md5 {
        map.insert("md5".into(), hex::encode(h.finalize()));
    }
    if let Some(h) = sha1 {
        map.insert("sha1".into(), hex::encode(h.finalize()));
    }
    if let Some(h) = sha256 {
        map.insert("sha256".into(), hex::encode(h.finalize()));
    }
    if let Some(h) = sha512 {
        map.insert("sha512".into(), hex::encode(h.finalize()));
    }
    if let Some(h) = b3 {
        map.insert("blake3".into(), h.finalize().to_hex().to_string());
    }
    Ok((size, map))
}

// ───────────────────────────── QR ─────────────────────────────

fn ec_level(s: &str) -> EcLevel {
    match s {
        "L" => EcLevel::L,
        "Q" => EcLevel::Q,
        "H" => EcLevel::H,
        _ => EcLevel::M,
    }
}

fn make_qr(text: &str, ec: &str) -> Result<QrCode> {
    if text.is_empty() {
        return Err(anyhow!("Metin boş"));
    }
    QrCode::with_error_correction_level(text.as_bytes(), ec_level(ec))
        .map_err(|e| anyhow!("QR oluşturulamadı ({e}). Metin çok uzun olabilir."))
}

#[derive(Serialize)]
pub struct QrMatrix {
    size: usize,
    modules: Vec<bool>,
}

#[tauri::command]
pub fn qr_matrix(text: String, ec: String) -> CmdResult<QrMatrix> {
    let code = make_qr(&text, &ec).s()?;
    Ok(QrMatrix {
        size: code.width(),
        modules: code.to_colors().into_iter().map(|c| c == Color::Dark).collect(),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QrSave {
    text: String,
    ec: String,
    path: String,
    /// Modül başına piksel (PNG)
    scale: u32,
    /// Modül cinsinden kenar boşluğu
    margin: u32,
    fg: String,
    /// "transparent" ya da #rrggbb
    bg: String,
}

fn hex_rgba(s: &str) -> Rgba<u8> {
    let h = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0);
    match h.len() {
        6 => Rgba([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]),
        8 => Rgba([(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]),
        _ => Rgba([0, 0, 0, 0]),
    }
}

#[tauri::command]
pub fn qr_save(opts: QrSave) -> CmdResult<String> {
    (|| -> Result<String> {
        let code = make_qr(&opts.text, &opts.ec)?;
        let n = code.width();
        let colors = code.to_colors();
        let m = opts.margin as usize;
        let total = n + 2 * m;

        if opts.path.to_ascii_lowercase().ends_with(".svg") {
            let mut d = String::new();
            for y in 0..n {
                for x in 0..n {
                    if colors[y * n + x] == Color::Dark {
                        d.push_str(&format!("M{},{}h1v1h-1z", x + m, y + m));
                    }
                }
            }
            let bg = if opts.bg == "transparent" {
                String::new()
            } else {
                format!(r#"<rect width="100%" height="100%" fill="{}"/>"#, opts.bg)
            };
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total} {total}" shape-rendering="crispEdges">{bg}<path fill="{}" d="{d}"/></svg>"#,
                opts.fg
            );
            std::fs::write(&opts.path, svg)?;
        } else {
            let s = opts.scale.clamp(1, 64);
            let px = total as u32 * s;
            let bg = if opts.bg == "transparent" { Rgba([0, 0, 0, 0]) } else { hex_rgba(&opts.bg) };
            let fg = hex_rgba(&opts.fg);
            let mut img = RgbaImage::from_pixel(px, px, bg);
            for (i, c) in colors.iter().enumerate() {
                if *c == Color::Dark {
                    let (x, y) = ((i % n + m) as u32 * s, (i / n + m) as u32 * s);
                    for dy in 0..s {
                        for dx in 0..s {
                            img.put_pixel(x + dx, y + dy, fg);
                        }
                    }
                }
            }
            img.save_with_format(&opts.path, image::ImageFormat::Png)?;
        }
        Ok(opts.path.clone())
    })()
    .s()
}
