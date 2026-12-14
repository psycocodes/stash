//! Resumable stream downloads into app-private part files.

use crate::hls;
use crate::http::Http;
use crate::model::{Format, Protocol};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Range size for chunked downloads; googlevideo throttles single huge responses.
const CHUNK: u64 = 10 * 1024 * 1024;

#[derive(Debug, PartialEq)]
pub enum Error {
    Canceled,
    Failed(String),
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Failed(s)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Failed(format!("file error: {e}"))
    }
}

pub type Progress<'a> = &'a mut dyn FnMut(u64, Option<u64>);

fn copy(r: &mut dyn Read, out: &mut File, cancel: &AtomicBool, done: &mut u64, total: Option<u64>, progress: Progress) -> Result<(), Error> {
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Canceled);
        }
        let n = r.read(&mut buf).map_err(|e| Error::Failed(format!("connection error: {e}")))?;
        if n == 0 {
            return Ok(());
        }
        out.write_all(&buf[..n])?;
        *done += n as u64;
        progress(*done, total);
    }
}

/// Download `f` (HTTPS) to `dest`, continuing from any bytes already there.
pub fn http(client: &Http, f: &Format, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let mut out = OpenOptions::new().create(true).append(true).open(dest)?;
    let mut done = out.metadata()?.len();
    let mut total = f.filesize;
    if total.is_some_and(|t| done >= t) {
        return Ok(done);
    }
    let chunked = total.is_some();
    loop {
        let end = if chunked { Some((done + CHUNK - 1).min(total.unwrap() - 1)) } else { None };
        let range = if done > 0 || chunked { Some((done, end)) } else { None };
        let mut s = client.open(&f.url, &f.headers, range)?;
        match s.status {
            206 => {}
            200 if done == 0 => {
                total = s.content_length.or(total);
            }
            200 => {
                // Server ignored the range: start over rather than corrupt the file.
                out.set_len(0)?;
                out.seek(SeekFrom::Start(0))?;
                done = 0;
                total = s.content_length.or(total);
            }
            403 | 410 => return Err(Error::Failed(format!("HTTP {}: the stream link expired or was refused", s.status))),
            416 if total.is_none_or(|t| done >= t) => return Ok(done),
            code => return Err(Error::Failed(format!("HTTP {code} while downloading"))),
        }
        if total.is_none() {
            total = s.total;
        }
        let before = done;
        copy(&mut s.reader, &mut out, cancel, &mut done, total, progress)?;
        match total {
            Some(t) if done < t => {
                if done == before {
                    return Err(Error::Failed("download stalled: server sent no data".into()));
                }
            }
            Some(t) if done > t => return Err(Error::Failed("server sent more bytes than announced".into())),
            _ => return Ok(done),
        }
    }
}

/// Result of an HLS download: the media file and, for separate audio renditions, an audio file.
pub struct HlsOut {
    pub ext: String,
    pub audio: Option<String>,
}

/// Download an HLS stream (master or media playlist) by concatenating its segments.
/// Resume restarts at the first segment not fully written, tracked in `<dest>.state`.
pub fn hls(client: &Http, f: &Format, max_height: Option<u32>, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<HlsOut, Error> {
    let page = playlist(client, &f.url, &f.headers)?;
    let (media_url, audio_url) = if hls::is_master(&page.body) {
        let vs = hls::parse_master(&page.body, &page.final_url);
        let pick = vs
            .iter()
            .filter(|v| max_height.is_none_or(|m| v.height.is_none_or(|h| h <= m)))
            .max_by_key(|v| (v.height.unwrap_or(0), v.bandwidth))
            .or_else(|| vs.iter().min_by_key(|v| v.bandwidth))
            .ok_or_else(|| Error::Failed("HLS master playlist has no variants".into()))?;
        (pick.url.clone(), pick.audio_url.clone())
    } else {
        (page.final_url.clone(), None)
    };
    let ext = segments(client, &media_url, &f.headers, dest, cancel, progress)?;
    let audio = match audio_url {
        Some(a) => {
            let adest = dest.with_extension("audio");
            let aext = segments(client, &a, &f.headers, &adest, cancel, &mut |_, _| {})?;
            Some(aext)
        }
        None => None,
    };
    Ok(HlsOut { ext, audio })
}

/// Fetch a playlist, retrying a few times: some CDNs (Dailymotion) answer 403 intermittently.
fn playlist(client: &Http, url: &str, headers: &[(String, String)]) -> Result<crate::http::Page, Error> {
    let h: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let mut attempt = 0;
    loop {
        let page = client.get(url, &h)?;
        if page.status < 400 {
            return Ok(page);
        }
        if attempt >= 3 {
            return Err(Error::Failed(format!("HTTP {} for HLS playlist", page.status)));
        }
        attempt += 1;
        std::thread::sleep(std::time::Duration::from_secs(attempt));
    }
}

fn segments(client: &Http, media_url: &str, headers: &[(String, String)], dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<String, Error> {
    let page = playlist(client, media_url, headers)?;
    let pl = hls::parse_media(&page.body, &page.final_url);
    if pl.encrypted {
        return Err(Error::Failed("Encrypted HLS streams are not supported".into()));
    }
    if pl.segments.is_empty() {
        return Err(Error::Failed("HLS playlist has no segments (live streams are not supported)".into()));
    }
    let state = dest.with_extension(format!("{}.state", dest.extension().and_then(|e| e.to_str()).unwrap_or("part")));
    let (mut next, mut len) = std::fs::read_to_string(&state)
        .ok()
        .and_then(|s| s.split_once(' ').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.trim().parse::<u64>().ok()?))))
        .unwrap_or((0, 0));
    let mut out = OpenOptions::new().create(true).write(true).truncate(false).open(dest)?;
    out.set_len(len)?;
    out.seek(SeekFrom::End(0))?;
    let mut urls: Vec<String> = Vec::new();
    if let Some(i) = &pl.init {
        urls.push(i.clone());
    }
    urls.extend(pl.segments.iter().cloned());
    let count = urls.len() as u64;
    while next < urls.len() {
        let mut attempt = 0;
        loop {
            let res = (|| -> Result<(), Error> {
                let mut s = client.open(&urls[next], headers, None)?;
                if s.status >= 400 {
                    return Err(Error::Failed(format!("HTTP {} for HLS segment", s.status)));
                }
                let mut done = len;
                copy(&mut s.reader, &mut out, cancel, &mut done, None, &mut |_, _| {})?;
                Ok(())
            })();
            match res {
                Ok(()) => break,
                Err(Error::Canceled) => {
                    out.set_len(len)?;
                    return Err(Error::Canceled);
                }
                Err(e) if attempt >= 3 => return Err(e),
                Err(_) => {
                    attempt += 1;
                    out.set_len(len)?;
                    out.seek(SeekFrom::End(0))?;
                    std::thread::sleep(std::time::Duration::from_secs(attempt));
                }
            }
        }
        out.flush()?;
        len = out.metadata()?.len();
        next += 1;
        std::fs::write(&state, format!("{next} {len}"))?;
        progress(next as u64, Some(count));
    }
    let _ = std::fs::remove_file(&state);
    let fmp4 = pl.init.is_some() || urls.last().is_some_and(|u| u.contains(".m4s") || u.contains(".mp4"));
    Ok(if fmp4 { "mp4" } else { "ts" }.into())
}

/// Download a small text resource (subtitles) to `dest`.
pub fn small(client: &Http, url: &str, dest: &Path) -> Result<(), Error> {
    let page = client.get(url, &[])?;
    if page.status >= 400 || page.body.trim().is_empty() {
        return Err(Error::Failed(format!("subtitle download failed (HTTP {})", page.status)));
    }
    std::fs::write(dest, page.body)?;
    Ok(())
}

pub fn is_hls(f: &Format) -> bool {
    f.protocol == Protocol::Hls
}
