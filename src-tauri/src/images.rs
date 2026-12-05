//! Görsel işlemleri: okuma (EXIF yönüyle), SIMD hızlandırmalı boyutlandırma, kodlama, toplu dönüştürme, renk anahtarı.

use std::{
    fs::File,
    io::BufWriter,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use anyhow::{anyhow, bail, Context, Result};
use fast_image_resize as fr;
use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, RgbImage, RgbaImage};
use rayon::prelude::*;
use serde::Deserialize;
use tauri::{ipc::Response, State};

use crate::{
    fsutil::{self, file_name, human},
    jobs::{Done, JobCtx, Jobs, Lane},
    CmdResult, OrStr,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fmt {
    Png,
    Jpg,
    Webp,
    Bmp,
    Tiff,
    Gif,
    Ico,
}

impl Fmt {
    pub fn parse(s: &str) -> Option<Fmt> {
        Some(match s.to_ascii_lowercase().as_str() {
            "png" => Fmt::Png,
            "jpg" | "jpeg" => Fmt::Jpg,
            "webp" => Fmt::Webp,
            "bmp" => Fmt::Bmp,
            "tif" | "tiff" => Fmt::Tiff,
            "gif" => Fmt::Gif,
            "ico" => Fmt::Ico,
            _ => return None,
        })
    }

    pub fn ext(self) -> &'static str {
        match self {
            Fmt::Png => "png",
            Fmt::Jpg => "jpg",
            Fmt::Webp => "webp",
            Fmt::Bmp => "bmp",
            Fmt::Tiff => "tiff",
            Fmt::Gif => "gif",
            Fmt::Ico => "ico",
        }
    }
}

/// Görseli okur ve EXIF yönünü uygular (telefon fotoğrafları yan dönmesin).
pub fn load(path: &Path) -> Result<DynamicImage> {
    let reader = image::ImageReader::open(path)
        .with_context(|| format!("Açılamadı: {}", file_name(path)))?
        .with_guessed_format()?;
    let mut dec = reader.into_decoder().with_context(|| format!("Desteklenmeyen görsel: {}", file_name(path)))?;
    let orientation = dec.orientation().ok();
    let mut img = DynamicImage::from_decoder(dec).with_context(|| format!("Görsel çözülemedi: {}", file_name(path)))?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    Ok(img)
}

/// Lanczos3 ile SIMD hızlandırmalı yeniden boyutlandırma (alfa kanalı doğru işlenir).
pub fn resize_rgba(src: &RgbaImage, w: u32, h: u32) -> Result<RgbaImage> {
    let (sw, sh) = src.dimensions();
    if (sw, sh) == (w, h) {
        return Ok(src.clone());
    }
    let src_img = fr::images::ImageRef::new(sw, sh, src.as_raw(), fr::PixelType::U8x4)?;
    let mut dst = fr::images::Image::new(w, h, fr::PixelType::U8x4);
    let opts = fr::ResizeOptions::new().resize_alg(fr::ResizeAlg::Convolution(fr::FilterType::Lanczos3));
    fr::Resizer::new().resize(&src_img, &mut dst, &opts)?;
    RgbaImage::from_raw(w, h, dst.into_vec()).ok_or_else(|| anyhow!("Boyutlandırma başarısız"))
}

pub fn resize_gray(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Result<Vec<u8>> {
    let src_img = fr::images::ImageRef::new(sw, sh, src, fr::PixelType::U8)?;
    let mut dst = fr::images::Image::new(w, h, fr::PixelType::U8);
    let opts = fr::ResizeOptions::new().resize_alg(fr::ResizeAlg::Convolution(fr::FilterType::CatmullRom));
    fr::Resizer::new().resize(&src_img, &mut dst, &opts)?;
    Ok(dst.into_vec())
}

/// Saydam pikselleri verilen renkle birleştirip RGB'ye çevirir.
fn flatten(img: &DynamicImage, bg: [u8; 3]) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = RgbImage::new(w, h);
    out.par_chunks_exact_mut(3).zip(rgba.par_chunks_exact(4)).for_each(|(d, s)| {
        let a = s[3] as u32;
        for i in 0..3 {
            d[i] = ((s[i] as u32 * a + bg[i] as u32 * (255 - a) + 127) / 255) as u8;
        }
    });
    out
}

/// Görseli seçilen formatta kaydeder. `quality` 1-100 (JPG/WEBP için; WEBP'te 100 = kayıpsız).
pub fn save(img: &DynamicImage, path: &Path, fmt: Fmt, quality: u8) -> Result<()> {
    let (w, h) = img.dimensions();
    match fmt {
        Fmt::Jpg => {
            if w > 65_535 || h > 65_535 {
                bail!("JPG en fazla 65535 piksel olabilir");
            }
            let rgb = flatten(img, [255, 255, 255]);
            let enc = jpeg_encoder::Encoder::new_file(path, quality.clamp(1, 100)).map_err(|e| anyhow!("JPG: {e}"))?;
            enc.encode(rgb.as_raw(), w as u16, h as u16, jpeg_encoder::ColorType::Rgb)
                .map_err(|e| anyhow!("JPG: {e}"))?;
        }
        Fmt::Webp => {
            if w > 16_383 || h > 16_383 {
                bail!("WEBP en fazla 16383 piksel olabilir");
            }
            let rgba = img.to_rgba8();
            let enc = webp::Encoder::from_rgba(rgba.as_raw(), w, h);
            let mem = enc
                .encode_simple(quality >= 100, quality.min(100) as f32)
                .map_err(|e| anyhow!("WEBP kodlanamadı: {e:?}"))?;
            std::fs::write(path, &*mem)?;
        }
        Fmt::Png => {
            use image::codecs::png::{CompressionType, FilterType, PngEncoder};
            let comp = if quality < 70 { CompressionType::Best } else { CompressionType::Default };
            let enc = PngEncoder::new_with_quality(BufWriter::new(File::create(path)?), comp, FilterType::Adaptive);
            img.write_with_encoder(enc)?;
        }
        Fmt::Ico => save_ico(img, path)?,
        Fmt::Bmp => DynamicImage::ImageRgba8(img.to_rgba8()).save_with_format(path, ImageFormat::Bmp)?,
        Fmt::Tiff => img.save_with_format(path, ImageFormat::Tiff)?,
        Fmt::Gif => DynamicImage::ImageRgba8(img.to_rgba8()).save_with_format(path, ImageFormat::Gif)?,
    }
    Ok(())
}

/// Çok boyutlu ICO (16-256 px); en-boy oranı korunur, kenarlar saydam bırakılır.
fn save_ico(img: &DynamicImage, path: &Path) -> Result<()> {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for s in [16u32, 24, 32, 48, 64, 128, 256] {
        let scale = s as f32 / w.max(h) as f32;
        let (nw, nh) = (((w as f32 * scale).round() as u32).max(1), ((h as f32 * scale).round() as u32).max(1));
        let small = resize_rgba(&rgba, nw, nh)?;
        let mut canvas = RgbaImage::new(s, s);
        image::imageops::overlay(&mut canvas, &small, ((s - nw) / 2) as i64, ((s - nh) / 2) as i64);
        let icon = ico::IconImage::from_rgba_data(s, s, canvas.into_raw());
        dir.add_entry(ico::IconDirEntry::encode(&icon)?);
    }
    dir.write(BufWriter::new(File::create(path)?))?;
    Ok(())
}

// ───────────────────────────── Toplu dönüştürme / boyutlandırma ─────────────────────────────

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ResizeSpec {
    /// percent | fit | exact
    mode: String,
    width: Option<u32>,
    height: Option<u32>,
    percent: Option<f32>,
}

fn target_dims(w: u32, h: u32, s: &ResizeSpec) -> Option<(u32, u32)> {
    let (fw, fh) = (w as f32, h as f32);
    let (nw, nh) = match s.mode.as_str() {
        "percent" => {
            let p = s.percent.unwrap_or(100.0).clamp(1.0, 1000.0) / 100.0;
            (fw * p, fh * p)
        }
        "fit" => {
            let sx = s.width.filter(|&v| v > 0).map(|v| v as f32 / fw);
            let sy = s.height.filter(|&v| v > 0).map(|v| v as f32 / fh);
            let sc = match (sx, sy) {
                (Some(a), Some(b)) => a.min(b),
                (Some(a), None) | (None, Some(a)) => a,
                _ => 1.0,
            }
            .min(1.0); // büyütme yapma
            (fw * sc, fh * sc)
        }
        "exact" => {
            let tw = s.width.filter(|&v| v > 0);
            let th = s.height.filter(|&v| v > 0);
            match (tw, th) {
                (Some(a), Some(b)) => (a as f32, b as f32),
                (Some(a), None) => (a as f32, fh * a as f32 / fw),
                (None, Some(b)) => (fw * b as f32 / fh, b as f32),
                _ => (fw, fh),
            }
        }
        _ => return None,
    };
    let dims = ((nw.round() as u32).max(1), (nh.round() as u32).max(1));
    (dims != (w, h)).then_some(dims)
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ImgOpts {
    inputs: Vec<String>,
    /// "keep" ya da format adı
    format: String,
    quality: u8,
    resize: Option<ResizeSpec>,
    suffix: Option<String>,
    output_dir: Option<String>,
}

#[tauri::command]
pub fn image_convert(jobs: State<'_, Jobs>, opts: ImgOpts) -> CmdResult<String> {
    if opts.inputs.is_empty() {
        return Err("Dosya seçilmedi".into());
    }
    let n = opts.inputs.len();
    let title = if n == 1 { file_name(Path::new(&opts.inputs[0])) } else { format!("{n} görsel") };
    let tool = if opts.resize.is_some() { "image-resize" } else { "convert-image" };
    Ok(jobs.spawn(tool, title, Lane::Cpu, move |ctx| async move {
        tokio::task::spawn_blocking(move || convert_batch(&ctx, &opts)).await?
    }))
}

fn convert_batch(ctx: &JobCtx, o: &ImgOpts) -> Result<Done> {
    let total = o.inputs.len();
    let done = AtomicUsize::new(0);
    // Görseller çekirdekler arasında paralel işlenir
    let results: Vec<Result<(PathBuf, u64, u64), String>> = o
        .inputs
        .par_iter()
        .map(|inp| {
            if ctx.cancelled() {
                return Err("iptal".into());
            }
            let r = convert_one(Path::new(inp), o).map_err(|e| format!("{}: {e:#}", file_name(Path::new(inp))));
            let d = done.fetch_add(1, Ordering::Relaxed) + 1;
            ctx.progress(Some(d as f64 / total as f64), Some(format!("{d}/{total}")));
            r
        })
        .collect();
    summarize(results)
}

pub fn summarize(results: Vec<Result<(PathBuf, u64, u64), String>>) -> Result<Done> {
    let (mut outs, mut errs, mut before, mut after) = (Vec::new(), Vec::new(), 0u64, 0u64);
    for r in results {
        match r {
            Ok((p, b, a)) => {
                outs.push(p);
                before += b;
                after += a;
            }
            Err(e) => errs.push(e),
        }
    }
    if outs.is_empty() {
        bail!("{}", errs.first().cloned().unwrap_or_else(|| "İşlem başarısız".into()));
    }
    let mut msg = if outs.len() == 1 {
        fsutil::size_change(before, after)
    } else {
        format!("{} dosya · {}", outs.len(), fsutil::size_change(before, after))
    };
    if !errs.is_empty() {
        msg.push_str(&format!(" · {} hata ({})", errs.len(), errs[0]));
    }
    Ok(Done::files(&outs).with_msg(msg))
}

fn convert_one(input: &Path, o: &ImgOpts) -> Result<(PathBuf, u64, u64)> {
    let in_size = fsutil::size_of(input);
    let fmt = if o.format == "keep" {
        Fmt::parse(&fsutil::ext_lower(input)).unwrap_or(Fmt::Png)
    } else {
        Fmt::parse(&o.format).ok_or_else(|| anyhow!("Bilinmeyen format: {}", o.format))?
    };
    let mut img = load(input)?;
    if let Some(spec) = &o.resize {
        if let Some((w, h)) = target_dims(img.width(), img.height(), spec) {
            img = DynamicImage::ImageRgba8(resize_rgba(&img.to_rgba8(), w, h)?);
        }
    }
    let dir = fsutil::out_dir(&o.output_dir, Some(input))?;
    let stem = format!("{}{}", fsutil::stem(input), o.suffix.as_deref().unwrap_or(""));
    let out = fsutil::reserve(&dir, &stem, fmt.ext())?;
    if let Err(e) = save(&img, &out, fmt, o.quality) {
        let _ = std::fs::remove_file(&out);
        return Err(e);
    }
    let out_size = fsutil::size_of(&out);
    Ok((out, in_size, out_size))
}

/// Önizleme için küçültülmüş ham RGBA: [w u32][h u32][orjW u32][orjH u32][piksel verisi]
#[tauri::command]
pub async fn image_preview(path: String, max: u32) -> CmdResult<Response> {
    tokio::task::spawn_blocking(move || -> Result<Response> {
        let img = load(Path::new(&path))?;
        let (w, h) = img.dimensions();
        let mut rgba = img.to_rgba8();
        let m = w.max(h);
        if m > max {
            let s = max as f32 / m as f32;
            rgba = resize_rgba(&rgba, ((w as f32 * s).round() as u32).max(1), ((h as f32 * s).round() as u32).max(1))?;
        }
        let mut buf = Vec::with_capacity(16 + rgba.len());
        for v in [rgba.width(), rgba.height(), w, h] {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        buf.extend_from_slice(rgba.as_raw());
        Ok(Response::new(buf))
    })
    .await
    .s()?
    .s()
}

// ───────────────────────────── Renk anahtarı (chroma key) ─────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyOpts {
    input: String,
    color: [u8; 3],
    /// 0-100
    tolerance: f32,
    /// 0-100
    softness: f32,
    despill: bool,
    output_dir: Option<String>,
}

#[inline]
fn ycbcr(r: f32, g: f32, b: f32) -> [f32; 3] {
    [
        0.299 * r + 0.587 * g + 0.114 * b,
        -0.168_736 * r - 0.331_264 * g + 0.5 * b,
        0.5 * r - 0.418_688 * g - 0.081_312 * b,
    ]
}

/// Ön yüzdeki canlı önizlemeyle birebir aynı algoritma (src/lib/chroma.ts).
/// Parlaklık farkı daha az ağırlıklı: gölgeli yeşil perde de temizlenir.
pub fn apply_key(img: &mut RgbaImage, color: [u8; 3], tolerance: f32, softness: f32, despill: bool) {
    let k = [color[0] as f32 / 255.0, color[1] as f32 / 255.0, color[2] as f32 / 255.0];
    let ky = ycbcr(k[0], k[1], k[2]);
    let t0 = tolerance.clamp(0.0, 100.0) / 100.0 * 0.6;
    let t1 = t0 + softness.clamp(0.0, 100.0) / 100.0 * 0.6 + 1e-4;
    img.par_chunks_exact_mut(4).for_each(|px| {
        let (r, g, b) = (px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0);
        let y = ycbcr(r, g, b);
        let d = (0.25 * (y[0] - ky[0]).powi(2) + (y[1] - ky[1]).powi(2) + (y[2] - ky[2]).powi(2)).sqrt();
        let a = if d <= t0 {
            0.0
        } else if d >= t1 {
            1.0
        } else {
            let x = (d - t0) / (t1 - t0);
            x * x * (3.0 - 2.0 * x)
        };
        if despill && a > 0.0 && a < 1.0 {
            // Kenar piksellerinden anahtar rengini ayrıştır (renk taşmasını giderir)
            for (i, c) in [r, g, b].into_iter().enumerate() {
                px[i] = (((c - (1.0 - a) * k[i]) / a).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
        px[3] = (px[3] as f32 * a).round() as u8;
    });
}

#[tauri::command]
pub fn color_key(jobs: State<'_, Jobs>, opts: KeyOpts) -> CmdResult<String> {
    let title = file_name(Path::new(&opts.input));
    Ok(jobs.spawn("color-key", title, Lane::Cpu, move |_ctx| async move {
        tokio::task::spawn_blocking(move || -> Result<Done> {
            let input = PathBuf::from(&opts.input);
            let mut img = load(&input)?.to_rgba8();
            apply_key(&mut img, opts.color, opts.tolerance, opts.softness, opts.despill);
            let dir = fsutil::out_dir(&opts.output_dir, Some(&input))?;
            let out = fsutil::reserve(&dir, &format!("{}_arkaplansiz", fsutil::stem(&input)), "png")?;
            save(&DynamicImage::ImageRgba8(img), &out, Fmt::Png, 90)?;
            let size = fsutil::size_of(&out);
            Ok(Done::files([&out]).with_msg(human(size)))
        })
        .await?
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(mode: &str, w: Option<u32>, h: Option<u32>, p: Option<f32>) -> ResizeSpec {
        ResizeSpec { mode: mode.into(), width: w, height: h, percent: p }
    }

    #[test]
    fn fit_keeps_aspect_and_never_upscales() {
        assert_eq!(target_dims(4000, 3000, &spec("fit", Some(1920), Some(1920), None)), Some((1920, 1440)));
        assert_eq!(target_dims(800, 600, &spec("fit", Some(1920), Some(1920), None)), None);
        assert_eq!(target_dims(1000, 2000, &spec("fit", Some(500), None, None)), Some((500, 1000)));
    }

    #[test]
    fn percent_and_exact() {
        assert_eq!(target_dims(1000, 500, &spec("percent", None, None, Some(50.0))), Some((500, 250)));
        assert_eq!(target_dims(1000, 500, &spec("exact", Some(300), None, None)), Some((300, 150)));
        assert_eq!(target_dims(1000, 500, &spec("exact", Some(64), Some(64), None)), Some((64, 64)));
    }

    #[test]
    fn color_key_removes_key_and_keeps_subject() {
        let mut img = RgbaImage::from_fn(4, 1, |x, _| match x {
            0 => image::Rgba([0, 255, 0, 255]),   // yeşil perde
            1 => image::Rgba([20, 230, 30, 255]), // gölgeli yeşil
            2 => image::Rgba([220, 40, 60, 255]), // kırmızı nesne
            _ => image::Rgba([250, 250, 250, 255]),
        });
        apply_key(&mut img, [0, 255, 0], 18.0, 12.0, true);
        assert_eq!(img.get_pixel(0, 0)[3], 0);
        assert_eq!(img.get_pixel(1, 0)[3], 0);
        assert_eq!(img.get_pixel(2, 0)[3], 255);
        assert_eq!(img.get_pixel(3, 0)[3], 255);
    }

    #[test]
    fn encoders_roundtrip() {
        let dir = std::env::temp_dir().join(format!("toolbox-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let img = DynamicImage::ImageRgba8(RgbaImage::from_fn(300, 200, |x, y| image::Rgba([x as u8, y as u8, 128, 200])));
        for f in [Fmt::Png, Fmt::Jpg, Fmt::Webp, Fmt::Bmp, Fmt::Tiff, Fmt::Gif, Fmt::Ico] {
            let p = dir.join(format!("t.{}", f.ext()));
            save(&img, &p, f, 85).unwrap_or_else(|e| panic!("{f:?}: {e:#}"));
            let back = load(&p).unwrap_or_else(|e| panic!("{f:?} yeniden okunamadı: {e:#}"));
            if f == Fmt::Ico {
                assert_eq!(back.width(), 256);
            } else {
                assert_eq!((back.width(), back.height()), (300, 200), "{f:?}");
            }
        }
        let small = resize_rgba(&img.to_rgba8(), 150, 100).unwrap();
        assert_eq!(small.dimensions(), (150, 100));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
