//! Resumable stream downloads into app-private part files.

use crate::hls;
use crate::http::Http;
use crate::model::{Format, Protocol, Subtitle};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Range size for chunked downloads; googlevideo throttles single huge responses.
const CHUNK: u64 = 10 * 1024 * 1024;
/// Part size for parallel ranged downloads, and the number of connections per stream.
/// Bounded so a phone keeps a few sockets and no file data in memory (parts stream to disk).
const PART: u64 = 4 * 1024 * 1024;
const WORKERS: usize = 4;
/// HLS segments fetched ahead of the one being written (each held in memory until its turn).
const HLS_WINDOW: usize = 2 * HLS_WORKERS;
/// The window is also capped by size, reserved from each response's length: a 1080p stream can have
/// 10 MB segments, which 8 workers would otherwise hold 80 MB of.
const HLS_WINDOW_BYTES: u64 = 24 * 1024 * 1024;
/// HLS segments are small and latency-bound, so they get more connections than ranged parts.
const HLS_WORKERS: usize = 8;
/// A live recording starts this many segments behind the live edge, as players do.
const LIVE_EDGE: usize = 3;
/// A live playlist that stops growing for this long (or ten target durations) has ended.
const LIVE_STALL: Duration = Duration::from_secs(60);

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

#[cfg(unix)]
fn write_at(f: &File, buf: &[u8], off: u64) -> std::io::Result<()> {
    std::os::unix::fs::FileExt::write_all_at(f, buf, off)
}

#[cfg(windows)]
fn write_at(f: &File, mut buf: &[u8], mut off: u64) -> std::io::Result<()> {
    while !buf.is_empty() {
        let n = std::os::windows::fs::FileExt::seek_write(f, buf, off)?;
        buf = &buf[n..];
        off += n as u64;
    }
    Ok(())
}

/// Download `f` (HTTPS) to `dest`: in parallel ranged parts when the size is known and the
/// server honours ranges, else as one resumable stream.
pub fn http(client: &Http, f: &Format, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let parts_file = dest.with_extension(format!("{}.parts", dest.extension().and_then(|e| e.to_str()).unwrap_or("part")));
    // A partial file without a parts record came from the sequential path: keep resuming it that way.
    let sequential_partial = dest.metadata().is_ok_and(|m| m.len() > 0) && !parts_file.exists();
    if !sequential_partial {
        // An unknown size comes from the first part's own response (its Content-Range), so a file of
        // one part is a single request and a larger one starts without a separate size probe.
        let (total, first) = match f.filesize {
            Some(t) => (Some(t), None),
            None => match client.open(&f.url, &f.headers, Some((0, Some(PART - 1)))) {
                Ok(s) if s.status == 206 => (s.total, Some(s)),
                _ => (None, None),
            },
        };
        // Any known size goes the ranged way, even one part: some CDNs (Bilibili's Akamai) refuse
        // requests without a closed byte range.
        if let Some(t) = total.filter(|&t| t > 0) {
            match parallel(client, f, t, first, dest, &parts_file, cancel, progress) {
                Err(Error::Failed(e)) if e == NO_RANGES => {
                    let _ = std::fs::remove_file(&parts_file);
                    let _ = std::fs::remove_file(dest);
                }
                r => return r,
            }
        }
    }
    sequential(client, f, dest, cancel, progress)
}

const NO_RANGES: &str = "server ignores byte ranges";

/// `WORKERS` connections each take the next missing `PART` and stream it straight to its offset.
/// Finished part indices are appended to `parts_file`, so a resume skips them. `first` is an already
/// open response for bytes `0..PART`, used for part 0.
#[allow(clippy::too_many_arguments)]
fn parallel(client: &Http, f: &Format, total: u64, first: Option<crate::http::Stream>, dest: &Path, parts_file: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let first = Mutex::new(first);
    let count = total.div_ceil(PART) as usize;
    let finished: Vec<usize> = std::fs::read_to_string(parts_file).unwrap_or_default().split_whitespace().filter_map(|x| x.parse().ok()).filter(|&i| i < count).collect();
    let todo: Vec<usize> = (0..count).filter(|i| !finished.contains(i)).collect();
    let span = |i: usize| (i as u64 * PART, ((i as u64 + 1) * PART).min(total) - 1);
    let out = OpenOptions::new().create(true).write(true).truncate(false).open(dest)?;
    out.set_len(total)?;
    let record = Mutex::new(OpenOptions::new().create(true).append(true).open(parts_file)?);
    let done = AtomicU64::new(finished.iter().map(|&i| span(i).1 - span(i).0 + 1).sum());
    let (next, stop) = (AtomicUsize::new(0), AtomicBool::new(false));
    let failure: Mutex<Option<Error>> = Mutex::new(None);
    let fetch = |i: usize| -> Result<(), Error> {
        let (start, end) = span(i);
        let opened = if i == 0 { first.lock().unwrap().take() } else { None };
        let mut s = match opened {
            Some(s) => s,
            None => client.open(&f.url, &f.headers, Some((start, Some(end))))?,
        };
        match s.status {
            206 => {}
            200 => return Err(Error::Failed(NO_RANGES.into())),
            403 | 410 => return Err(Error::Failed(format!("HTTP {}: the stream link expired or was refused", s.status))),
            code => return Err(Error::Failed(format!("HTTP {code} while downloading"))),
        }
        let (mut buf, mut off) = (vec![0u8; 256 * 1024], start);
        while off <= end {
            if cancel.load(Ordering::Relaxed) || stop.load(Ordering::Relaxed) {
                done.fetch_sub(off - start, Ordering::Relaxed);
                return Err(Error::Canceled);
            }
            let n = match s.reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n.min((end + 1 - off) as usize),
                Err(e) => {
                    done.fetch_sub(off - start, Ordering::Relaxed);
                    return Err(Error::Failed(format!("connection error: {e}")));
                }
            };
            write_at(&out, &buf[..n], off)?;
            off += n as u64;
            done.fetch_add(n as u64, Ordering::Relaxed);
        }
        if off <= end {
            done.fetch_sub(off - start, Ordering::Relaxed);
            return Err(Error::Failed("connection closed early".into()));
        }
        Ok(())
    };
    std::thread::scope(|sc| {
        let workers: Vec<_> = (0..WORKERS.min(todo.len()))
            .map(|_| {
                sc.spawn(|| {
                    while let Some(&i) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let mut attempt = 0;
                        let r = loop {
                            match fetch(i) {
                                Err(Error::Failed(e)) if attempt < 3 && e != NO_RANGES && !e.starts_with("HTTP 4") => {
                                    attempt += 1;
                                    std::thread::sleep(Duration::from_secs(attempt));
                                }
                                r => break r,
                            }
                        };
                        if let Err(e) = r {
                            stop.store(true, Ordering::Relaxed);
                            failure.lock().unwrap().get_or_insert(e);
                            return;
                        }
                        let mut r = record.lock().unwrap();
                        let _ = write!(r, "{i} ").and_then(|_| r.flush());
                    }
                })
            })
            .collect();
        while !workers.iter().all(|w| w.is_finished()) {
            progress(done.load(Ordering::Relaxed), Some(total));
            std::thread::sleep(Duration::from_millis(200));
        }
    });
    if let Some(e) = failure.into_inner().unwrap() {
        // A cancel is reported as such even if a worker saw it as a stop first.
        return Err(if cancel.load(Ordering::Relaxed) { Error::Canceled } else { e });
    }
    out.sync_data()?;
    let _ = std::fs::remove_file(parts_file);
    progress(total, Some(total));
    Ok(total)
}

/// One resumable stream (in `CHUNK` ranges when the size is known), appending to `dest`. A live
/// radio stream (`Stream::live`) is recorded until it is stopped.
fn sequential(client: &Http, f: &Format, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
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
            // A live radio stream has no position to resume from: a resumed recording continues the
            // same file, and the time it was stopped is a gap.
            200 if s.live => {}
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
        match copy(&mut s.reader, &mut out, cancel, &mut done, total, progress) {
            // Stopping a live stream ends the recording and keeps it, as for live HLS.
            Err(Error::Canceled) if s.live && done > 0 => return Ok(done),
            r => r?,
        }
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
    /// The master playlist's subtitle renditions (WebVTT segment playlists), for sites whose extractor lists none.
    pub subtitles: Vec<Subtitle>,
}

/// Download an HLS stream (master or media playlist), or one representation of a static DASH
/// manifest (`Protocol::Dash`), by concatenating its segments.
/// Resume restarts at the first segment not fully written, tracked in `<dest>.state`.
pub fn hls(client: &Http, f: &Format, max_height: Option<u32>, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<HlsOut, Error> {
    let page = playlist(client, &f.url, &f.headers)?;
    if f.protocol == Protocol::Dash {
        // The manifest is read again, so a resumed download sees its current segment URLs.
        let rep = f.id.strip_prefix("dash-").unwrap_or(&f.id);
        let pl = crate::dash::media_playlist(&page.body, &page.final_url, rep).map_err(Error::Failed)?;
        let ext = fetch_all(client, pl, &f.headers, dest, cancel, progress)?;
        return Ok(HlsOut { ext, audio: None, subtitles: vec![] });
    }
    let subtitles = hls::subtitle_renditions(&page.body, &page.final_url)
        .into_iter()
        .map(|(lang, name, url)| Subtitle { lang, name, url, ext: "vtt".into(), auto: false })
        .collect();
    let (media_url, audio_url) = if hls::is_master(&page.body) {
        let vs = hls::parse_master(&page.body, &page.final_url);
        let pick = hls::pick_variant(&vs, max_height).ok_or_else(|| Error::Failed("HLS master playlist has no variants".into()))?;
        (pick.url.clone(), pick.audio_url.clone())
    } else {
        (page.final_url.clone(), None)
    };
    // A separate audio rendition downloads alongside the video instead of after it. Live renditions
    // number their segments alike, so both recordings start at the same sequence and stay in sync.
    let adest = dest.with_extension("audio");
    let start = OnceLock::new();
    let (ext, audio) = alongside(
        cancel,
        audio_url.map(|a| {
            let start = &start;
            move |stop: &AtomicBool| segments(client, &a, &f.headers, &adest, stop, &mut |_, _| {}, start)
        }),
        |stop| segments(client, &media_url, &f.headers, dest, stop, progress, &start),
    )?;
    Ok(HlsOut { ext, audio, subtitles })
}

/// Run `side` on its own thread while `main` runs here; either failing (or `cancel`) stops both.
pub fn alongside<A: Send, B>(
    cancel: &AtomicBool,
    side: Option<impl FnOnce(&AtomicBool) -> Result<A, Error> + Send>,
    main: impl FnOnce(&AtomicBool) -> Result<B, Error>,
) -> Result<(B, Option<A>), Error> {
    let Some(side) = side else { return main(cancel).map(|b| (b, None)) };
    let (stop, main_done, side_done) = (AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false));
    std::thread::scope(|sc| {
        let h = sc.spawn(|| {
            let r = side(&stop);
            if r.is_err() {
                stop.store(true, Ordering::Relaxed);
            }
            side_done.store(true, Ordering::Relaxed);
            r
        });
        // Both streams watch `stop`, which mirrors `cancel` until both are done.
        let watcher = sc.spawn(|| {
            while !(side_done.load(Ordering::Relaxed) && main_done.load(Ordering::Relaxed)) && !stop.load(Ordering::Relaxed) {
                if cancel.load(Ordering::Relaxed) {
                    stop.store(true, Ordering::Relaxed);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let m = main(&stop);
        main_done.store(true, Ordering::Relaxed);
        if m.is_err() {
            stop.store(true, Ordering::Relaxed);
        }
        let a = h.join().unwrap_or_else(|_| Err(Error::Failed("download thread panicked".into())));
        stop.store(true, Ordering::Relaxed);
        let _ = watcher.join();
        // Results decide, not `cancel`: a stopped live recording ends Ok and is kept.
        // Report the first real failure rather than the other stream's induced stop.
        match (m, a) {
            (Ok(b), Ok(a)) => Ok((b, Some(a))),
            (Err(Error::Canceled), Err(e)) | (Err(e), _) | (_, Err(e)) => Err(e),
        }
    })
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

/// AES-128 keys by URL, fetched once per stream.
type Keys = Mutex<std::collections::HashMap<String, Vec<u8>>>;
/// Waits until a segment of the given length (None: unknown) may be held in memory, then gives the buffer to read it into.
type Admit<'a> = &'a dyn Fn(Option<u64>) -> Result<Vec<u8>, Error>;

/// Bytes of one segment (or its byte range), retried a few times, decrypted when it has an AES-128 key.
/// `admit` runs once the response's length is known, before its body is read.
fn fetch_segment(client: &Http, seg: &hls::Segment, headers: &[(String, String)], keys: &Keys, cancel: &AtomicBool, admit: Admit) -> Result<Vec<u8>, Error> {
    let mut data = fetch_bytes(client, seg, headers, cancel, admit)?;
    let Some((url, iv)) = &seg.key else { return Ok(data) };
    let cached = keys.lock().unwrap().get(url).cloned();
    let key = match cached {
        Some(k) => k,
        None => {
            let k = fetch_bytes(client, &hls::Segment { url: url.clone(), range: None, key: None, seq: 0 }, headers, cancel, &|_| Ok(Vec::new()))?;
            keys.lock().unwrap().insert(url.clone(), k.clone());
            k
        }
    };
    use aws_lc_rs::cipher::{DecryptionContext, PaddedBlockDecryptingKey, UnboundCipherKey, AES_128};
    let bad = |_| Error::Failed("could not decrypt an HLS segment (bad key)".into());
    let dk = UnboundCipherKey::new(&AES_128, &key).and_then(PaddedBlockDecryptingKey::cbc_pkcs7).map_err(bad)?;
    let n = dk.decrypt(&mut data, DecryptionContext::Iv128((*iv).into())).map_err(bad)?.len();
    data.truncate(n);
    Ok(data)
}

fn fetch_bytes(client: &Http, seg: &hls::Segment, headers: &[(String, String)], cancel: &AtomicBool, admit: Admit) -> Result<Vec<u8>, Error> {
    let mut attempt = 0;
    loop {
        let r = (|| -> Result<Vec<u8>, Error> {
            let range = seg.range.map(|(off, len)| (off, Some(off + len - 1)));
            let mut s = client.open(&seg.url, headers, range)?;
            if s.status >= 400 {
                return Err(Error::Failed(format!("HTTP {} for HLS segment", s.status)));
            }
            if range.is_some() && s.status != 206 {
                return Err(Error::Failed("server ignored the HLS byte range".into()));
            }
            // Sized from the response so the buffer never grows by doubling (8 workers × 2× a segment adds up).
            let size = s.content_length.or(seg.range.map(|(_, n)| n));
            let mut buf = admit(size)?;
            buf.clear();
            buf.reserve_exact(size.unwrap_or(1 << 20).min(64 << 20) as usize);
            let mut chunk = vec![0u8; 256 * 1024];
            loop {
                if cancel.load(Ordering::Relaxed) {
                    return Err(Error::Canceled);
                }
                match s.reader.read(&mut chunk) {
                    Ok(0) => return Ok(buf),
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    Err(e) => return Err(Error::Failed(format!("connection error: {e}"))),
                }
            }
        })();
        match r {
            Err(Error::Failed(_)) if attempt < 3 => {
                attempt += 1;
                std::thread::sleep(Duration::from_secs(attempt));
            }
            r => return r,
        }
    }
}

/// Download a media playlist's segments with `WORKERS` connections, written in order to `dest`.
/// At most `HLS_WINDOW` segments and `HLS_WINDOW_BYTES` (by each response's length; the next segment to write is
/// always allowed) are held in memory; `<dest>.state` records "next-index length"
/// after each write so a resume continues at the first missing segment.
fn segments(client: &Http, media_url: &str, headers: &[(String, String)], dest: &Path, cancel: &AtomicBool, progress: Progress, start: &OnceLock<u64>) -> Result<String, Error> {
    let page = playlist(client, media_url, headers)?;
    let pl = hls::parse_media(&page.body, &page.final_url);
    if pl.encrypted {
        return Err(Error::Failed("This HLS stream uses SAMPLE-AES or DRM encryption, which is not supported".into()));
    }
    if pl.live {
        return live(client, media_url, headers, dest, cancel, progress, pl, start);
    }
    fetch_all(client, pl, headers, dest, cancel, progress)
}

/// Download a finished media playlist's segments; see `segments`.
fn fetch_all(client: &Http, pl: hls::MediaPlaylist, headers: &[(String, String)], dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<String, Error> {
    if pl.segments.is_empty() {
        return Err(Error::Failed("HLS playlist has no segments".into()));
    }
    let state = dest.with_extension(format!("{}.state", dest.extension().and_then(|e| e.to_str()).unwrap_or("part")));
    let (first, mut len) = std::fs::read_to_string(&state)
        .ok()
        .and_then(|s| s.split_once(' ').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.trim().parse::<u64>().ok()?))))
        .unwrap_or((0, 0));
    let mut out = OpenOptions::new().create(true).write(true).truncate(false).open(dest)?;
    out.set_len(len)?;
    out.seek(SeekFrom::End(0))?;
    let segs: Vec<hls::Segment> = pl.init.iter().chain(pl.segments.iter()).cloned().collect();
    let count = segs.len();
    // (next index to fetch, next index to write, fetched-but-unwritten segments with the bytes each reserved,
    // bytes reserved by segments in flight or waiting to be written)
    let shared = Mutex::new((first, first, BTreeMap::<usize, (u64, Result<Vec<u8>, Error>)>::new(), 0u64));
    // Bytes assumed for a response without a length: the largest segment so far.
    let biggest = AtomicU64::new(1 << 20);
    let over = |next: usize, write: usize| next >= write + HLS_WINDOW;
    let keys = Keys::default();
    // Written segments' buffers, handed back to the workers: freeing them per thread let glibc's
    // per-thread arenas keep ~80 MB for a 27 MB window (1080p, 9 MB segments).
    let pool = Mutex::new(Vec::<Vec<u8>>::new());
    let (ready, room) = (Condvar::new(), Condvar::new());
    let stop = AtomicBool::new(false);
    let result = std::thread::scope(|sc| -> Result<(), Error> {
        for _ in 0..HLS_WORKERS.min(count - first.min(count)) {
            sc.spawn(|| loop {
                let i = {
                    let mut g = shared.lock().unwrap();
                    while g.0 < count && over(g.0, g.1) && !stop.load(Ordering::Relaxed) {
                        g = room.wait(g).unwrap();
                    }
                    if g.0 >= count || stop.load(Ordering::Relaxed) {
                        return;
                    }
                    g.0 += 1;
                    g.0 - 1
                };
                // Reserve the segment's bytes once its length is known; the segment written next never waits,
                // so later segments holding the budget cannot stall it. A retry keeps its reservation.
                let reserved = std::cell::Cell::new(0u64);
                // The buffer comes from the pool only now, so a worker waiting here holds no memory.
                let admit = |size: Option<u64>| {
                    if reserved.get() > 0 {
                        return Ok(pool.lock().unwrap().pop().unwrap_or_default());
                    }
                    let n = size.unwrap_or_else(|| biggest.load(Ordering::Relaxed)).max(1);
                    let mut g = shared.lock().unwrap();
                    while i != g.1 && g.3 + n > HLS_WINDOW_BYTES && !stop.load(Ordering::Relaxed) {
                        g = room.wait(g).unwrap();
                    }
                    if stop.load(Ordering::Relaxed) {
                        return Err(Error::Canceled);
                    }
                    g.3 += n;
                    reserved.set(n);
                    drop(g);
                    Ok(pool.lock().unwrap().pop().unwrap_or_default())
                };
                let r = fetch_segment(client, &segs[i], headers, &keys, cancel, &admit);
                if let Ok(d) = &r {
                    biggest.fetch_max(d.len() as u64, Ordering::Relaxed);
                }
                let failed = r.is_err();
                shared.lock().unwrap().2.insert(i, (reserved.get(), r));
                ready.notify_all();
                if failed {
                    return;
                }
            });
        }
        let finish = |r: Result<(), Error>| {
            stop.store(true, Ordering::Relaxed);
            room.notify_all();
            r
        };
        loop {
            let (i, data) = {
                let mut g = shared.lock().unwrap();
                loop {
                    if g.1 >= count {
                        return finish(Ok(()));
                    }
                    let i = g.1;
                    if let Some((n, d)) = g.2.remove(&i) {
                        g.1 += 1;
                        g.3 -= n;
                        break (i, d);
                    }
                    g = ready.wait_timeout(g, Duration::from_millis(500)).unwrap().0;
                    if cancel.load(Ordering::Relaxed) {
                        return finish(Err(Error::Canceled));
                    }
                }
            };
            room.notify_all();
            let data = match data {
                Ok(d) => d,
                Err(e) => return finish(Err(e)),
            };
            out.write_all(&data)?;
            len += data.len() as u64;
            std::fs::write(&state, format!("{} {len}", i + 1))?;
            progress(i as u64 + 1, Some(count as u64));
            // Keep at most a window's worth of idle buffers; each keeps the capacity of the largest segment it held.
            let mut p = pool.lock().unwrap();
            if p.iter().map(Vec::capacity).sum::<usize>() + data.capacity() <= HLS_WINDOW_BYTES as usize {
                p.push(data);
            }
        }
    });
    if let Err(e) = result {
        out.set_len(len)?; // drop any partial write; the state file already points at `len`
        return Err(e);
    }
    out.flush()?;
    let _ = std::fs::remove_file(&state);
    let last = segs.last().map(|s| s.url.as_str()).unwrap_or("");
    let fmp4 = pl.init.is_some() || last.contains(".m4s") || last.contains(".mp4");
    Ok(if fmp4 { "mp4" } else { "ts" }.into())
}

/// Record a live media playlist from just behind its live edge: reload it about every target
/// duration and append each new segment in order, until the playlist ends, stops answering or stops
/// growing, or `stop` is set. Stopping keeps what was recorded. A resumed (paused) recording continues
/// at the live edge in the same file, and a segment that cannot be fetched is skipped rather than
/// ending the recording. `start` holds the first sequence number, shared with a separate audio recording.
/// shortcut: a paused and resumed video+audio recording can drift by the difference in where each stopped; resume both from aligned tails if that matters.
#[allow(clippy::too_many_arguments)]
fn live(client: &Http, media_url: &str, headers: &[(String, String)], dest: &Path, stop: &AtomicBool, progress: Progress, mut pl: hls::MediaPlaylist, start: &OnceLock<u64>) -> Result<String, Error> {
    let mut out = OpenOptions::new().create(true).append(true).open(dest)?;
    let mut bytes = out.metadata()?.len();
    let keys = Keys::default();
    let fmp4 = pl.init.is_some();
    if let Some(init) = pl.init.as_ref().filter(|_| bytes == 0) {
        out.write_all(&fetch_segment(client, init, headers, &keys, stop, &|_| Ok(Vec::new()))?)?;
    }
    let mut next = *start.get_or_init(|| pl.segments.iter().rev().nth(LIVE_EDGE - 1).or(pl.segments.first()).map_or(0, |s| s.seq));
    let mut fresh = Instant::now();
    let mut loaded = Instant::now();
    // One buffer, reused for every segment.
    let spare = std::cell::Cell::new(Vec::new());
    loop {
        let (mut got, from) = (false, next);
        for s in pl.segments.iter().filter(|s| s.seq >= from) {
            match fetch_segment(client, s, headers, &keys, stop, &|_| Ok(spare.take())) {
                Ok(d) => {
                    out.write_all(&d)?;
                    bytes += d.len() as u64;
                    got = true;
                    progress(bytes, None);
                    spare.set(d);
                }
                Err(Error::Canceled) => break,
                Err(_) => {} // gone from the server already; the recording continues
            }
            next = s.seq + 1;
        }
        if got {
            fresh = Instant::now();
        }
        let target = Duration::from_secs(pl.target.clamp(1, 30));
        if stop.load(Ordering::Relaxed) || !pl.live || fresh.elapsed() > (target * 10).max(LIVE_STALL) {
            break;
        }
        // Reload after a target duration, or half of one when nothing new came (RFC 8216 6.3.4).
        let wait = if got { target } else { target / 2 };
        while loaded.elapsed() < wait && !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
        }
        if stop.load(Ordering::Relaxed) {
            break;
        }
        loaded = Instant::now();
        pl = match playlist(client, media_url, headers) {
            Ok(page) => hls::parse_media(&page.body, &page.final_url),
            Err(_) if bytes > 0 => break, // the stream ended and its playlist went away
            Err(e) => return Err(e),
        };
        if pl.encrypted {
            return Err(Error::Failed("This live stream switched to DRM encryption".into()));
        }
    }
    out.flush()?;
    if bytes == 0 {
        return Err(if stop.load(Ordering::Relaxed) { Error::Canceled } else { Error::Failed("The live stream ended before anything was recorded".into()) });
    }
    Ok(if fmp4 { "mp4" } else { "ts" }.into())
}

/// Download a small text resource (subtitles) to `dest`. A segmented WebVTT playlist is fetched segment by
/// segment and merged into one document; a live one is refused, since only its current window would be saved.
pub fn small(client: &Http, url: &str, dest: &Path) -> Result<(), Error> {
    let get = |u: &str| client.get(u, &[]).or_else(|_| client.get(u, &[])); // a pooled connection idle since the media download may have been dropped
    let page = get(url)?;
    if page.status >= 400 {
        return Err(Error::Failed(format!("subtitle download failed (HTTP {})", page.status)));
    }
    // HLS subtitle renditions are segment playlists whatever their URL looks like.
    if page.body.trim_start().starts_with("#EXTM3U") {
        let pl = hls::parse_media(&page.body, &page.final_url);
        if pl.live {
            return Err(Error::Failed("live subtitles are not saved".into())); // only the current window would be
        }
        let mut bodies = Vec::with_capacity(pl.segments.len());
        for seg in &pl.segments {
            let s = get(&seg.url)?;
            if s.status >= 400 {
                return Err(Error::Failed(format!("subtitle segment failed (HTTP {})", s.status)));
            }
            bodies.push(s.body);
        }
        let merged = hls::merge_webvtt(&bodies);
        if !merged.contains("-->") {
            return Err(Error::Failed("subtitle playlist has no cues".into()));
        }
        std::fs::write(dest, merged)?;
        return Ok(());
    }
    if page.body.trim().is_empty() {
        return Err(Error::Failed("subtitle download failed (empty file)".into()));
    }
    std::fs::write(dest, page.body)?;
    Ok(())
}

/// HLS and segmented DASH: downloaded segment by segment through `hls`.
pub fn is_segmented(f: &Format) -> bool {
    f.protocol != Protocol::Https
}

#[cfg(test)]
mod alongside_tests {
    use super::{alongside, Error};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    /// Waits until `stop` is set (or 5 s), then reports Canceled.
    fn wait_for_stop(stop: &AtomicBool) -> Result<(), Error> {
        let t = Instant::now();
        while !stop.load(Ordering::Relaxed) && t.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
        if stop.load(Ordering::Relaxed) { Err(Error::Canceled) } else { Ok(()) }
    }

    #[test]
    fn both_succeed() {
        let r = alongside(&AtomicBool::new(false), Some(|_: &AtomicBool| Ok::<_, Error>(2)), |_| Ok(1));
        assert!(matches!(r, Ok((1, Some(2)))));
    }

    #[test]
    fn side_failure_stops_main_and_is_reported() {
        let t = Instant::now();
        let r = alongside(&AtomicBool::new(false), Some(|_: &AtomicBool| Err::<(), _>(Error::Failed("audio 403".into()))), wait_for_stop);
        assert!(matches!(r, Err(Error::Failed(ref m)) if m == "audio 403"));
        assert!(t.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn cancel_reaches_side_after_main_finished() {
        let cancel = AtomicBool::new(false);
        let r = std::thread::scope(|sc| {
            sc.spawn(|| {
                std::thread::sleep(Duration::from_millis(200));
                cancel.store(true, Ordering::Relaxed);
            });
            alongside(&cancel, Some(wait_for_stop), |_| Ok(()))
        });
        assert!(matches!(r, Err(Error::Canceled)));
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Serves `body` with byte ranges (no size known to the caller) and counts requests.
    fn serve(body: Vec<u8>) -> (String, Arc<AtomicUsize>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/f.mp4", l.local_addr().unwrap());
        let hits = Arc::new(AtomicUsize::new(0));
        let count = hits.clone();
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut range = None;
                let mut line = String::new();
                while r.read_line(&mut line).unwrap() > 2 {
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                        let (a, b) = v.trim().split_once('-').unwrap();
                        range = Some((a.parse::<usize>().unwrap(), b.parse::<usize>().map_or(body.len() - 1, |e| e.min(body.len() - 1))));
                    }
                    line.clear();
                }
                count.fetch_add(1, Ordering::SeqCst);
                let (a, b) = range.unwrap_or((0, body.len() - 1));
                let _ = write!(&c, "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {a}-{b}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len(), b + 1 - a);
                let _ = (&c).write_all(&body[a..=b]);
            }
        });
        (url, hits)
    }

    fn fetch(body: &[u8]) -> (Vec<u8>, usize) {
        let (url, hits) = serve(body.to_vec());
        let dir = std::env::temp_dir().join(format!("dl-test-{}-{}", std::process::id(), body.len()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dest = dir.join("media.mp4");
        let f = crate::extract::file_format("x", &url, "mp4");
        super::http(&crate::http::Http::new(), &f, &dest, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        let got = std::fs::read(&dest).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        (got, hits.load(Ordering::SeqCst))
    }

    #[test]
    fn unknown_size_needs_no_separate_probe() {
        let small: Vec<u8> = (0..1000u32).map(|i| i as u8).collect();
        assert_eq!(fetch(&small), (small.clone(), 1));
        // Two parts: the first response carries part 0, so two requests in all.
        let big: Vec<u8> = (0..(super::PART as usize + 10)).map(|i| (i % 251) as u8).collect();
        let (got, hits) = fetch(&big);
        assert!(got == big, "content differs");
        assert_eq!(hits, 2);
    }

    #[test]
    fn resumed_live_recording_appends() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                let body = match line.split(' ').nth(1).unwrap_or("") {
                    "/init" => "I",
                    "/s1" => "A",
                    _ => "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXT-X-MAP:URI=\"init\"\n#EXTINF:1,\ns1\n#EXT-X-ENDLIST\n",
                };
                let _ = write!(&c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        let dest = std::env::temp_dir().join(format!("dl-live-{}.part", std::process::id()));
        let _ = std::fs::remove_file(&dest);
        let (http, url) = (crate::http::Http::new(), format!("{base}/live.m3u8"));
        for _ in 0..2 {
            let pl = crate::hls::parse_media(&http.get(&url, &[]).unwrap().body, &url);
            assert_eq!(super::live(&http, &url, &[], &dest, &AtomicBool::new(false), &mut |_, _| {}, pl, &std::sync::OnceLock::new()).unwrap(), "mp4");
        }
        // The init segment once, then each session's segments.
        assert_eq!(std::fs::read(&dest).unwrap(), b"IAA");
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn segments_larger_than_the_memory_window_still_download_in_order() {
        // Two of these exceed HLS_WINDOW_BYTES, so each later segment waits for the one before it to be written.
        let n = (super::HLS_WINDOW_BYTES / 2 + 1) as usize;
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut r = BufReader::new(c.try_clone().unwrap());
                    let mut line = String::new();
                    r.read_line(&mut line).unwrap();
                    while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                    let body = match line.split(' ').nth(1).unwrap_or("") {
                        p @ ("/s1" | "/s2" | "/s3") => vec![p.as_bytes()[2]; n],
                        _ => b"#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1,\ns1\n#EXTINF:1,\ns2\n#EXTINF:1,\ns3\n#EXT-X-ENDLIST\n".to_vec(),
                    };
                    let _ = write!(&c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    let _ = (&c).write_all(&body);
                });
            }
        });
        let dest = std::env::temp_dir().join(format!("dl-window-{}.ts", std::process::id()));
        let _ = std::fs::remove_file(&dest);
        let (tx, rx) = std::sync::mpsc::channel();
        let d = dest.clone();
        std::thread::spawn(move || {
            let r = super::segments(&crate::http::Http::new(), &format!("{base}/v.m3u8"), &[], &d, &AtomicBool::new(false), &mut |_, _| {}, &std::sync::OnceLock::new());
            let _ = tx.send(r.map_err(|e| format!("{e:?}")));
        });
        // A wrong budget would deadlock here rather than fail.
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(60)).expect("stalled"), Ok("ts".to_string()));
        let got = std::fs::read(&dest).unwrap();
        let _ = std::fs::remove_file(&dest);
        assert_eq!(got.len(), 3 * n);
        assert!(got[..n].iter().all(|&b| b == b'1') && got[n..2 * n].iter().all(|&b| b == b'2') && got[2 * n..].iter().all(|&b| b == b'3'));
    }

    #[test]
    fn live_audio_rendition_starts_at_the_video_sequence() {
        // The audio playlist was loaded one segment later, so on its own it would start at a14, not a13.
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let mut loads = std::collections::HashMap::<String, usize>::new();
            for c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                let path = line.split(' ').nth(1).unwrap_or("").to_string();
                let body = match path.as_str() {
                    p @ ("/v.m3u8" | "/a.m3u8") => {
                        let (k, first) = if p == "/v.m3u8" { ('v', 10) } else { ('a', 11) };
                        let n = loads.entry(path.clone()).or_default();
                        *n += 1;
                        let segs: String = (first..first + 6).map(|i| format!("#EXTINF:1,\n{k}{i}\n")).collect();
                        // Reloads end the stream, so each recording stops after its first pass.
                        let end = if *n > 1 { "#EXT-X-ENDLIST\n" } else { "" };
                        format!("#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXT-X-MEDIA-SEQUENCE:{first}\n{segs}{end}")
                    }
                    p => p[1..].to_string(),
                };
                let _ = write!(&c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        let http = crate::http::Http::new();
        let start = std::sync::OnceLock::new();
        let mut got = vec![];
        for (k, i) in [("v", 0), ("a", 1)] {
            let (url, dest) = (format!("{base}/{k}.m3u8"), std::env::temp_dir().join(format!("dl-sync-{}-{i}.ts", std::process::id())));
            let _ = std::fs::remove_file(&dest);
            let pl = crate::hls::parse_media(&http.get(&url, &[]).unwrap().body, &url);
            super::live(&http, &url, &[], &dest, &AtomicBool::new(false), &mut |_, _| {}, pl, &start).unwrap();
            got.push(String::from_utf8(std::fs::read(&dest).unwrap()).unwrap());
            let _ = std::fs::remove_file(&dest);
        }
        assert_eq!(got, ["v13v14v15", "a13a14a15a16"]);
    }

    #[test]
    fn subtitle_playlist_without_m3u8_suffix_is_merged() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                let body = match line.split(' ').nth(1).unwrap_or("") {
                    "/subs" => "#EXTM3U\n#EXT-X-TARGETDURATION:9\n#EXTINF:9,\nc1\n#EXT-X-ENDLIST\n",
                    _ => "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHello\n",
                };
                let _ = write!(&c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        let dest = std::env::temp_dir().join(format!("dl-subs-{}.vtt", std::process::id()));
        super::small(&crate::http::Http::new(), &format!("{base}/subs"), &dest).unwrap();
        let got = std::fs::read_to_string(&dest).unwrap();
        let _ = std::fs::remove_file(&dest);
        assert!(got.starts_with("WEBVTT") && got.contains("--> 00:00:02.000\nHello"), "{got}");
    }

    #[test]
    fn stopped_radio_stream_is_kept_and_resumed_by_appending() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/radio", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut r = BufReader::new(c.try_clone().unwrap());
                    while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                    // Icecast style: no length, ignores Range, never ends.
                    let _ = write!(&c, "HTTP/1.0 200 OK\r\nContent-Type: audio/mpeg\r\nicy-br: 128\r\n\r\n");
                    while (&c).write_all(&[7u8; 4096]).is_ok() {}
                });
            }
        });
        let dest = std::env::temp_dir().join(format!("dl-radio-{}.mp3", std::process::id()));
        let _ = std::fs::remove_file(&dest);
        let f = crate::extract::file_format("radio", &url, "mp3");
        let http = crate::http::Http::new();
        let record = |limit: u64| {
            let stop = AtomicBool::new(false);
            super::http(&http, &f, &dest, &stop, &mut |done, _| if done >= limit { stop.store(true, Ordering::Relaxed) }).unwrap()
        };
        let first = record(100_000);
        assert!(first >= 100_000);
        let both = record(first + 50_000);
        assert!(both >= first + 50_000, "resume appended");
        assert_eq!(std::fs::metadata(&dest).unwrap().len(), both);
        let _ = std::fs::remove_file(&dest);
    }
}
