//! Yapay zekâ ile arka plan kaldırma: ONNX modelleri yerelde, internete görsel göndermeden çalışır.

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::{anyhow, bail, Result};
use image::{DynamicImage, RgbaImage};
use ort::{
    session::{builder::GraphOptimizationLevel, Session},
    value::Tensor,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::{
    deps,
    fsutil::{self, file_name},
    images,
    jobs::{Done, JobCtx, Jobs, Lane},
    net, CmdResult, OrStr,
};

const IMAGENET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const IMAGENET_STD: [f32; 3] = [0.229, 0.224, 0.225];
const BASE_URL: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/";

pub struct Model {
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    file: &'static str,
    size_mb: u32,
    side: u32,
    mean: [f32; 3],
    std: [f32; 3],
    sigmoid: bool,
}

pub const MODELS: &[Model] = &[
    Model {
        id: "birefnet-lite",
        name: "BiRefNet Lite",
        desc: "En iyi kalite. Saç ve ince detaylarda çok başarılı, biraz daha yavaş.",
        file: "BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx",
        size_mb: 224,
        side: 1024,
        mean: IMAGENET_MEAN,
        std: IMAGENET_STD,
        sigmoid: true,
    },
    Model {
        id: "isnet",
        name: "ISNet",
        desc: "Genel amaçlı; hız ve kalite dengeli.",
        file: "isnet-general-use.onnx",
        size_mb: 171,
        side: 1024,
        mean: [0.5, 0.5, 0.5],
        std: [1.0, 1.0, 1.0],
        sigmoid: false,
    },
    Model {
        id: "u2net-human",
        name: "Portre",
        desc: "İnsan ve portre fotoğrafları için özel.",
        file: "u2net_human_seg.onnx",
        size_mb: 168,
        side: 320,
        mean: IMAGENET_MEAN,
        std: IMAGENET_STD,
        sigmoid: false,
    },
    Model {
        id: "isnet-anime",
        name: "Anime / Çizim",
        desc: "Çizim, anime ve illüstrasyon karakterleri için.",
        file: "isnet-anime.onnx",
        size_mb: 168,
        side: 1024,
        mean: IMAGENET_MEAN,
        std: [1.0, 1.0, 1.0],
        sigmoid: false,
    },
    Model {
        id: "u2netp",
        name: "Hızlı",
        desc: "Çok küçük ve hızlı; basit görseller için yeterli.",
        file: "u2netp.onnx",
        size_mb: 5,
        side: 320,
        mean: IMAGENET_MEAN,
        std: IMAGENET_STD,
        sigmoid: false,
    },
];

fn model(id: &str) -> Result<&'static Model> {
    MODELS.iter().find(|m| m.id == id).ok_or_else(|| anyhow!("Bilinmeyen model: {id}"))
}

fn model_path(app: &AppHandle, m: &Model) -> PathBuf {
    deps::app_dir(app).join("models").join(m.file)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    size_mb: u32,
    installed: bool,
}

#[tauri::command]
pub fn models_status(app: AppHandle) -> Vec<ModelStatus> {
    MODELS
        .iter()
        .map(|m| ModelStatus {
            id: m.id,
            name: m.name,
            desc: m.desc,
            size_mb: m.size_mb,
            installed: model_path(&app, m).is_file(),
        })
        .collect()
}

#[tauri::command]
pub fn install_model(app: AppHandle, jobs: State<'_, Jobs>, id: String) -> CmdResult<String> {
    let m = model(&id).s()?;
    Ok(jobs.spawn("models", format!("{} modeli indiriliyor", m.name), Lane::Net, move |ctx| async move {
        let dest = model_path(&app, m);
        tokio::fs::create_dir_all(dest.parent().unwrap()).await?;
        net::download_file(&format!("{BASE_URL}{}", m.file), &dest, &ctx, (0.0, 1.0)).await?;
        Ok(Done::msg(format!("{} modeli hazır", m.name)))
    }))
}

/// Model oturumu bir kez yüklenir ve sonraki görsellerde yeniden kullanılır.
static SESSION: Mutex<Option<(&'static str, Session)>> = Mutex::new(None);

fn build_session(path: &Path) -> Result<Session> {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    Ok(Session::builder()?
        .with_optimization_level(GraphOptimizationLevel::Level3)?
        .with_intra_threads(threads)?
        .commit_from_file(path)?)
}

/// Görsel için 0-255 arası ön plan maskesi üretir (orijinal boyutta).
fn predict(m: &'static Model, mpath: &Path, img: &RgbaImage) -> Result<Vec<u8>> {
    let s = m.side;
    let small = images::resize_rgba(img, s, s)?;
    let n = (s * s) as usize;

    // rembg ile aynı normalizasyon: en parlak değere böl, sonra ortalama/sapma
    let maxv = small.pixels().flat_map(|p| [p[0], p[1], p[2]]).max().unwrap_or(255).max(1) as f32;
    let mut data = vec![0f32; 3 * n];
    let (r, rest) = data.split_at_mut(n);
    let (g, b) = rest.split_at_mut(n);
    for (i, px) in small.pixels().enumerate() {
        r[i] = (px[0] as f32 / maxv - m.mean[0]) / m.std[0];
        g[i] = (px[1] as f32 / maxv - m.mean[1]) / m.std[1];
        b[i] = (px[2] as f32 / maxv - m.mean[2]) / m.std[2];
    }

    let mut guard = SESSION.lock().map_err(|_| anyhow!("Model kilidi bozuldu"))?;
    if guard.as_ref().map(|(id, _)| *id) != Some(m.id) {
        *guard = None; // önce eski modeli bellekten at
        *guard = Some((m.id, build_session(mpath)?));
    }
    let session = &mut guard.as_mut().unwrap().1;
    let input = Tensor::from_array(([1usize, 3, s as usize, s as usize], data))?;
    let outputs = session.run(ort::inputs![input])?;
    let (shape, out) = outputs[0].try_extract_tensor::<f32>()?;
    let dims: Vec<i64> = shape.iter().copied().collect();
    let (oh, ow) = match dims.as_slice() {
        [.., h, w] => (*h as usize, *w as usize),
        _ => bail!("Beklenmeyen model çıktısı"),
    };
    let plane = &out[..oh * ow];

    let vals: Vec<f32> = if m.sigmoid { plane.iter().map(|v| 1.0 / (1.0 + (-v).exp())).collect() } else { plane.to_vec() };
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for &v in &vals {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    let range = (hi - lo).max(1e-6);
    let mask: Vec<u8> = vals.iter().map(|v| (((v - lo) / range) * 255.0).round() as u8).collect();
    drop(outputs);
    drop(guard);

    let (w, h) = img.dimensions();
    images::resize_gray(&mask, ow as u32, oh as u32, w, h)
}

fn alpha_bbox(img: &RgbaImage, threshold: u8) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = img.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0u32, 0u32);
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] > threshold {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    (x1 >= x0 && y1 >= y0).then(|| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
}

fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BgOpts {
    inputs: Vec<String>,
    model: String,
    /// None = saydam, aksi halde "#rrggbb"
    background: Option<String>,
    crop: bool,
    output_dir: Option<String>,
}

#[tauri::command]
pub fn bg_remove(app: AppHandle, jobs: State<'_, Jobs>, opts: BgOpts) -> CmdResult<String> {
    let m = model(&opts.model).s()?;
    let mpath = model_path(&app, m);
    if !mpath.is_file() {
        return Err(format!("{} modeli henüz indirilmedi", m.name));
    }
    let n = opts.inputs.len();
    if n == 0 {
        return Err("Görsel seçilmedi".into());
    }
    let title = if n == 1 { file_name(Path::new(&opts.inputs[0])) } else { format!("{n} görsel") };
    Ok(jobs.spawn("bg-ai", title, Lane::Cpu, move |ctx| async move {
        tokio::task::spawn_blocking(move || process(&ctx, m, &mpath, &opts)).await?
    }))
}

fn process(ctx: &JobCtx, m: &'static Model, mpath: &Path, o: &BgOpts) -> Result<Done> {
    let bg = o.background.as_deref().and_then(parse_hex);
    let n = o.inputs.len();
    let mut results = Vec::with_capacity(n);
    for (i, inp) in o.inputs.iter().enumerate() {
        if ctx.cancelled() {
            break;
        }
        let input = Path::new(inp);
        let label = if n > 1 { format!("{}/{} · {}", i + 1, n, file_name(input)) } else { "Model çalışıyor…".into() };
        ctx.progress(Some(i as f64 / n as f64), Some(label));
        results.push(one(m, mpath, input, o, bg).map_err(|e| format!("{}: {e:#}", file_name(input))));
    }
    images::summarize(results)
}

fn one(m: &'static Model, mpath: &Path, input: &Path, o: &BgOpts, bg: Option<[u8; 3]>) -> Result<(PathBuf, u64, u64)> {
    let mut img = images::load(input)?.to_rgba8();
    let mask = predict(m, mpath, &img)?;
    img.par_chunks_exact_mut(4).zip(mask.par_iter()).for_each(|(px, &a)| {
        px[3] = ((px[3] as u16 * a as u16 + 127) / 255) as u8;
    });
    if o.crop {
        if let Some((x, y, w, h)) = alpha_bbox(&img, 10) {
            img = image::imageops::crop_imm(&img, x, y, w, h).to_image();
        }
    }
    if let Some(c) = bg {
        img.par_chunks_exact_mut(4).for_each(|px| {
            let a = px[3] as u32;
            for i in 0..3 {
                px[i] = ((px[i] as u32 * a + c[i] as u32 * (255 - a) + 127) / 255) as u8;
            }
            px[3] = 255;
        });
    }
    let dir = fsutil::out_dir(&o.output_dir, Some(input))?;
    let out = fsutil::reserve(&dir, &format!("{}_arkaplansiz", fsutil::stem(input)), "png")?;
    if let Err(e) = images::save(&DynamicImage::ImageRgba8(img), &out, images::Fmt::Png, 90) {
        let _ = std::fs::remove_file(&out);
        return Err(e);
    }
    Ok((out.clone(), fsutil::size_of(input), fsutil::size_of(&out)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gerçek modeli indirip çalıştırır: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn u2netp_produces_foreground_mask() {
        let m = model("u2netp").unwrap();
        let path = std::env::temp_dir().join(m.file);
        if !path.exists() {
            let bytes = reqwest::blocking_get(&format!("{BASE_URL}{}", m.file));
            std::fs::write(&path, bytes).unwrap();
        }
        // Gri zemin üzerinde turuncu daire
        let img = RgbaImage::from_fn(400, 300, |x, y| {
            let (dx, dy) = (x as f32 - 200.0, y as f32 - 150.0);
            if dx * dx + dy * dy < 90.0 * 90.0 { image::Rgba([250, 120, 40, 255]) } else { image::Rgba([200, 200, 200, 255]) }
        });
        let mask = predict(m, &path, &img).unwrap();
        assert_eq!(mask.len(), 400 * 300);
        let center = mask[150 * 400 + 200];
        let corner = mask[5 * 400 + 5];
        assert!(center > 200 && corner < 50, "center={center} corner={corner}");
    }

    mod reqwest {
        pub fn blocking_get(url: &str) -> Vec<u8> {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                crate::net::client().get(url).send().await.unwrap().error_for_status().unwrap().bytes().await.unwrap().to_vec()
            })
        }
    }
}
