//! Harici süreçleri (ffmpeg, yt-dlp, gallery-dl) pencere açmadan çalıştırma ve çıktılarını satır satır okuma.

use std::{collections::VecDeque, path::Path, process::Stdio};

use anyhow::{anyhow, bail, Result};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, BufReader},
    process::Command,
};

pub fn cmd(program: &Path) -> Command {
    let mut c = Command::new(program);
    c.kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    c
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Src {
    Out,
    Err,
}

/// UTF-8 olmayan baytlarda çökmeyen satır okuyucu.
async fn next_line<R: AsyncRead + Unpin>(r: &mut BufReader<R>, buf: &mut Vec<u8>) -> std::io::Result<Option<String>> {
    buf.clear();
    if r.read_until(b'\n', buf).await? == 0 {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(buf).into_owned()))
}

/// Süreci çalıştırır, her satırı `on_line`'a iletir. Başarısız olursa hata satırlarını içeren bir hata döndürür.
pub async fn run(mut c: Command, mut on_line: impl FnMut(Src, &str)) -> Result<()> {
    let mut child = c.spawn().map_err(|e| anyhow!("İşlem başlatılamadı: {e}"))?;
    let mut out = BufReader::new(child.stdout.take().expect("stdout"));
    let mut err = BufReader::new(child.stderr.take().expect("stderr"));
    let (mut bo, mut be) = (Vec::with_capacity(256), Vec::with_capacity(256));
    let (mut out_done, mut err_done) = (false, false);
    let mut tail: VecDeque<String> = VecDeque::with_capacity(16);

    while !(out_done && err_done) {
        tokio::select! {
            r = next_line(&mut out, &mut bo), if !out_done => match r? {
                Some(l) => for seg in l.split(['\r', '\n']) {
                    let s = seg.trim();
                    if !s.is_empty() { on_line(Src::Out, s); }
                },
                None => out_done = true,
            },
            r = next_line(&mut err, &mut be), if !err_done => match r? {
                Some(l) => for seg in l.split(['\r', '\n']) {
                    let s = seg.trim();
                    if s.is_empty() { continue; }
                    if tail.len() >= 14 { tail.pop_front(); }
                    tail.push_back(s.to_string());
                    on_line(Src::Err, s);
                },
                None => err_done = true,
            },
        }
    }

    let status = child.wait().await?;
    if !status.success() {
        bail!("{}", error_summary(tail.iter().map(String::as_str)));
    }
    Ok(())
}

/// Çıktının son satırlarından anlamlı bir hata mesajı çıkarır.
pub fn error_summary<'a>(lines: impl Iterator<Item = &'a str> + Clone) -> String {
    let errs: Vec<String> = lines
        .clone()
        .filter(|l| l.to_ascii_lowercase().contains("error"))
        .map(|l| {
            l.trim_start_matches("ERROR:")
                .trim()
                .to_string()
        })
        .collect();
    if !errs.is_empty() {
        return errs.join("\n");
    }
    let all: Vec<&str> = lines.collect();
    let n = all.len();
    if n == 0 {
        return "İşlem başarısız oldu".into();
    }
    all[n.saturating_sub(3)..].join("\n")
}
