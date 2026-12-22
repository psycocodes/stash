//! Resumable stream downloads into app-private part files.

mod connections;

use crate::hls;
use crate::http::{Http, Stream};
use crate::model::{Format, Protocol, Subtitle};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Range size for chunked downloads; googlevideo throttles single huge responses.
const CHUNK: u64 = 10 * 1024 * 1024;
/// Part size for parallel ranged downloads.
/// Bounded so a phone keeps a few sockets and no file data in memory (parts stream to disk).
const PART: u64 = 4 * 1024 * 1024;
const RAMP_WINDOW: Duration = Duration::from_millis(400);
/// HLS segments fetched ahead of the one being written (each held in memory until its turn).
const HLS_WINDOW: usize = 2 * HLS_WORKERS;
/// Segment bytes held in memory by the whole process, shared by every stream of every job: a 1080p
/// stream can have 10 MB segments, which 8 workers would otherwise hold 80 MB of.
const MEMORY_BYTES: usize = 16 * 1024 * 1024;
/// Memory is lent in blocks of this size, so buffers are reused whatever the segment sizes.
const BLOCK: usize = 256 * 1024;
/// A segment longer than this (or of unknown length) that is not next to write is spilled to disk.
/// Up to this size every worker of a stream can hold one in memory at once; larger ones (10 s of
/// 1080p is 5–10 MB) would leave workers waiting for memory. A spill costs one local copy, made in
/// the kernel where it can (copy_file_range).
const SPILL_BYTES: u64 = (MEMORY_BYTES / HLS_WORKERS) as u64;
/// HLS segments are small and latency-bound, so they get more connections than ranged parts.
const HLS_WORKERS: usize = 8;
/// A live recording starts this many segments behind the live edge, as players do.
const LIVE_EDGE: usize = 3;
/// A live playlist that stops growing for this long (or ten target durations) has ended.
const LIVE_STALL: Duration = Duration::from_secs(60);

#[derive(Debug, PartialEq)]
pub enum Error {
    Canceled,
    Expired(u16),
    Failed(String),
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Failed(s)
    }
}

const FILE_ERROR: &str = "file error: ";

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Failed(format!("{FILE_ERROR}{e}"))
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

/// Have the kernel start writing these bytes to disk, without waiting: a file that is synced at the end
/// is then nearly all there already, instead of the whole download waiting for the disk once more.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn start_writeback(f: &File, off: u64, len: u64) {
    // Declared here as the libc crate leaves it out for Android, whose libc has it since API 26 (the app needs 29).
    unsafe extern "C" {
        fn sync_file_range(fd: std::ffi::c_int, off: i64, len: i64, flags: std::ffi::c_uint) -> std::ffi::c_int;
    }
    const WRITE: std::ffi::c_uint = 2; // SYNC_FILE_RANGE_WRITE
    // SAFETY: only takes a descriptor that `f` keeps open; a failure leaves the work to the sync.
    unsafe { sync_file_range(std::os::fd::AsRawFd::as_raw_fd(f), off as i64, len as i64, WRITE) };
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn start_writeback(_: &File, _: u64, _: u64) {}

#[cfg(windows)]
fn write_at(f: &File, mut buf: &[u8], mut off: u64) -> std::io::Result<()> {
    while !buf.is_empty() {
        let n = std::os::windows::fs::FileExt::seek_write(f, buf, off)?;
        buf = &buf[n..];
        off += n as u64;
    }
    Ok(())
}

fn open_progressive(
    client: &Http,
    url: &str,
    headers: &[(String, String)],
    range: Option<(u64, Option<u64>)>,
    cancel: &AtomicBool,
    stop: &AtomicBool,
) -> Result<(Stream, connections::Permit), Error> {
    let permit = connections::acquire(url, cancel, stop).ok_or(Error::Canceled)?;
    Ok((client.open(url, headers, range)?, permit))
}

/// Download `f` (HTTPS) to `dest`: in parallel ranged parts when the size is known and the
/// server honours ranges, else as one resumable stream.
pub fn http(client: &Http, f: &Format, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let parts_file = beside(dest, "parts");
    let wipe = || {
        // The file goes first: without its record a crash here would leave it looking complete, as it has its full length.
        let _ = std::fs::remove_file(dest);
        let _ = std::fs::remove_file(&parts_file);
        let _ = std::fs::remove_file(beside(dest, "origin"));
    };
    // A parallel partial resumes only with the size its record was written for, in a preallocated file
    // of that length. Anything else starts over, so the file is never read as a sequential prefix.
    let saved = if parts_file.exists() {
        Origin::load(dest).total.filter(|&t| dest.metadata().is_ok_and(|m| m.len() == t))
    } else {
        None
    };
    if parts_file.exists() && saved.is_none() {
        wipe();
    }
    // A partial file without a parts record came from the sequential path: keep resuming it that way.
    let sequential_partial = !parts_file.exists() && dest.metadata().is_ok_and(|m| m.len() > 0);
    if !sequential_partial {
        // A file that changed since the partial download started is downloaded again, once, at the size
        // the server now reports: the second pass ignores the size hint, which may be stale.
        let mut known = f.filesize.or(saved);
        for again in [false, true] {
            // An unknown size comes from the first part's own response (its Content-Range), so a file of
            // one part is a single request and a larger one starts without a separate size probe.
            let (total, first) = match known {
                Some(t) => (Some(t), None),
                None => match open_progressive(client, &f.url, &f.headers, Some((0, Some(PART - 1))), cancel, &AtomicBool::new(false)) {
                    Ok(first) if first.0.status == 206 => (first.0.total, Some(first)),
                    Ok((s, _)) if matches!(s.status, 403 | 410) => {
                        return Err(Error::Expired(s.status));
                    }
                    Err(Error::Canceled) => return Err(Error::Canceled),
                    _ => (None, None),
                },
            };
            // Any known size goes the ranged way, even one part: some CDNs (Bilibili's Akamai) refuse
            // requests without a closed byte range.
            let Some(t) = total.filter(|&t| t > 0) else { break };
            match parallel(client, f, t, first, dest, &parts_file, cancel, progress) {
                Err(Error::Failed(e)) if e == CHANGED && !again => {
                    wipe();
                    known = None;
                }
                Err(Error::Failed(e)) if e == NO_RANGES => {
                    wipe();
                    break;
                }
                r => return r,
            }
        }
    }
    if parts_file.exists() {
        wipe();
    }
    sequential(client, f, dest, cancel, progress)
}

const NO_RANGES: &str = "server ignores byte ranges";
const CHANGED: &str = "the file changed on the server during the download";
/// A range answer that does not match the request (other bytes, or another length): nothing from it is written.
const BAD_RANGE: &str = "server sent a range that does not match the request";

/// `<dest>.<ext>.<what>`: a record kept next to a partial download.
fn beside(dest: &Path, what: &str) -> std::path::PathBuf {
    dest.with_extension(format!("{}.{what}", dest.extension().and_then(|e| e.to_str()).unwrap_or("part")))
}

/// Which version of the remote file a partial download holds: its size and `Stream::validator`, kept
/// in `<dest>.<ext>.origin`. A resume asks only for the rest of that version (`If-Range`) and starts
/// over when the size differs or the server answers with the whole changed file.
#[derive(Clone, Default, Debug, PartialEq)]
struct Origin {
    total: Option<u64>,
    validator: Option<String>,
}

impl Origin {
    fn load(dest: &Path) -> Origin {
        let text = std::fs::read_to_string(beside(dest, "origin")).unwrap_or_default();
        let mut lines = text.lines();
        let total = lines.next().and_then(|t| t.parse().ok());
        Origin { total, validator: lines.next().filter(|v| !v.is_empty()).map(str::to_string) }
    }

    fn save(&self, dest: &Path) -> std::io::Result<()> {
        let total = self.total.map(|t| t.to_string()).unwrap_or_default();
        std::fs::write(beside(dest, "origin"), format!("{total}\n{}\n", self.validator.as_deref().unwrap_or("")))
    }

    /// The request headers for the rest of this version.
    fn headers(&self, base: &[(String, String)]) -> Vec<(String, String)> {
        base.iter().cloned().chain(self.validator.clone().map(|v| ("If-Range".to_string(), v))).collect()
    }

    /// Whether a response with `validator` comes from another version of the file.
    fn differs(&self, validator: &Option<String>) -> bool {
        matches!((&self.validator, validator), (Some(a), Some(b)) if a != b)
    }
}

/// Workers take the next missing `PART` and stream it straight to its offset.
/// Finished part indices are appended to `parts_file`, so a resume skips them. `first` is an already
/// open response for bytes `0..PART`, used for part 0.
#[allow(clippy::too_many_arguments)]
fn parallel(client: &Http, f: &Format, total: u64, first: Option<(Stream, connections::Permit)>, dest: &Path, parts_file: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let count = total.div_ceil(PART) as usize;
    let mut origin = Origin::load(dest);
    let mut saved = std::fs::read_to_string(parts_file).unwrap_or_default();
    let whole = saved.rfind(' ').map_or(0, |i| i + 1);
    if whole < saved.len() {
        // A crash or a full disk cut the last number short; the next one would join it.
        saved.truncate(whole);
        OpenOptions::new().write(true).open(parts_file)?.set_len(whole as u64)?;
    }
    let mut finished: Vec<usize> = saved.split_whitespace().filter_map(|x| x.parse().ok()).filter(|&i| i < count).collect();
    finished.sort_unstable();
    finished.dedup();
    if origin.total != Some(total) {
        // Parts of a file of another size (or of unknown origin) cannot be kept.
        finished.clear();
        std::fs::write(parts_file, "")?;
        origin = Origin { total: Some(total), validator: None };
        origin.save(dest)?;
    }
    let (headers, if_range) = (origin.headers(&f.headers), origin.validator.is_some());
    let origin = Mutex::new(origin);
    let todo: Vec<usize> = (0..count).filter(|i| finished.binary_search(i).is_err()).collect();
    let first = Mutex::new(first.filter(|_| todo.first() == Some(&0)));
    let span = |i: usize| (i as u64 * PART, ((i as u64 + 1) * PART).min(total) - 1);
    let out = OpenOptions::new().create(true).write(true).truncate(false).open(dest)?;
    out.set_len(total)?;
    let record = Mutex::new(OpenOptions::new().create(true).append(true).open(parts_file)?);
    let done = AtomicU64::new(finished.iter().map(|&i| span(i).1 - span(i).0 + 1).sum());
    let (next, stop) = (AtomicUsize::new(0), AtomicBool::new(false));
    let failure: Mutex<Option<Error>> = Mutex::new(None);
    let rollbacks = AtomicUsize::new(0);
    let discard = |bytes| {
        if bytes > 0 {
            done.fetch_sub(bytes, Ordering::Relaxed);
            rollbacks.fetch_add(1, Ordering::Relaxed);
        }
    };
    let fetch = |i: usize, after: &mut Option<Duration>| -> Result<(), Error> {
        let (start, end) = span(i);
        let opened = if i == 0 { first.lock().unwrap().take() } else { None };
        let mut response = match opened {
            Some(response) => response,
            None => open_progressive(client, &f.url, &headers, Some((start, Some(end))), cancel, &stop)?,
        };
        let s = &mut response.0;
        match s.status {
            206 | 416 if s.total.is_some_and(|t| t != total) => return Err(Error::Failed(CHANGED.into())),
            206 if s.range != Some((start, end)) || s.content_length.is_some_and(|n| n != end - start + 1) => {
                return Err(Error::Failed(BAD_RANGE.into()));
            }
            206 => {
                let mut o = origin.lock().unwrap();
                if o.differs(&s.validator) {
                    return Err(Error::Failed(CHANGED.into()));
                }
                if o.validator.is_none() && s.validator.is_some() {
                    o.validator = s.validator.clone();
                    o.save(dest)?;
                }
            }
            // With If-Range, a whole file instead of the range means it changed.
            200 if if_range => return Err(Error::Failed(CHANGED.into())),
            200 => return Err(Error::Failed(NO_RANGES.into())),
            code @ (403 | 410) => return Err(Error::Expired(code)),
            code => {
                *after = s.retry_after;
                return Err(Error::Failed(format!("HTTP {code} while downloading")));
            }
        }
        let (mut buf, mut off) = (vec![0u8; 256 * 1024], start);
        while off <= end {
            if cancel.load(Ordering::Relaxed) || stop.load(Ordering::Relaxed) {
                discard(off - start);
                return Err(Error::Canceled);
            }
            let n = match s.reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n.min((end + 1 - off) as usize),
                Err(e) => {
                    discard(off - start);
                    return Err(Error::Failed(format!("connection error: {e}")));
                }
            };
            if let Err(e) = write_at(&out, &buf[..n], off) {
                discard(off - start);
                return Err(e.into());
            }
            off += n as u64;
            done.fetch_add(n as u64, Ordering::Relaxed);
        }
        if off <= end {
            discard(off - start);
            return Err(Error::Failed("connection closed early".into()));
        }
        start_writeback(&out, start, end + 1 - start);
        Ok(())
    };
    struct WorkerExit(mpsc::Sender<()>);

    impl Drop for WorkerExit {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    let mut ramp = connections::Ramp::new();
    let target = AtomicUsize::new(ramp.workers());
    std::thread::scope(|sc| {
        let (exited, exits) = mpsc::channel();
        let mut spawned = 0;
        let mut active = 0;
        let mut sampled_at = Instant::now();
        let mut sampled_bytes = done.load(Ordering::Relaxed);
        let mut sampled_rollbacks = 0;
        loop {
            while spawned < ramp.workers()
                && next.load(Ordering::Relaxed) < todo.len()
                && !stop.load(Ordering::Relaxed)
                && !cancel.load(Ordering::Relaxed)
            {
                let worker = spawned;
                let exit = WorkerExit(exited.clone());
                let (target, next, todo, stop) = (&target, &next, &todo, &stop);
                let (fetch, failure, record) = (&fetch, &failure, &record);
                sc.spawn(move || {
                    let _exit = exit;
                    while worker < target.load(Ordering::Relaxed)
                        && !stop.load(Ordering::Relaxed)
                        && !cancel.load(Ordering::Relaxed)
                    {
                        let Some(&i) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                        let r = retry(
                            cancel,
                            |e| !stop.load(Ordering::Relaxed) && again(e) && matches!(e, Error::Failed(e) if e != NO_RANGES && e != CHANGED && e != BAD_RANGE && !e.starts_with("HTTP 4")),
                            |after| fetch(i, after),
                        );
                        if let Err(e) = r {
                            failure.lock().unwrap().get_or_insert(e);
                            stop.store(true, Ordering::Relaxed);
                            return;
                        }
                        let mut r = record.lock().unwrap();
                        let _ = r.write_all(format!("{i} ").as_bytes()); // one write: `write!` makes two
                    }
                });
                spawned += 1;
                active += 1;
            }
            if active == 0 {
                break;
            }

            let remaining = RAMP_WINDOW.saturating_sub(sampled_at.elapsed());
            if exits.recv_timeout(remaining).is_ok() {
                active -= 1;
            } else {
                let now = Instant::now();
                let bytes = done.load(Ordering::Relaxed);
                let discarded = rollbacks.load(Ordering::Relaxed);
                if discarded == sampled_rollbacks {
                    ramp.sample(now.duration_since(sampled_at), bytes.saturating_sub(sampled_bytes));
                    target.store(ramp.workers(), Ordering::Relaxed);
                }
                sampled_at = now;
                sampled_bytes = bytes;
                sampled_rollbacks = discarded;
                progress(bytes, Some(total));
            }
        }
    });
    if let Some(e) = failure.into_inner().unwrap() {
        return Err(e);
    }
    if cancel.load(Ordering::Relaxed) && next.load(Ordering::Relaxed) < todo.len() {
        return Err(Error::Canceled);
    }
    out.sync_data()?;
    let _ = std::fs::remove_file(parts_file);
    let _ = std::fs::remove_file(beside(dest, "origin"));
    progress(total, Some(total));
    Ok(total)
}

/// One resumable stream (in `CHUNK` ranges when the size is known), appending to `dest`. A live
/// radio stream (`Stream::live`) is recorded until it is stopped.
fn sequential(client: &Http, f: &Format, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let r = sequential_from(client, f, dest, cancel, progress);
    if r.is_ok() {
        let _ = std::fs::remove_file(beside(dest, "origin"));
    }
    r
}

fn sequential_from(client: &Http, f: &Format, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<u64, Error> {
    let mut out = OpenOptions::new().create(true).append(true).open(dest)?;
    let mut done = out.metadata()?.len();
    let mut total = f.filesize;
    let mut origin = Origin::load(dest);
    let restart = |out: &mut File, done: &mut u64| -> Result<(), Error> {
        out.set_len(0)?;
        out.seek(SeekFrom::Start(0))?;
        *done = 0;
        Ok(())
    };
    if total.is_some_and(|t| done > t || (done > 0 && origin.total.is_some_and(|old| old != t))) {
        restart(&mut out, &mut done)?; // a file of another size now
    }
    if total.is_some_and(|t| done >= t) {
        return Ok(done);
    }
    let chunked = total.is_some();
    let stop = AtomicBool::new(false);
    loop {
        let end = if chunked { Some((done + CHUNK - 1).min(total.unwrap() - 1)) } else { None };
        let range = if done > 0 || chunked { Some((done, end)) } else { None };
        let headers = if done > 0 { origin.headers(&f.headers) } else { f.headers.clone() };
        let mut response = open_progressive(client, &f.url, &headers, range, cancel, &stop)?;
        let s = &mut response.0;
        match s.status {
            206 if done > 0 && (origin.differs(&s.validator) || total.or(origin.total).zip(s.total).is_some_and(|(a, b)| a != b)) => {
                // Not the version the file so far came from, though the server ignored If-Range.
                restart(&mut out, &mut done)?;
                origin = Origin::default();
                total = s.total.or(total);
                continue;
            }
            206 => {
                let Some((a, b)) = s.range else { return Err(Error::Failed(BAD_RANGE.into())) };
                if a != done || end.is_some_and(|e| b > e) || s.content_length.is_some_and(|n| n.checked_sub(1) != Some(b - a)) {
                    return Err(Error::Failed(BAD_RANGE.into()));
                }
                total = s.total.or(total);
            }
            200 if done == 0 => {
                total = s.content_length.or(total);
            }
            // A live radio stream has no position to resume from: a resumed recording continues the
            // same file, and the time it was stopped is a gap.
            200 if s.live => {}
            200 => {
                // The file changed (If-Range) or the server ignores ranges: start over rather than corrupt it.
                restart(&mut out, &mut done)?;
                total = s.content_length.or(total);
                origin = Origin::default();
            }
            code @ (403 | 410) => return Err(Error::Expired(code)),
            416 if s.total == Some(done) && !origin.differs(&s.validator) && total.or(origin.total).is_none_or(|t| t == done) => return Ok(done),
            code => return Err(Error::Failed(format!("HTTP {code} while downloading"))),
        }
        if done == 0 && !s.live {
            origin = Origin { total, validator: s.validator.clone() };
            origin.save(dest)?;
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
    /// Where in the whole video the two files begin, by their playlists: 0 unless only a part was taken.
    pub starts: (f64, f64),
}

/// How much of a stream to take: all of it by default.
#[derive(Clone, Copy, Default)]
pub struct Take<'a> {
    /// `(start, end)` in seconds, see [`Options::part`](crate::Options::part).
    pub part: Option<(f64, Option<f64>)>,
    /// Counts the milliseconds of a live stream as they are recorded.
    pub recorded: Option<&'a AtomicU64>,
}

/// A downloaded media playlist: the file's extension and where it begins in the whole video.
type Got = (String, f64);

/// Download an HLS stream (master or media playlist), or one representation of a static DASH
/// manifest (`Protocol::Dash`), by concatenating its segments.
/// Resume restarts at the first segment not fully written, tracked in `<dest>.state`.
pub fn hls(client: &Http, f: &Format, max_height: Option<u32>, take: Take, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<HlsOut, Error> {
    let page = playlist(client, &f.url, &f.headers, cancel)?;
    if f.protocol == Protocol::Dash {
        // The manifest is read again, so a resumed download sees its current segment URLs.
        let pl = dash_playlist(f, &page)?;
        let (ext, start) = fetch_all(client, pl, &f.headers, take, dest, cancel, progress)?;
        return Ok(HlsOut { ext, audio: None, subtitles: vec![], starts: (start, 0.0) });
    }
    let subtitles = hls::subtitle_renditions(&page.body, &page.final_url)
        .into_iter()
        .map(|(lang, name, url)| Subtitle { lang, name, url, ext: "vtt".into(), auto: false })
        .collect();
    let (media_url, audio_url) = variant(&page, max_height)?;
    // A separate audio rendition downloads alongside the video instead of after it. Live renditions
    // number their segments alike, so both recordings start at the same sequence and stay in sync.
    let adest = dest.with_extension("audio");
    let start = OnceLock::new();
    let ((ext, begins), audio) = alongside(
        cancel,
        audio_url.map(|a| {
            let start = &start;
            move |stop: &AtomicBool| segments(client, &a, &f.headers, Take { recorded: None, ..take }, &adest, stop, &mut |_, _| {}, start)
        }),
        |stop| segments(client, &media_url, &f.headers, take, dest, stop, progress, &start),
    )?;
    let (audio, audio_begins) = audio.unzip();
    Ok(HlsOut { ext, audio, subtitles, starts: (begins, audio_begins.unwrap_or(0.0)) })
}

fn dash_playlist(f: &Format, page: &crate::http::Page) -> Result<hls::MediaPlaylist, Error> {
    let rep = f.id.strip_prefix("dash-").unwrap_or(&f.id);
    crate::dash::media_playlist(&page.body, &page.final_url, rep).map_err(Error::Failed)
}

/// The media playlist to load for `page`, a master or media playlist, and its separate audio.
fn variant(page: &crate::http::Page, max_height: Option<u32>) -> Result<(String, Option<String>), Error> {
    if !hls::is_master(&page.body) {
        return Ok((page.final_url.clone(), None));
    }
    let vs = hls::parse_master(&page.body, &page.final_url);
    let pick = hls::pick_variant(&vs, max_height).ok_or_else(|| Error::Failed("HLS master playlist has no variants".into()))?;
    Ok((pick.url.clone(), pick.audio_url.clone()))
}

/// The length in seconds of an HLS or DASH stream, from its playlists alone. `None` for a live or untimed one.
pub fn stream_length(client: &Http, f: &Format, max_height: Option<u32>) -> Option<f64> {
    let cancel = AtomicBool::new(false);
    let page = playlist(client, &f.url, &f.headers, &cancel).ok()?;
    let pl = if f.protocol == Protocol::Dash {
        dash_playlist(f, &page).ok()?
    } else if hls::is_master(&page.body) {
        let page = playlist(client, &variant(&page, max_height).ok()?.0, &f.headers, &cancel).ok()?;
        hls::parse_media(&page.body, &page.final_url)
    } else {
        hls::parse_media(&page.body, &page.final_url)
    };
    Some(pl.length()).filter(|&s| !pl.live && s > 0.0)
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

/// Another try may help: not with a full disk, and not for a stopped download.
fn again(e: &Error) -> bool {
    !matches!(e, Error::Canceled) && !matches!(e, Error::Failed(e) if e.starts_with(FILE_ERROR))
}

/// Run `f` again, up to three times, while it fails with an error `again` accepts, waiting as
/// `http::retry_delay` says (with a Retry-After `f` stored). Every retry in this file comes through here.
fn retry<T>(cancel: &AtomicBool, again: impl Fn(&Error) -> bool, mut f: impl FnMut(&mut Option<Duration>) -> Result<T, Error>) -> Result<T, Error> {
    let mut attempt = 0;
    loop {
        let mut after = None;
        match f(&mut after) {
            Err(e) if attempt < 3 && again(&e) => {
                if !crate::http::wait_for_retry(crate::http::retry_delay(attempt, after), Some(cancel)) {
                    return Err(Error::Canceled);
                }
                attempt += 1;
            }
            r => return r,
        }
    }
}

/// The error for a playlist or segment the server did not give: `Expired` when a fresh address may help.
fn refused(status: u16, what: &str) -> Error {
    match status {
        403 | 410 => Error::Expired(status),
        _ => Error::Failed(format!("HTTP {status} for HLS {what}")),
    }
}

/// Fetch a playlist, retrying a few times: some CDNs (Dailymotion) answer 403 intermittently.
fn playlist(client: &Http, url: &str, headers: &[(String, String)], cancel: &AtomicBool) -> Result<crate::http::Page, Error> {
    let h: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    retry(cancel, again, |after| {
        let page = client.get(url, &h)?;
        if page.status >= 400 {
            *after = page.retry_after;
            return Err(refused(page.status, "playlist"));
        }
        Ok(page)
    })
}

/// AES-128 keys by URL, fetched once per stream.
type Keys = Mutex<std::collections::HashMap<String, Vec<u8>>>;

/// Where a segment's body goes while `fetch_bytes` reads it into a `Buf`.
trait Sink {
    /// For each attempt, once the response's length is known (None: not announced), before its body:
    /// make room in `buf`.
    fn start(&mut self, size: Option<u64>, buf: &mut Buf) -> Result<(), Error>;
    /// `buf` is full.
    fn full(&mut self, buf: &mut Buf) -> Result<(), Error>;
    /// The body is complete.
    fn end(&mut self, _buf: &mut Buf) -> Result<(), Error> {
        Ok(())
    }
}

/// Keys and live recordings: in memory, outside `Memory`'s budget (one segment at a time).
struct Unbudgeted;

impl Sink for Unbudgeted {
    fn start(&mut self, size: Option<u64>, buf: &mut Buf) -> Result<(), Error> {
        buf.grow(size);
        Ok(())
    }

    fn full(&mut self, buf: &mut Buf) -> Result<(), Error> {
        buf.grow(Some(buf.len as u64 + 1));
        Ok(())
    }
}

/// A segment's bytes, kept in `BLOCK`-sized pieces lent by `Memory`.
#[derive(Default)]
struct Buf {
    blocks: Vec<Box<[u8]>>,
    len: usize,
}

impl Buf {
    fn chunks(&self) -> impl Iterator<Item = &[u8]> {
        self.blocks.iter().enumerate().map(|(i, b)| &b[..self.len.saturating_sub(i * BLOCK).min(BLOCK)]).take_while(|c| !c.is_empty())
    }

    fn write_to(&self, out: &mut impl Write) -> std::io::Result<()> {
        self.chunks().try_for_each(|c| out.write_all(c))
    }

    fn write_at(&self, out: &File, at: u64) -> std::io::Result<()> {
        self.chunks().enumerate().try_for_each(|(i, c)| write_at(out, c, at + (i * BLOCK) as u64))
    }

    /// Overwrite bytes from `at` (at most `len`) with `data`.
    fn put(&mut self, mut at: usize, mut data: &[u8]) {
        while !data.is_empty() {
            let b = &mut self.blocks[at / BLOCK][at % BLOCK..];
            let n = b.len().min(data.len());
            b[..n].copy_from_slice(&data[..n]);
            (at, data) = (at + n, &data[n..]);
        }
    }

    /// Add blocks from outside `Memory` (keys, live recordings) until `size` bytes fit.
    fn grow(&mut self, size: Option<u64>) {
        let want = (size.unwrap_or(1 << 20) as usize).div_ceil(BLOCK).max(1);
        while self.blocks.len() < want {
            self.blocks.push(vec![0u8; BLOCK].into_boxed_slice());
        }
    }
}

/// A segment spilled next to the output until its turn. The file is removed when this is dropped:
/// once copied in, or with the failed or canceled download.
struct Spill {
    file: File,
    _path: Removed, // after `file`, so it is closed first (Windows cannot remove an open file)
}

struct Removed(std::path::PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Remove the segments a crashed run spilled into `work`, a folder only this job uses.
pub fn remove_spills(work: &Path) {
    let Ok(rd) = std::fs::read_dir(work) else { return };
    for e in rd.flatten().filter(|e| e.file_name().to_string_lossy().contains(".seg")) {
        let _ = std::fs::remove_file(e.path());
    }
}

impl Spill {
    // Never truncate another download’s spill or follow a pre-existing symlink.
    // A crash leaves its spill files; the job's next run removes them (`remove_spills`).
    fn create(dest: &Path, i: usize) -> Result<Spill, Error> {
        static N: AtomicU64 = AtomicU64::new(0);
        loop {
            let mut path = dest.as_os_str().to_owned();
            path.push(format!(".seg{i}-{}", N.fetch_add(1, Ordering::Relaxed)));
            let path = std::path::PathBuf::from(path);
            match OpenOptions::new().create_new(true).read(true).write(true).open(&path) {
                Ok(file) => return Ok(Spill { file, _path: Removed(path) }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Copy the `n` bytes into `out` at `at` (in the kernel on Linux and Android).
    fn copy_to(&self, out: &File, at: u64, n: u64) -> Result<(), Error> {
        let (mut src, mut dst) = (&self.file, out);
        src.seek(SeekFrom::Start(0))?;
        dst.seek(SeekFrom::Start(at))?;
        if std::io::copy(&mut src.take(n), &mut dst)? != n {
            return Err(Error::Failed("a spilled HLS segment came back short".into()));
        }
        Ok(())
    }
}

/// Segment memory for the whole process: every stream of every job borrows blocks from it, up to a
/// limit. Returned blocks are kept for reuse (handing buffers between threads instead of freeing them
/// keeps glibc's per-thread arenas from holding several times the limit) until no stream is left.
struct Memory {
    st: Mutex<MemState>,
    freed: Condvar,
    /// In blocks.
    limit: usize,
}

#[derive(Default)]
struct MemState {
    /// Blocks lent to streams, which may pass `limit` by what next-to-write segments took.
    lent: usize,
    idle: Vec<Box<[u8]>>,
    streams: usize,
    /// Workers waiting for blocks.
    waiting: usize,
}

/// One stream's account with `Memory`. Its blocks count as returned when it is dropped, whatever
/// happened to the buffers.
struct Lane<'a> {
    mem: &'a Memory,
    /// Blocks lent; changed only under `mem.st`, like `waiting`.
    held: AtomicUsize,
    waiting: AtomicUsize,
    /// Index of the segment written next, which may always borrow, so no stream can stall.
    next: AtomicUsize,
}

impl Memory {
    fn new(limit: usize) -> Memory {
        Memory { st: Mutex::default(), freed: Condvar::new(), limit }
    }

    fn global() -> &'static Memory {
        static M: OnceLock<Memory> = OnceLock::new();
        M.get_or_init(|| Memory::new(MEMORY_BYTES / BLOCK))
    }

    fn lane(&self, next: usize) -> Lane<'_> {
        self.st.lock().unwrap().streams += 1;
        self.wake(); // fair shares shrank
        Lane { mem: self, held: AtomicUsize::new(0), waiting: AtomicUsize::new(0), next: AtomicUsize::new(next) }
    }

    /// Wake waiting workers; taking the lock first means none of them is between its check and its wait.
    fn wake(&self) {
        drop(self.st.lock().unwrap());
        self.freed.notify_all();
    }

    /// Lend `n` blocks for segment `index` of `lane`. Unless it is the lane's next to write (or `index`
    /// is None), wait while they don't fit in the limit, or while the lane holds its fair share and
    /// another stream is waiting: without that, one job's read-ahead could leave the others a single connection.
    fn take(&self, lane: &Lane, n: usize, index: Option<usize>, stop: &AtomicBool) -> Result<Vec<Box<[u8]>>, Error> {
        let mut g = self.st.lock().unwrap();
        let mut waiting = false;
        let r = loop {
            if stop.load(Ordering::Relaxed) {
                break Err(Error::Canceled);
            }
            let held = lane.held.load(Ordering::Relaxed);
            let fair = held < self.limit / g.streams.max(1) || g.waiting == lane.waiting.load(Ordering::Relaxed);
            if index.is_none_or(|i| i == lane.next.load(Ordering::Relaxed)) || (g.lent + n <= self.limit && fair) {
                break Ok(());
            }
            if !waiting {
                waiting = true;
                g.waiting += 1;
                lane.waiting.fetch_add(1, Ordering::Relaxed);
            }
            // The timeout also notices `stop`, which is set without a notification.
            g = self.freed.wait_timeout(g, Duration::from_millis(200)).unwrap().0;
        };
        if waiting {
            g.waiting -= 1;
            lane.waiting.fetch_sub(1, Ordering::Relaxed);
        }
        r?;
        g.lent += n;
        lane.held.fetch_add(n, Ordering::Relaxed);
        let at = g.idle.len().saturating_sub(n);
        let mut blocks = g.idle.split_off(at);
        drop(g);
        blocks.resize_with(n, || vec![0u8; BLOCK].into_boxed_slice());
        Ok(blocks)
    }

    /// Return a lane's blocks. All are kept for reuse, also those lent past the limit: freeing and
    /// reallocating them on other threads is what grows glibc's arenas.
    fn give_back(&self, lane: &Lane, mut blocks: Vec<Box<[u8]>>) {
        let mut g = self.st.lock().unwrap();
        g.lent -= blocks.len();
        lane.held.fetch_sub(blocks.len(), Ordering::Relaxed);
        g.idle.append(&mut blocks);
        drop(g);
        self.freed.notify_all();
    }
}

impl Drop for Lane<'_> {
    fn drop(&mut self) {
        let mut g = self.mem.st.lock().unwrap();
        g.lent -= *self.held.get_mut();
        g.streams -= 1;
        // An idle engine (the Android app between downloads) keeps no segment memory.
        let idle = if g.streams == 0 { std::mem::take(&mut g.idle) } else { vec![] };
        drop(g);
        self.mem.freed.notify_all();
        drop(idle);
    }
}

/// Bytes of one segment (or its byte range) into `buf`, retried a few times, decrypted when it has an AES-128 key.
/// `admit` runs once the response's length is known, before its body is read.
fn fetch_segment(client: &Http, seg: &hls::Segment, headers: &[(String, String)], keys: &Keys, cancel: &AtomicBool, buf: &mut Buf, sink: &mut dyn Sink) -> Result<(), Error> {
    fetch_bytes(client, seg, headers, cancel, buf, sink)?;
    let Some((url, iv)) = &seg.key else { return Ok(()) };
    let cached = keys.lock().unwrap().get(url).cloned();
    let key = match cached {
        Some(k) => k,
        None => {
            let mut k = Buf::default();
            fetch_bytes(client, &hls::Segment { url: url.clone(), range: None, key: None, seq: 0, duration: 0.0 }, headers, cancel, &mut k, &mut Unbudgeted)?;
            let k = k.chunks().flatten().copied().collect::<Vec<u8>>();
            keys.lock().unwrap().insert(url.clone(), k.clone());
            k
        }
    };
    decrypt(buf, &key, *iv)
}

/// AES-128-CBC with PKCS#7 padding, in place: the plaintext is never longer than the ciphertext read so far.
fn decrypt(buf: &mut Buf, key: &[u8], iv: [u8; 16]) -> Result<(), Error> {
    use aws_lc_rs::cipher::{DecryptionContext, StreamingDecryptingKey, UnboundCipherKey, AES_128};
    let bad = |_| Error::Failed("could not decrypt an HLS segment (bad key)".into());
    let mut dk = UnboundCipherKey::new(&AES_128, key).and_then(|k| StreamingDecryptingKey::cbc_pkcs7(k, DecryptionContext::Iv128(iv.into()))).map_err(bad)?;
    let mut out = vec![0u8; BLOCK + 16];
    let (mut read, mut wrote) = (0, 0);
    while read < buf.len {
        let n = (buf.len - read).min(BLOCK - read % BLOCK);
        let k = dk.update(&buf.blocks[read / BLOCK][read % BLOCK..][..n], &mut out).map_err(bad)?.written().len();
        read += n;
        buf.put(wrote, &out[..k]);
        wrote += k;
    }
    let k = dk.finish(&mut out).map_err(bad)?.written().len();
    buf.put(wrote, &out[..k]);
    buf.len = wrote + k;
    Ok(())
}

fn fetch_bytes(client: &Http, seg: &hls::Segment, headers: &[(String, String)], cancel: &AtomicBool, buf: &mut Buf, sink: &mut dyn Sink) -> Result<(), Error> {
    retry(cancel, again, |after| {
        buf.len = 0; // a retry keeps the blocks it was lent
        let range = seg.range.map(|(off, len)| (off, Some(off + len - 1)));
        let mut s = client.open(&seg.url, headers, range)?;
        if s.status >= 400 {
            *after = s.retry_after;
            return Err(refused(s.status, "segment"));
        }
        if range.is_some() && s.status != 206 {
            return Err(Error::Failed("server ignored the HLS byte range".into()));
        }
        sink.start(s.content_length.or(seg.range.map(|(_, n)| n)), buf)?;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Canceled);
            }
            if buf.len == buf.blocks.len() * BLOCK {
                sink.full(buf)?;
            }
            match s.reader.read(&mut buf.blocks[buf.len / BLOCK][buf.len % BLOCK..]) {
                Ok(0) => return sink.end(buf),
                Ok(n) => buf.len += n,
                Err(e) => return Err(Error::Failed(format!("connection error: {e}"))),
            }
        }
    })
}

/// Download a media playlist's segments with `HLS_WORKERS` connections, written in order to `dest`.
/// At most `HLS_WINDOW` segments are fetched ahead, each written straight into `dest` when it is next,
/// else held in blocks borrowed from `Memory` or spilled next to `dest` (see `Seg`);
/// `<dest>.state` records "next-index length" after each write so a resume continues at the first
/// missing segment.
#[allow(clippy::too_many_arguments)]
fn segments(client: &Http, media_url: &str, headers: &[(String, String)], take: Take, dest: &Path, cancel: &AtomicBool, progress: Progress, start: &OnceLock<u64>) -> Result<Got, Error> {
    let page = playlist(client, media_url, headers, cancel)?;
    let pl = hls::parse_media(&page.body, &page.final_url);
    if pl.encrypted {
        return Err(Error::Failed("This HLS stream uses SAMPLE-AES or DRM encryption, which is not supported".into()));
    }
    if pl.live && take.part.is_none() {
        return live(client, media_url, headers, take.recorded, dest, cancel, progress, pl, start).map(|ext| (ext, 0.0));
    }
    fetch_all(client, pl, headers, take, dest, cancel, progress)
}

/// A fetched segment waiting for its turn.
enum Done {
    Ram(Buf),
    /// Already written into the output (its length).
    Output(u64),
    Spill(Spill, u64),
}

/// The order shared by `fetch_all`'s workers and its writer.
struct Queue {
    fetch: usize,
    /// Next index to write, and the output's length up to it.
    write: usize,
    len: u64,
    done: BTreeMap<usize, Result<Done, Error>>,
}

/// One media playlist download, as its segments' sinks see it.
struct Run<'a> {
    mem: &'static Memory,
    lane: Lane<'static>,
    queue: Mutex<Queue>,
    out: File,
    dest: &'a Path,
    stop: AtomicBool,
    /// Bytes assumed for a response without a length: the largest segment so far.
    biggest: AtomicU64,
}

enum Place {
    Ram,
    /// Straight into the output at `at`: the segment is next to write.
    Output { at: u64, pos: u64 },
    Spill { spill: Spill, pos: u64 },
}

/// Segment `i` of a `Run`: into the output when it is next to write, to disk when it is large or of
/// unknown length, else into memory. An AES-128 segment stays in memory, to be decrypted whole.
struct Seg<'a, 'b> {
    run: &'a Run<'b>,
    i: usize,
    encrypted: bool,
    place: Option<Place>,
}

impl Sink for Seg<'_, '_> {
    fn start(&mut self, size: Option<u64>, buf: &mut Buf) -> Result<(), Error> {
        let run = self.run;
        // Decided once: a retry goes where the first attempt went.
        if self.place.is_none() {
            let head = { let q = run.queue.lock().unwrap(); (q.write == self.i).then_some(q.len) };
            self.place = Some(match head {
                _ if self.encrypted => Place::Ram,
                Some(at) => Place::Output { at, pos: 0 },
                None if size.is_none_or(|n| n > SPILL_BYTES) => Place::Spill { spill: Spill::create(run.dest, self.i)?, pos: 0 },
                None => Place::Ram,
            });
        }
        let want = match self.place.as_mut() {
            Some(Place::Output { pos, .. }) => {
                *pos = 0;
                1
            }
            Some(Place::Spill { spill, pos }) => {
                spill.file.set_len(0)?;
                *pos = 0;
                1
            }
            _ => (size.unwrap_or_else(|| run.biggest.load(Ordering::Relaxed)).max(1) as usize).div_ceil(BLOCK),
        };
        if want > buf.blocks.len() {
            // Memory is borrowed once the length is known, so a worker waiting for it holds none.
            let wait = matches!(self.place, Some(Place::Ram)).then_some(self.i);
            buf.blocks.extend(run.mem.take(&run.lane, want - buf.blocks.len(), wait, &run.stop)?);
        }
        Ok(())
    }

    fn full(&mut self, buf: &mut Buf) -> Result<(), Error> {
        match self.place {
            Some(Place::Ram) => buf.blocks.extend(self.run.mem.take(&self.run.lane, 1, None, &self.run.stop)?), // longer than announced
            _ => self.flush(buf)?,
        }
        Ok(())
    }

    fn end(&mut self, buf: &mut Buf) -> Result<(), Error> {
        match self.place {
            Some(Place::Ram) => Ok(()),
            _ => self.flush(buf),
        }
    }
}

impl Seg<'_, '_> {
    /// Write a file place's one block out and empty it.
    fn flush(&mut self, buf: &mut Buf) -> Result<(), Error> {
        let data = &buf.blocks[0][..buf.len];
        match self.place.as_mut() {
            Some(Place::Output { at, pos }) => {
                write_at(&self.run.out, data, *at + *pos)?;
                *pos += data.len() as u64;
            }
            Some(Place::Spill { spill, pos }) => {
                write_at(&spill.file, data, *pos)?;
                *pos += data.len() as u64;
            }
            _ => unreachable!("only file places flush"),
        }
        buf.len = 0;
        Ok(())
    }

    fn done(self, buf: Buf) -> Done {
        let run = self.run;
        let (done, bytes) = match self.place {
            Some(Place::Output { pos, .. }) => (Done::Output(pos), pos),
            Some(Place::Spill { spill, pos }) => (Done::Spill(spill, pos), pos),
            _ => {
                let n = buf.len as u64;
                run.biggest.fetch_max(n, Ordering::Relaxed);
                return Done::Ram(buf);
            }
        };
        run.biggest.fetch_max(bytes, Ordering::Relaxed);
        run.mem.give_back(&run.lane, buf.blocks);
        done
    }
}

/// Download a finished media playlist's segments, or those of a part; see `segments`. The checkpoint counts
/// within the part, which a job never changes.
fn fetch_all(client: &Http, mut pl: hls::MediaPlaylist, headers: &[(String, String)], take: Take, dest: &Path, cancel: &AtomicBool, progress: Progress) -> Result<Got, Error> {
    if pl.segments.is_empty() {
        return Err(Error::Failed("HLS playlist has no segments".into()));
    }
    let begins = take.part.map_or(Ok(0.0), |(start, end)| pl.keep(start, end))?;
    let state_file = beside(dest, "state");
    let segs: Vec<_> = pl.init.iter().chain(&pl.segments).collect();
    let count = segs.len();
    let out = OpenOptions::new().create(true).write(true).truncate(false).open(dest)?;
    let available = out.metadata()?.len();
    // A stale checkpoint must never extend a missing or truncated file with zeroes.
    let (first, len) = std::fs::read_to_string(&state_file)
        .ok()
        .and_then(|s| s.split_once(' ').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.trim().parse::<u64>().ok()?))))
        .filter(|&(first, len)| first > 0 && first <= count && len > 0 && len <= available)
        .unwrap_or((0, 0));
    out.set_len(len)?;
    let state = OpenOptions::new().create(true).write(true).truncate(false).open(&state_file)?;
    let mem = Memory::global();
    let run = Run {
        mem,
        lane: mem.lane(first),
        queue: Mutex::new(Queue { fetch: first, write: first, len, done: BTreeMap::new() }),
        out,
        dest,
        stop: AtomicBool::new(false),
        biggest: AtomicU64::new(1 << 20),
    };
    let keys = Keys::default();
    let (ready, room) = (Condvar::new(), Condvar::new());
    let result = std::thread::scope(|sc| -> Result<(), Error> {
        for _ in 0..HLS_WORKERS.min(count - first) {
            sc.spawn(|| loop {
                let i = {
                    let mut q = run.queue.lock().unwrap();
                    while q.fetch < count && q.fetch >= q.write + HLS_WINDOW && !run.stop.load(Ordering::Relaxed) {
                        q = room.wait(q).unwrap();
                    }
                    if q.fetch >= count || run.stop.load(Ordering::Relaxed) {
                        return;
                    }
                    q.fetch += 1;
                    q.fetch - 1
                };
                let mut seg = Seg { run: &run, i, encrypted: segs[i].key.is_some(), place: None };
                let mut buf = Buf::default();
                // Stops with the writer, which turns an outside cancel into `stop`; a writer error stops it too.
                let r = match fetch_segment(client, segs[i], headers, &keys, &run.stop, &mut buf, &mut seg) {
                    Ok(()) => Ok(seg.done(buf)),
                    Err(e) => {
                        run.mem.give_back(&run.lane, buf.blocks);
                        Err(e) // a spill file goes with `seg`
                    }
                };
                let failed = r.is_err();
                run.queue.lock().unwrap().done.insert(i, r);
                ready.notify_all();
                if failed {
                    return;
                }
            });
        }
        // Every way out stops the workers, which would otherwise wait for window room forever.
        let r = (|| loop {
            let (i, data) = {
                let mut q = run.queue.lock().unwrap();
                loop {
                    // Checked before queued data is taken: with segments always ready, no wait would come first.
                    if cancel.load(Ordering::Relaxed) {
                        return Err(Error::Canceled);
                    }
                    if q.write >= count {
                        return Ok(());
                    }
                    let i = q.write;
                    if let Some(d) = q.done.remove(&i) {
                        break (i, d);
                    }
                    q = ready.wait_timeout(q, Duration::from_millis(100)).unwrap().0;
                }
            };
            let len = run.queue.lock().unwrap().len;
            let n = match data? {
                Done::Ram(buf) => {
                    buf.write_at(&run.out, len)?;
                    run.mem.give_back(&run.lane, buf.blocks);
                    buf.len as u64
                }
                Done::Output(n) => n,
                Done::Spill(spill, n) => {
                    spill.copy_to(&run.out, len, n)?;
                    n
                }
            };
            // One write over the last one, never an empty file in between: a crash or a full disk keeps the old position.
            write_at(&state, format!("{:<48}", format!("{} {}", i + 1, len + n)).as_bytes(), 0)?;
            // The next segment may now go straight into the output, after these bytes.
            {
                let mut q = run.queue.lock().unwrap();
                q.write = i + 1;
                q.len = len + n;
            }
            run.lane.next.store(i + 1, Ordering::Relaxed);
            room.notify_all();
            run.mem.wake(); // the new next-to-write segment may be waiting for memory
            progress(i as u64 + 1, Some(count as u64));
        })();
        // Set under the queue lock: a worker checks `stop` under it before waiting on `room`, so it can't miss this wakeup.
        {
            let _q = run.queue.lock().unwrap();
            run.stop.store(true, Ordering::Relaxed);
        }
        room.notify_all();
        run.mem.wake(); // workers waiting for segment memory
        r
    });
    // Also drops what a failed retry or an unfinished segment left past the end.
    run.out.set_len(run.queue.lock().unwrap().len)?;
    result?;
    let _ = std::fs::remove_file(&state_file);
    let last = segs.last().map(|s| s.url.as_str()).unwrap_or("");
    let fmp4 = pl.init.is_some() || last.contains(".m4s") || last.contains(".mp4");
    Ok((if fmp4 { "mp4" } else { "ts" }.into(), begins))
}

/// Record a live media playlist from just behind its live edge: reload it about every target
/// duration and append each new segment in order, until the playlist ends, stops answering or stops
/// growing, or `stop` is set. Stopping keeps what was recorded. A resumed (paused) recording continues
/// at the live edge in the same file, and a segment that cannot be fetched is skipped rather than
/// ending the recording. `start` holds the first sequence number, shared with a separate audio recording.
/// shortcut: a paused and resumed video+audio recording can drift by the difference in where each stopped; resume both from aligned tails if that matters.
#[allow(clippy::too_many_arguments)]
fn live(client: &Http, media_url: &str, headers: &[(String, String)], recorded: Option<&AtomicU64>, dest: &Path, stop: &AtomicBool, progress: Progress, mut pl: hls::MediaPlaylist, start: &OnceLock<u64>) -> Result<String, Error> {
    let mut out = OpenOptions::new().create(true).append(true).open(dest)?;
    let mut bytes = out.metadata()?.len();
    let keys = Keys::default();
    let fmp4 = pl.init.is_some();
    if let Some(init) = pl.init.as_ref().filter(|_| bytes == 0) {
        let mut b = Buf::default();
        fetch_segment(client, init, headers, &keys, stop, &mut b, &mut Unbudgeted)?;
        b.write_to(&mut out)?;
    }
    let mut next = *start.get_or_init(|| pl.segments.iter().rev().nth(LIVE_EDGE - 1).or(pl.segments.first()).map_or(0, |s| s.seq));
    let mut fresh = Instant::now();
    let mut loaded = Instant::now();
    // One buffer, reused for every segment.
    let mut buf = Buf::default();
    loop {
        let (mut got, from) = (false, next);
        for s in pl.segments.iter().filter(|s| s.seq >= from) {
            match fetch_segment(client, s, headers, &keys, stop, &mut buf, &mut Unbudgeted) {
                Ok(()) => {
                    buf.write_to(&mut out)?;
                    bytes += buf.len as u64;
                    got = true;
                    if let Some(ms) = recorded {
                        ms.fetch_add((s.duration * 1000.0) as u64, Ordering::Relaxed);
                    }
                    progress(bytes, None);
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
        pl = match playlist(client, media_url, headers, stop) {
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

// Decide per URL. Never copy media cookies or authorization to a caption server.
fn subtitle_headers(url: &str) -> &'static [(&'static str, &'static str)] {
    use crate::extract::wikimedia;
    if wikimedia::matches(&crate::http::host_of(url)) {
        &[("User-Agent", wikimedia::USER_AGENT)]
    } else {
        &[]
    }
}

/// Download a small text resource (subtitles) to `dest`. A segmented WebVTT playlist is fetched segment by
/// segment and merged into one document; a live one is refused, since only its current window would be saved.
pub fn small(client: &Http, url: &str, dest: &Path, cancel: &AtomicBool) -> Result<(), Error> {
    let get = |u: &str| -> Result<crate::http::Page, Error> {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Canceled);
        }
        let headers = subtitle_headers(u);
        // One retry for a dropped pooled connection or a temporary refusal.
        match client.get(u, headers) {
            Ok(page) if matches!(page.status, 429 | 503) => {
                let delay = crate::http::retry_delay(0, page.retry_after);
                if !crate::http::wait_for_retry(delay, Some(cancel)) {
                    return Err(Error::Canceled);
                }
            }
            Ok(page) => return Ok(page),
            Err(_) if cancel.load(Ordering::Relaxed) => return Err(Error::Canceled),
            Err(_) => {}
        }
        Ok(client.get(u, headers)?)
    };
    // Never half a file: one that exists is not fetched again.
    let whole = |text: String| -> Result<(), Error> {
        let tmp = beside(dest, "tmp");
        std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, dest)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.into()
        })
    };
    let page = get(url)?;
    if page.status >= 400 {
        return Err(Error::Failed(format!("subtitle download failed (HTTP {})", page.status)));
    }
    // HLS subtitle renditions are segment playlists whatever their URL looks like.
    if page.body.trim_start().starts_with("#EXTM3U") {
        let pl = hls::try_parse_media(&page.body, &page.final_url)?;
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
        return whole(merged);
    }
    if page.body.trim().is_empty() {
        return Err(Error::Failed("subtitle download failed (empty file)".into()));
    }
    whole(page.body)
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
mod memory_tests {
    use super::{Buf, Error, Memory, BLOCK};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::ScopedJoinHandle;
    use std::time::{Duration, Instant};

    /// Sets the flag when dropped, so a failing assertion stops waiting threads instead of hanging the test.
    struct StopOnDrop<'a>(&'a AtomicBool);
    impl Drop for StopOnDrop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    fn still_waiting<T>(h: &ScopedJoinHandle<T>) -> bool {
        std::thread::sleep(Duration::from_millis(300));
        !h.is_finished()
    }

    /// Join `h`; if it is still blocked after 5 s, stop it and fail rather than hang.
    fn join<T>(h: ScopedJoinHandle<T>, stop: &AtomicBool) -> T {
        let t = Instant::now();
        while !h.is_finished() && t.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let finished = h.is_finished();
        if !finished {
            stop.store(true, Ordering::Relaxed);
        }
        let r = h.join().unwrap();
        assert!(finished, "still waiting for memory");
        r
    }

    #[test]
    fn next_segment_never_waits_and_others_wait_for_room() {
        let (mem, stop) = (Memory::new(4), AtomicBool::new(false));
        let lane = mem.lane(0);
        let ahead = mem.take(&lane, 4, Some(1), &stop).unwrap();
        // Over the limit, yet the next segment to write gets its blocks at once.
        let head = std::thread::scope(|s| join(s.spawn(|| mem.take(&lane, 3, Some(0), &stop)), &stop)).expect("the next segment waited");
        assert_eq!(mem.st.lock().unwrap().lent, 7);
        std::thread::scope(|s| {
            let _guard = StopOnDrop(&stop);
            let w = s.spawn(|| mem.take(&lane, 1, Some(2), &stop));
            assert!(still_waiting(&w));
            // Segments 0 and 1 are written: segment 2 fits again.
            mem.give_back(&lane, head);
            lane.next.store(2, Ordering::Relaxed);
            mem.give_back(&lane, ahead);
            let b = join(w, &stop).unwrap();
            mem.give_back(&lane, b);
        });
        // Every returned block is kept for reuse.
        assert_eq!(mem.st.lock().unwrap().idle.len(), 7);
        stop.store(true, Ordering::Relaxed);
        assert!(matches!(mem.take(&lane, 9, Some(5), &stop), Err(Error::Canceled)));
    }

    #[test]
    fn a_stream_over_its_share_gives_way_to_a_waiting_one() {
        let (mem, stop) = (Memory::new(8), AtomicBool::new(false));
        let (a, b) = (mem.lane(0), mem.lane(0));
        let a1 = mem.take(&a, 6, Some(1), &stop).unwrap(); // over its share of 4, as nobody waits
        std::thread::scope(|s| {
            let _guard = StopOnDrop(&stop);
            let wb = s.spawn(|| mem.take(&b, 3, Some(1), &stop)); // does not fit yet
            while mem.st.lock().unwrap().waiting == 0 {
                std::thread::sleep(Duration::from_millis(5));
            }
            // Two blocks are free, but a already holds its share and b is waiting.
            let wa = s.spawn(|| mem.take(&a, 2, Some(2), &stop));
            assert!(still_waiting(&wa));
            mem.give_back(&a, a1);
            assert_eq!(join(wb, &stop).unwrap().len(), 3);
            assert_eq!(join(wa, &stop).unwrap().len(), 2);
        });
    }

    #[test]
    fn last_stream_leaving_frees_idle_blocks() {
        let (mem, stop) = (Memory::new(8), AtomicBool::new(false));
        let (a, b) = (mem.lane(0), mem.lane(0));
        let blocks = mem.take(&a, 3, None, &stop).unwrap();
        mem.give_back(&a, blocks);
        let lost = mem.take(&b, 2, None, &stop).unwrap(); // reuses idle blocks
        drop(lost); // as on an error: dropping the lane settles its account
        drop(b);
        let counts = |m: &Memory| {
            let g = m.st.lock().unwrap();
            (g.lent, g.idle.len(), g.streams)
        };
        assert_eq!(counts(&mem), (0, 1, 1));
        drop(a);
        assert_eq!(counts(&mem), (0, 0, 0));
    }

    #[test]
    fn decrypts_in_place_across_blocks() {
        use aws_lc_rs::cipher::{EncryptionContext, PaddedBlockEncryptingKey, UnboundCipherKey, AES_128};
        let (key, iv) = ([7u8; 16], [9u8; 16]);
        let plain: Vec<u8> = (0..(2 * BLOCK + 1000)).map(|i| (i % 253) as u8).collect();
        let mut data = plain.clone();
        let ek = PaddedBlockEncryptingKey::cbc_pkcs7(UnboundCipherKey::new(&AES_128, &key).unwrap()).unwrap();
        ek.less_safe_encrypt(&mut data, EncryptionContext::Iv128(iv.into())).unwrap();
        let mut buf = Buf::default();
        buf.grow(Some(data.len() as u64));
        buf.put(0, &data);
        buf.len = data.len();
        super::decrypt(&mut buf, &key, iv).unwrap();
        assert!(buf.chunks().flatten().copied().eq(plain.iter().copied()));
        assert!(super::decrypt(&mut buf, &[1u8; 16], iv).is_err());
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

    /// The file a `versioned` server holds: its body and ETag, which a test may swap.
    type Version = Arc<std::sync::Mutex<(Vec<u8>, String)>>;

    /// Serves `/f` with ETag, byte ranges and If-Range: a range of another version gets the whole file
    /// (200), as RFC 9110 says. Counts requests.
    fn versioned(body: Vec<u8>, etag: &str) -> (String, Version, Arc<AtomicUsize>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/f", l.local_addr().unwrap());
        let file: Version = Arc::new(std::sync::Mutex::new((body, etag.to_string())));
        let hits = Arc::new(AtomicUsize::new(0));
        let (f, n) = (file.clone(), hits.clone());
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let (f, n) = (f.clone(), n.clone());
                std::thread::spawn(move || {
                    let mut r = BufReader::new(c.try_clone().unwrap());
                    let (mut range, mut if_range, mut line) = (None, None, String::new());
                    while r.read_line(&mut line).unwrap() > 2 {
                        let l = line.to_ascii_lowercase();
                        if let Some(v) = l.strip_prefix("range: bytes=") {
                            let (a, b) = v.trim().split_once('-').unwrap();
                            range = Some((a.parse::<usize>().unwrap(), b.parse::<usize>().ok()));
                        }
                        if l.starts_with("if-range:") {
                            if_range = Some(line[9..].trim().to_string());
                        }
                        line.clear();
                    }
                    n.fetch_add(1, Ordering::SeqCst);
                    let (body, etag) = f.lock().unwrap().clone();
                    let range = range.filter(|_| if_range.as_ref().is_none_or(|v| *v == etag));
                    let (a, b, head) = match range {
                        Some((a, b)) => {
                            let b = b.unwrap_or(body.len() - 1).min(body.len() - 1);
                            (a, b, format!("206 Partial Content\r\nContent-Range: bytes {a}-{b}/{}", body.len()))
                        }
                        None => (0, body.len() - 1, "200 OK".to_string()),
                    };
                    let _ = write!(&c, "HTTP/1.1 {head}\r\nETag: {etag}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b + 1 - a);
                    let _ = (&c).write_all(&body[a..=b]);
                });
            }
        });
        (url, file, hits)
    }

    fn bytes(n: usize, seed: usize) -> Vec<u8> {
        (0..n).map(|i| ((i * 7 + seed) % 251) as u8).collect()
    }

    /// A ranged download stopped after its first part: the part on disk and its records.
    fn stopped_after_part_0(dest: &std::path::Path, body: &[u8], etag: &str) {
        let mut partial = body[..super::PART as usize].to_vec();
        partial.resize(body.len(), 0);
        std::fs::write(dest, partial).unwrap();
        std::fs::write(super::beside(dest, "parts"), "0 ").unwrap();
        super::Origin { total: Some(body.len() as u64), validator: Some(etag.into()) }.save(dest).unwrap();
    }

    #[test]
    fn ranged_resume_continues_the_same_file_and_restarts_a_changed_one() {
        let size = 2 * super::PART as usize + 100;
        let (old, new) = (bytes(size, 1), bytes(size, 2));
        for changed in [false, true] {
            let (url, file, hits) = versioned(old.clone(), "\"v1\"");
            let dir = std::env::temp_dir().join(format!("dl-ifrange-{}-{changed}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let dest = dir.join("media.mp4");
            stopped_after_part_0(&dest, &old, "\"v1\"");
            if changed {
                *file.lock().unwrap() = (new.clone(), "\"v2\"".into()); // same size, new content
            }
            let mut f = crate::extract::file_format("x", &url, "mp4");
            f.filesize = Some(size as u64);
            super::http(&crate::http::Http::new(), &f, &dest, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
            let got = std::fs::read(&dest).unwrap();
            let names: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name()).collect();
            let _ = std::fs::remove_dir_all(&dir);
            if changed {
                assert!(got == new, "a changed file is downloaded again");
            } else {
                assert!(got == old, "content differs");
                assert_eq!(hits.load(Ordering::SeqCst), 2, "only parts 1 and 2 are fetched");
            }
            assert_eq!(names, ["media.mp4"], "records are removed when done");
        }
    }

    #[test]
    fn ranged_resume_discards_a_stale_size_hint_and_missing_output() {
        let old = bytes(super::PART as usize + 123, 1);
        for missing in [false, true] {
            let dir = folder(if missing { "lost-output" } else { "stale-size" });
            let dest = dir.join("media.mp4");
            stopped_after_part_0(&dest, &old, "\"v1\"");
            let new = if missing {
                std::fs::remove_file(&dest).unwrap();
                old.clone()
            } else {
                bytes(old.len() + 100, 2)
            };
            let (url, _, _) = versioned(new.clone(), if missing { "\"v1\"" } else { "\"v2\"" });
            let mut f = crate::extract::file_format("x", &url, "mp4");
            f.filesize = Some(old.len() as u64);
            super::http(&crate::http::Http::new(), &f, &dest, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
            assert!(std::fs::read(&dest).unwrap() == new);
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_part_number_cut_short_is_not_taken_for_another() {
        let body = bytes(super::PART as usize * 12 + 5, 3);
        let (url, _, hits) = versioned(body.clone(), "\"v1\"");
        let dir = folder("torn-record");
        let dest = dir.join("media.mp4");
        stopped_after_part_0(&dest, &body, "\"v1\"");
        std::fs::write(super::beside(&dest, "parts"), "0 1").unwrap(); // died while writing "11 "
        let mut f = crate::extract::file_format("x", &url, "mp4");
        f.filesize = Some(body.len() as u64);
        super::http(&crate::http::Http::new(), &f, &dest, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        assert!(std::fs::read(&dest).unwrap() == body, "part 1 was never saved");
        assert_eq!(hits.load(Ordering::SeqCst), 12, "part 0 is kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn streamed_resume_starts_over_when_the_file_changed() {
        let (old, new) = (bytes(300_000, 1), bytes(300_000, 2));
        for changed in [false, true] {
            let (url, file, _) = versioned(old.clone(), "\"v1\"");
            let dest = std::env::temp_dir().join(format!("dl-ifrange-seq-{}-{changed}.mp4", std::process::id()));
            // A partial file without a parts record resumes as one stream.
            std::fs::write(&dest, &old[..1000]).unwrap();
            super::Origin { total: None, validator: Some("\"v1\"".into()) }.save(&dest).unwrap();
            if changed {
                *file.lock().unwrap() = (new.clone(), "\"v2\"".into());
            }
            let f = crate::extract::file_format("x", &url, "mp4");
            super::http(&crate::http::Http::new(), &f, &dest, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
            let got = std::fs::read(&dest).unwrap();
            let left = super::beside(&dest, "origin").exists();
            let _ = std::fs::remove_file(&dest);
            assert!(got == if changed { new.clone() } else { old.clone() }, "changed: {changed}");
            assert!(!left, "origin record removed");
        }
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
            assert_eq!(super::live(&http, &url, &[], None, &dest, &AtomicBool::new(false), &mut |_, _| {}, pl, &std::sync::OnceLock::new()).unwrap(), "mp4");
        }
        // The init segment once, then each session's segments.
        assert_eq!(std::fs::read(&dest).unwrap(), b"IAA");
        let _ = std::fs::remove_file(&dest);
    }

    /// Serves `/v.m3u8` listing `segs` (path, body, sent with a length, bytes per write with 20 ms
    /// pauses or 0 for at once) and `/k`, the AES-128 key `[7; 16]`, under `key_line` when given.
    fn serve_hls(segs: Vec<(&'static str, Vec<u8>, bool, usize)>, key_line: &'static str) -> String {
        serve_gated(segs, key_line, None)
    }

    // Hold the head until read-ahead reaches the state under test, even on a busy builder.
    fn serve_gated(segs: Vec<(&'static str, Vec<u8>, bool, usize)>, key_line: &'static str, gate: Option<Arc<AtomicBool>>) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let list: String = segs.iter().map(|(p, ..)| format!("#EXTINF:1,\n{p}\n")).collect();
        let playlist = format!("#EXTM3U\n#EXT-X-TARGETDURATION:1\n{key_line}{list}#EXT-X-ENDLIST\n").into_bytes();
        let segs = Arc::new(segs);
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let (segs, playlist, gate) = (segs.clone(), playlist.clone(), gate.clone());
                std::thread::spawn(move || {
                    let mut r = BufReader::new(c.try_clone().unwrap());
                    let mut line = String::new();
                    r.read_line(&mut line).unwrap();
                    while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                    let path = line.split(' ').nth(1).unwrap_or("").trim_start_matches('/').to_string();
                    if segs.first().is_some_and(|s| s.0 == path) && let Some(gate) = gate {
                        let start = std::time::Instant::now();
                        while !gate.load(Ordering::Acquire) && start.elapsed() < std::time::Duration::from_secs(30) {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                        }
                    }
                    let (body, sized, step) = match segs.iter().find(|s| s.0 == path) {
                        Some((_, b, sized, step)) => (b.clone(), *sized, *step),
                        None if path == "k" => (vec![7u8; 16], true, 0),
                        None => (playlist, true, 0),
                    };
                    let length = if sized { format!("Content-Length: {}\r\n", body.len()) } else { String::new() };
                    let _ = write!(&c, "HTTP/1.1 200 OK\r\n{length}Connection: close\r\n\r\n");
                    for piece in body.chunks(if step == 0 { body.len().max(1) } else { step }) {
                        if (&c).write_all(piece).is_err() {
                            return;
                        }
                        if step > 0 {
                            std::thread::sleep(std::time::Duration::from_millis(20));
                        }
                    }
                });
            }
        });
        format!("{base}/v.m3u8")
    }

    /// A fresh empty folder for one test's output.
    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn spills(dir: &std::path::Path) -> Vec<String> {
        std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.contains(".seg")).collect()
    }

    /// Download `url` into `dest` on a thread; a stall fails the test instead of hanging it.
    fn download(url: String, dest: std::path::PathBuf, cancel: Arc<AtomicBool>) -> std::sync::mpsc::Receiver<Result<String, String>> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = super::segments(&crate::http::Http::new(), &url, &[], Default::default(), &dest, &cancel, &mut |_, _| {}, &std::sync::OnceLock::new()).map(|got| got.0);
            let _ = tx.send(r.map_err(|e| format!("{e:?}")));
        });
        rx
    }

    #[test]
    fn a_part_fetches_only_its_segments_and_resumes() {
        let dir = folder("hls-part");
        let url = serve_hls(["a", "b", "c", "d", "e", "f"].map(|n| (n, n.repeat(3).into_bytes(), true, 0)).to_vec(), "");
        let take = super::Take { part: Some((3.2, Some(4.0))), recorded: None };
        for (i, partial) in [None, Some("CCC")].into_iter().enumerate() {
            let dest = dir.join(format!("{i}.ts"));
            if let Some(data) = partial {
                std::fs::write(&dest, data).unwrap();
                std::fs::write(super::beside(&dest, "state"), "1 3").unwrap();
            }
            let got = super::segments(&crate::http::Http::new(), &url, &[], take, &dest, &AtomicBool::new(false), &mut |_, _| {}, &std::sync::OnceLock::new()).unwrap();
            assert_eq!(got.1, 2.0, "it begins one segment before the one that holds the start");
            assert_eq!(std::fs::read_to_string(&dest).unwrap(), if partial.is_some() { "CCCddd" } else { "cccddd" });
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hls_resume_checks_the_checkpoint_against_the_file_and_playlist() {
        let dir = folder("hls-resume");
        let url = serve_hls(vec![("a", b"abc".to_vec(), true, 0), ("b", b"def".to_vec(), true, 0)], "");
        for (i, (partial, state, expected)) in [
            (None, "1 3", "abcdef"),
            (Some("a"), "1 3", "abcdef"),
            (Some("old"), "3 3", "abcdef"),
            (Some("old"), "1 0", "abcdef"),
            (Some("ABCextra"), "1 3", "ABCdef"),
        ].into_iter().enumerate() {
            let dest = dir.join(format!("{i}.ts"));
            if let Some(data) = partial {
                std::fs::write(&dest, data).unwrap();
            }
            std::fs::write(super::beside(&dest, "state"), state).unwrap();
            let rx = download(url.clone(), dest.clone(), Arc::default());
            rx.recv_timeout(std::time::Duration::from_secs(15)).expect("stalled").unwrap();
            assert_eq!(std::fs::read(&dest).unwrap(), expected.as_bytes(), "case {i}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn segments_go_to_the_output_memory_or_disk_and_come_out_in_order() {
        let big = super::SPILL_BYTES as usize + 1;
        let segs = vec![
            ("s1", vec![1u8; big], true, 0),
            ("s2", vec![2u8; 1000], true, 0),
            ("s3", vec![3u8; big], true, 0),
            ("s4", vec![4u8; 5000], false, 0), // no length: spilled unless next
            ("s5", vec![5u8; 3 * big], true, 0),
        ];
        let want: Vec<u8> = segs.iter().flat_map(|s| s.1.clone()).collect();
        let dir = folder("placement");
        let dest = dir.join("v.ts");
        let rx = download(serve_hls(segs, ""), dest.clone(), Arc::default());
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(60)).expect("stalled"), Ok("ts".to_string()));
        let got = std::fs::read(&dest).unwrap();
        assert!(got == want, "content differs ({} vs {} bytes)", got.len(), want.len());
        assert_eq!(spills(&dir), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn canceled_download_removes_its_spilled_segments() {
        let big = super::SPILL_BYTES as usize + 1;
        // The first segment trickles in, so the large ones after it are spilled while they wait.
        let segs = vec![("s1", vec![1u8; 100_000], true, 2000), ("s2", vec![2u8; big], true, 0), ("s3", vec![3u8; big], true, 0)];
        let dir = folder("cancel");
        let cancel = Arc::new(AtomicBool::new(false));
        let rx = download(serve_hls(segs, ""), dir.join("v.ts"), cancel.clone());
        let t = std::time::Instant::now();
        while spills(&dir).len() < 2 && t.elapsed() < std::time::Duration::from_secs(20) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(spills(&dir).len(), 2, "segments 2 and 3 were spilled");
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(20)).expect("stalled"), Err("Canceled".to_string()));
        assert_eq!(spills(&dir), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn writer_error_with_a_full_window_stops_workers_and_leaves_other_spill_files_alone() {
        // Unknown lengths force spills while the first segment holds the window open.
        let mut segs = vec![("head", vec![0u8; 100], true, 0)];
        segs.extend(vec![("other", vec![1u8; 5000], false, 0); super::HLS_WINDOW]);
        let dir = folder("state-error");
        let dest = dir.join("v.ts");
        std::fs::write(dir.join("v.ts.seg1"), "keep").unwrap(); // not ours: another download's spill file
        // The state file opens but can't be written: address 0 of this process is not mapped.
        std::os::unix::fs::symlink("/proc/self/mem", super::beside(&dest, "state")).unwrap();
        let gate = Arc::new(AtomicBool::new(false));
        let rx = download(serve_gated(segs, "", Some(gate.clone())), dest.clone(), Arc::default());
        let t = std::time::Instant::now();
        while spills(&dir).len() < super::HLS_WINDOW && t.elapsed() < std::time::Duration::from_secs(20) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(std::fs::read(dir.join("v.ts.seg1")).ok().as_deref(), Some(&b"keep"[..]), "another download's spill file was truncated or removed");
        assert_eq!(spills(&dir).len(), super::HLS_WINDOW, "read-ahead window filled");
        gate.store(true, Ordering::Release);
        let r = rx.recv_timeout(std::time::Duration::from_secs(30)).expect("stalled");
        assert!(matches!(&r, Err(e) if e.contains("file error")), "the state file error fails the download: {r:?}");
        assert_eq!(spills(&dir), vec!["v.ts.seg1".to_string()], "our spill files are removed, the other one is not");
        assert_eq!(std::fs::read(dir.join("v.ts.seg1")).unwrap(), b"keep");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aes_128_segments_are_decrypted_whatever_their_size() {
        use aws_lc_rs::cipher::{EncryptionContext, PaddedBlockEncryptingKey, UnboundCipherKey, AES_128};
        let iv = [3u8; 16];
        let plain = [vec![1u8; super::SPILL_BYTES as usize + 5], vec![2u8; 70_000]];
        let enc = |p: &Vec<u8>| {
            let mut d = p.clone();
            let k = PaddedBlockEncryptingKey::cbc_pkcs7(UnboundCipherKey::new(&AES_128, &[7u8; 16]).unwrap()).unwrap();
            k.less_safe_encrypt(&mut d, EncryptionContext::Iv128(iv.into())).unwrap();
            d
        };
        let segs = vec![("s1", enc(&plain[0]), true, 0), ("s2", enc(&plain[1]), false, 0)];
        let dir = folder("aes");
        let dest = dir.join("v.ts");
        let rx = download(serve_hls(segs, "#EXT-X-KEY:METHOD=AES-128,URI=\"k\",IV=0x03030303030303030303030303030303\n"), dest.clone(), Arc::default());
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(60)).expect("stalled"), Ok("ts".to_string()));
        assert!(std::fs::read(&dest).unwrap() == plain.concat(), "decrypted content differs");
        let _ = std::fs::remove_dir_all(&dir);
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
            super::live(&http, &url, &[], None, &dest, &AtomicBool::new(false), &mut |_, _| {}, pl, &start).unwrap();
            got.push(String::from_utf8(std::fs::read(&dest).unwrap()).unwrap());
            let _ = std::fs::remove_file(&dest);
        }
        assert_eq!(got, ["v13v14v15", "a13a14a15a16"]);
    }

    #[test]
    fn caption_user_agent_only_applies_to_commons() {
        let ua = [("User-Agent", crate::extract::wikimedia::USER_AGENT)];
        assert_eq!(super::subtitle_headers("https://commons.wikimedia.org/w/api.php?action=timedtext"), ua);
        assert!(super::subtitle_headers("https://commons.wikimedia.org.example.org/track").is_empty());
    }

    #[test]
    fn subtitle_retries_a_temporary_refusal_once() {
        let dir = folder("subtitle-retry");
        let dest = dir.join("captions.vtt");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/track", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for (status, body) in [("429 Too Many Requests", ""), ("200 OK", "WEBVTT\n\nhello")] {
                let (mut sock, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(&sock);
                while reader.read_line(&mut String::new()).unwrap() > 2 {}
                write!(sock, "HTTP/1.1 {status}\r\nRetry-After: 0\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            }
        });
        let http = crate::http::Http::new();
        super::small(&http, &url, &dest, &AtomicBool::new(false)).unwrap();
        server.join().unwrap();
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "WEBVTT\n\nhello");
        assert_eq!(super::small(&http, &url, &dest, &AtomicBool::new(true)), Err(super::Error::Canceled));
        std::fs::remove_dir_all(dir).unwrap();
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
        super::small(&crate::http::Http::new(), &format!("{base}/subs"), &dest, &AtomicBool::new(false)).unwrap();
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
