//! HTTP istemcisi ve ilerlemeli dosya indirme.

use std::{path::Path, sync::OnceLock, time::Duration};

use anyhow::{Context, Result};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;

use crate::{fsutil::human, jobs::JobCtx};

pub fn client() -> &'static reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("Toolbox/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(20))
            .build()
            .expect("http istemcisi")
    })
}

/// Dosyayı `.part` uzantısıyla indirir, bitince yerine taşır. İlerleme `range` aralığına ölçeklenir.
pub async fn download_file(url: &str, dest: &Path, ctx: &JobCtx, range: (f64, f64)) -> Result<()> {
    let resp = client()
        .get(url)
        .send()
        .await
        .with_context(|| format!("Bağlanılamadı: {url}"))?
        .error_for_status()?;
    let total = resp.content_length();
    let tmp = dest.with_file_name(format!(
        "{}.part",
        dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    ));
    let mut file = tokio::fs::File::create(&tmp).await?;
    let mut stream = resp.bytes_stream();
    let mut done = 0u64;

    let res: Result<()> = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("İndirme kesildi")?;
            file.write_all(&chunk).await?;
            done += chunk.len() as u64;
            let p = total.map(|t| range.0 + (done as f64 / t.max(1) as f64) * (range.1 - range.0));
            let msg = match total {
                Some(t) => format!("{} / {}", human(done), human(t)),
                None => human(done),
            };
            ctx.progress(p, Some(msg));
        }
        file.flush().await?;
        Ok(())
    }
    .await;
    drop(file);

    if let Err(e) = res {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(e);
    }
    tokio::fs::rename(&tmp, dest).await.context("İndirilen dosya yerine taşınamadı (dosya kullanımda olabilir)")?;
    Ok(())
}
