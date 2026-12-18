//! The queue runner shared by every platform.

use crate::command::{self, Command};
use crate::download::{self, Error as DlError};
use crate::extract;
use crate::http::Http;
use crate::jobs::{ExpectedMedia, Job, Kind, Output, Part, Role, State, Store, now, sanitize};
use crate::model::{Extracted, Mode, Options};
use crate::select::{self, Caps, Plan};
use crate::storage;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_ATTEMPTS: u32 = 3;

pub struct Engine {
    dir: PathBuf,
    http: Http,
    caps: Caps,
    store: Mutex<Store>,
    cancels: Mutex<HashMap<u64, Arc<AtomicBool>>>,
    /// Set by `stop_all`: no queued job starts any more.
    draining: AtomicBool,
    /// When progress was last written to disk; progress ticks save at most every `PROGRESS_SAVE`.
    saved: Mutex<Instant>,
}

/// Bytes the work folder still has to gain: what is missing from the streams, plus a second copy of
/// them while ffmpeg or MediaMuxer joins separate video and audio or changes the container, and one more
/// when the finished file is copied out of app storage.
fn space_needed(total: Option<u64>, plan: &Plan, on_disk: u64, copy_out: bool) -> u64 {
    let Some(total) = total else { return 0 };
    let second_copy = plan.video.is_some() && plan.audio.is_some() || plan.single.as_ref().is_some_and(|f| f.ext != plan.ext);
    // shortcut: media_muxer stands for Android, which always copies out through the Storage Access Framework to storage that usually shares this free space; a folder on an SD card makes this too strict.
    total.saturating_sub(on_disk) + if second_copy { total } else { 0 } + if copy_out { total } else { 0 }
}

const PROGRESS_SAVE: Duration = Duration::from_secs(2);

/// Failures worth another attempt: network trouble, an overloaded server (HTTP 429 or 5xx), a
/// stalled or cut-short transfer.
/// Anything else (not found, private, paid, DRM, unsupported) fails at once.
fn transient(e: &str) -> bool {
    const MARKERS: [&str; 8] = [
        "request to ", "download from ", "reading response failed", "connection error", "connection closed early",
        "download stalled", "sent more bytes", "invalid JSON from",
    ];
    let busy = e.match_indices("HTTP ").any(|(i, _)| {
        let code = &e.as_bytes()[i + 5..];
        code.len() >= 3 && code[..3].iter().all(u8::is_ascii_digit) && (code[0] == b'5' || &code[..3] == b"429")
    });
    busy || MARKERS.iter().any(|m| e.contains(m))
}

impl Engine {
    pub fn open(dir: &Path, caps: Caps) -> Result<Engine, String> {
        std::fs::create_dir_all(dir.join("work")).map_err(|e| format!("cannot create data folder: {e}"))?;
        let mut store = Store::load(dir)?;
        for job in &mut store.jobs {
            // Re-plan pending audio jobs created before the finaliser could strip video.
            if job.state == State::Downloaded && job.options.mode == Mode::Audio
                && job.output.as_ref().is_some_and(|out| out.expected_media.is_none())
            {
                job.state = State::Queued;
            }
        }
        // Work folders of removed, finished or cancelled jobs are leftovers from a crash or a kill.
        crate::storage::sweep_work(&dir.join("work"), |id| store.jobs.iter().any(|j| j.id == id && !matches!(j.state, State::Done | State::Canceled)));
        let _ = std::fs::remove_file(dir.join("jobs.json.tmp")); // a save that died before its rename
        crate::persist::init(dir);
        let e = Engine { dir: dir.to_path_buf(), http: Http::new(), caps, store: Mutex::new(store), cancels: Mutex::default(), draining: AtomicBool::new(false), saved: Mutex::new(Instant::now()) };
        e.save();
        Ok(e)
    }

    fn save(&self) {
        *self.saved.lock().unwrap() = Instant::now();
        let mut st = self.store.lock().unwrap();
        if let Err(e) = st.save(&self.dir) {
            eprintln!("download-engine: {e}");
        }
    }

    fn update<R>(&self, id: u64, f: impl FnOnce(&mut Job) -> R) -> Option<R> {
        let r = {
            let mut st = self.store.lock().unwrap();
            st.get(id).map(|j| {
                j.updated = now();
                f(j)
            })
        };
        self.save();
        r
    }

    fn work_dir(&self, id: u64) -> PathBuf {
        self.dir.join("work").join(id.to_string())
    }

    pub fn prefs(&self) -> Options {
        self.store.lock().unwrap().prefs.clone()
    }

    pub fn set_prefs(&self, o: Options) -> Result<(), String> {
        o.validate()?;
        self.store.lock().unwrap().prefs = o;
        self.save();
        Ok(())
    }

    /// Parse without touching the network, for the confirmation UI.
    pub fn preview(&self, text: &str, base: &Options) -> Result<Command, String> {
        command::parse(text, base)
    }

    /// Queue every link in `text`. Options come from `base` plus any words in the text.
    pub fn submit(&self, text: &str, base: &Options) -> Result<Vec<Job>, String> {
        let cmd = command::parse(text, base)?;
        if cmd.urls.is_empty() {
            return Err("No link found in the text".into());
        }
        let mut out = Vec::new();
        {
            let mut st = self.store.lock().unwrap();
            for u in cmd.urls {
                let j = st.add(Kind::Download, u.clone(), cmd.options.clone());
                j.site = extract::site_for(&u).map(str::to_string);
                out.push(j.clone());
            }
        }
        self.save();
        Ok(out)
    }

    pub fn jobs(&self) -> Vec<Job> {
        self.store.lock().unwrap().jobs.clone()
    }

    /// Jobs changed and removed after store revision `since`; see [`crate::jobs::Changes`].
    pub fn changes_since(&self, since: u64) -> crate::jobs::Changes {
        self.store.lock().unwrap().changes_since(since)
    }

    pub fn has_work(&self) -> bool {
        self.store.lock().unwrap().jobs.iter().any(|j| matches!(j.state, State::Queued | State::Running))
    }

    /// pause | resume | cancel | retry | remove | stop (save a live recording)
    pub fn control(&self, id: u64, action: &str) -> Result<(), String> {
        let flag = self.cancels.lock().unwrap().get(&id).cloned();
        let running = flag.is_some();
        let mut st = self.store.lock().unwrap();
        let children: Vec<u64> = st.jobs.iter().filter(|j| j.parent == Some(id)).map(|j| j.id).collect();
        let j = st.get(id).ok_or("No such job")?;
        if action == "stop" {
            if let Some(flag) = flag.as_ref().filter(|_| j.live && j.state == State::Running && j.bytes > 0) {
                // Retain Running so the downloader can publish the recording when it returns.
                flag.store(true, Ordering::Relaxed);
                return Ok(());
            }
            return Err("There is no active live recording to save yet".into());
        }
        if j.kind == Kind::Playlist {
            // A playlist entry is a group: act on its items.
            if action == "remove" {
                st.jobs.retain(|x| x.id != id);
            }
            drop(st);
            for c in children {
                let _ = self.control(c, action);
            }
            self.save();
            return Ok(());
        }
        let mut wipe = false;
        match action {
            "pause" if matches!(j.state, State::Queued | State::Running) => j.state = State::Paused,
            "resume" | "retry" if matches!(j.state, State::Paused | State::Failed | State::Canceled) => {
                j.state = State::Queued;
                j.error = None;
                j.attempts = 0;
            }
            "cancel" if !matches!(j.state, State::Done) => {
                j.state = State::Canceled;
                wipe = !running;
            }
            "remove" if !running => {
                st.jobs.retain(|x| x.id != id);
                wipe = true;
            }
            "remove" => return Err("Pause or cancel the download before removing it".into()),
            _ => return Err(format!("Cannot {action} a job that is {:?}", j.state).to_lowercase()),
        }
        drop(st);
        if let Some(f) = flag && matches!(action, "pause" | "cancel") {
            f.store(true, Ordering::Relaxed);
        }
        if wipe {
            let _ = std::fs::remove_dir_all(self.work_dir(id));
        }
        self.save();
        Ok(())
    }

    /// Stop everything, for a desktop interrupt: live recordings end and keep what they recorded
    /// (and are finalised as usual), other running downloads stop and resume on the next start, and no
    /// queued job starts.
    pub fn stop_all(&self) {
        self.draining.store(true, Ordering::Relaxed);
        self.cancels.lock().unwrap().values().for_each(|f| f.store(true, Ordering::Relaxed));
    }

    /// Progress is kept in memory for `jobs()`; the file only needs it for a resume after a crash.
    fn save_progress(&self) {
        if self.saved.lock().unwrap().elapsed() >= PROGRESS_SAVE {
            self.save();
        }
    }

    /// Run the oldest queued job to completion (or pause/failure). Returns its ID, or `None`
    /// when nothing is queued. Blocking; call from a worker thread. Several threads may call it
    /// at once: each claims a different job.
    pub fn run_next(&self) -> Option<u64> {
        if self.draining.load(Ordering::Relaxed) {
            return None;
        }
        let (id, url, options) = {
            let mut st = self.store.lock().unwrap();
            let j = st.jobs.iter_mut().find(|j| j.state == State::Queued && j.kind != Kind::Import)?;
            j.state = State::Running;
            j.error = None;
            j.missing_subtitles.clear();
            j.updated = now();
            (j.id, j.url.clone(), j.options.clone())
        };
        self.save();
        let flag = Arc::new(AtomicBool::new(false));
        self.cancels.lock().unwrap().insert(id, flag.clone());
        let res = self.process(id, &url, &options, &flag);
        self.cancels.lock().unwrap().remove(&id);
        match res {
            Ok(()) => {}
            Err(DlError::Canceled) => {
                // State was set by control(); clean up a cancelled job's files. A job interrupted by
                // `stop_all` is still Running: queue it again so the next start resumes it.
                let state = self.update(id, |j| {
                    if j.state == State::Running {
                        j.state = State::Queued;
                    }
                    j.state
                });
                if state == Some(State::Canceled) {
                    let _ = std::fs::remove_dir_all(self.work_dir(id));
                }
            }
            Err(error) => {
                let (e, permanent) = match error {
                    DlError::Failed(e) => {
                        let permanent = !transient(&e);
                        (e, permanent)
                    }
                    DlError::Expired(code) => (format!("HTTP {code}: the stream link expired again"), true),
                    DlError::Canceled => unreachable!(),
                };
                // Count failures, not starts: a restart after process death must not use up retries.
                let (retry, attempts) = self
                    .update(id, |j| {
                        j.attempts += 1;
                        let retry = !permanent && j.attempts < MAX_ATTEMPTS;
                        if j.state == State::Running {
                            j.state = if retry { State::Queued } else { State::Failed };
                        }
                        j.error = Some(e);
                        (retry, j.attempts)
                    })
                    .unwrap_or((false, 0));
                if retry {
                    std::thread::sleep(Duration::from_secs(2u64.pow(attempts)));
                }
            }
        }
        Some(id)
    }

    /// Run queued jobs on `workers` threads until none is left (playlist items included, as
    /// expanding a playlist queues them). `after(id)` runs on the worker thread after each job.
    pub fn run_all(&self, workers: usize, after: impl Fn(u64) + Sync) {
        std::thread::scope(|s| {
            for _ in 0..workers.max(1) {
                // An idle worker waits while others run: a running playlist job may still queue items.
                s.spawn(|| loop {
                    match self.run_next() {
                        Some(id) => after(id),
                        None if self.has_work() && !self.draining.load(Ordering::Relaxed) => std::thread::sleep(Duration::from_millis(100)),
                        None => break,
                    }
                });
            }
        });
    }

    fn process(&self, id: u64, url: &str, options: &Options, cancel: &AtomicBool) -> Result<(), DlError> {
        match self.process_with_http(id, url, options, cancel, &self.http) {
            Err(DlError::Expired(_)) if cancel.load(Ordering::Relaxed) => Err(DlError::Canceled),
            Err(DlError::Expired(_)) => {
                // A fresh client bypasses cached pages and redirects carrying stale URLs.
                self.process_with_http(id, url, options, cancel, &Http::new())
            }
            result => result,
        }
    }

    fn process_with_http(&self, id: u64, url: &str, options: &Options, cancel: &AtomicBool, http: &Http) -> Result<(), DlError> {
        let extracted = extract::extract(http, url, options)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(DlError::Canceled);
        }
        let media = match extracted {
            Extracted::Playlist(p) => {
                let folder = sanitize(&p.title);
                {
                    let mut st = self.store.lock().unwrap();
                    let parent_folder = st.get(id).and_then(|j| j.folder.clone());
                    for (i, e) in p.entries.iter().enumerate() {
                        let o = Options { playlist: Some(false), ..options.clone() };
                        let c = st.add(Kind::Download, e.url.clone(), o);
                        c.parent = Some(id);
                        c.index = Some(i as u32 + 1);
                        c.title = e.title.clone();
                        c.site = Some(p.extractor.clone());
                        c.folder = Some(parent_folder.clone().map(|f| format!("{f}/{folder}")).unwrap_or_else(|| folder.clone()));
                    }
                    let j = st.get(id).unwrap();
                    j.kind = Kind::Playlist;
                    j.title = Some(format!("{} ({} items)", p.title, p.entries.len()));
                    j.site = Some(p.extractor.clone());
                    j.state = State::Done;
                    j.progress = Some(1.0);
                }
                self.save();
                return Ok(());
            }
            Extracted::Media(m) => m,
        };
        let plan = select::choose(&media, options, &self.caps)?;
        let live = extract::is_live(&media);
        let ids: Vec<String> = [&plan.single, &plan.video, &plan.audio].into_iter().flatten().map(|f| {
            // Keep partial ICY streams created before the extractor identified them explicitly.
            if media.extractor == extract::generic::NAME && live { "direct".into() } else { f.id.clone() }
        }).collect();
        let work = self.work_dir(id);
        let (index, folder, stale, listed) = self
            .update(id, |j| {
                // A direct file listed in a feed or playlist keeps the entry's title (its file name is often "default.mp3").
                let listed = j.parent.and(media.filename.as_ref()).and(j.title.clone());
                j.title = Some(listed.clone().unwrap_or_else(|| media.title.clone()));
                j.site = Some(media.extractor.clone());
                j.live = live;
                let stale = j.formats != ids;
                j.formats = ids.clone();
                (j.index, j.folder.clone(), stale, listed)
            })
            .unwrap();
        if stale {
            let _ = std::fs::remove_dir_all(&work);
        }
        std::fs::create_dir_all(&work)?;

        let total: Option<u64> = [&plan.single, &plan.video, &plan.audio]
            .iter()
            .filter_map(|f| f.as_ref())
            .map(|f| f.filesize)
            .sum::<Option<u64>>();
        // An unknown size proceeds; a resume only needs the bytes still missing.
        storage::preflight(&self.dir, space_needed(total, &plan, crate::storage::dir_size(&work), self.caps.media_muxer)).map_err(DlError::Failed)?;
        let mut parts: Vec<Part> = Vec::new();
        // Subtitle renditions found in HLS masters, used when the extractor listed none.
        let mut hls_subs: Vec<crate::model::Subtitle> = Vec::new();
        let mut base = 0u64;
        let mut last = Instant::now();
        let extract_audio = plan.video.is_none() && plan.audio.is_some();
        // A separate audio stream downloads alongside the video: HTTPS with HTTPS (its bytes count in
        // progress) and DASH with DASH (progress follows the video's segments).
        let dash = crate::model::Protocol::Dash;
        let side_audio = match (&plan.video, &plan.audio) {
            (Some(v), Some(a)) if !download::is_segmented(v) && !download::is_segmented(a) => Some(a),
            (Some(v), Some(a)) if v.protocol == dash && a.protocol == dash => Some(a),
            _ => None,
        };
        let audio_done = std::sync::atomic::AtomicU64::new(0);
        let audio_dest = side_audio.map(|a| work.join(format!("audio.{}", a.ext)));
        let side = side_audio.zip(audio_dest.clone()).map(|(a, dest)| {
            let audio_done = &audio_done;
            move |stop: &AtomicBool| match a.protocol {
                crate::model::Protocol::Dash => download::hls(http, a, None, &dest, stop, &mut |_, _| {}).map(|_| 0),
                _ => download::http(http, a, &dest, stop, &mut |done, _| audio_done.store(done, Ordering::Relaxed)),
            }
        });
        let streams: Vec<(Role, &crate::model::Format)> = [(Role::Media, &plan.single), (Role::Video, &plan.video), (Role::Audio, &plan.audio)]
            .into_iter()
            .filter_map(|(r, f)| f.as_ref().map(|f| (r, f)))
            .filter(|(r, _)| !(side_audio.is_some() && *r == Role::Audio))
            .collect();
        let (_, side_bytes) = download::alongside(cancel, side, |cancel| -> Result<(), DlError> {
        for (role, f) in streams {
            let name = match role {
                Role::Video => "video",
                Role::Audio if !extract_audio => "audio",
                _ => "media",
            };
            let dest = work.join(format!("{name}.{}", f.ext));
            let mut progress = |done: u64, t: Option<u64>| {
                if last.elapsed() < Duration::from_millis(500) {
                    return;
                }
                last = Instant::now();
                let mut st = self.store.lock().unwrap();
                if let Some(j) = st.get(id) {
                    if download::is_segmented(f) {
                        j.progress = t.map(|t| done as f32 / t.max(1) as f32);
                        if t.is_none() {
                            // A playlist with no total is a live edge, even if the extractor did not say so.
                            j.live = true;
                            j.bytes = done; // a live recording counts bytes
                        }
                    } else {
                        let all = base + done + audio_done.load(Ordering::Relaxed);
                        j.bytes = all;
                        j.progress = total.map(|t| all as f32 / t.max(1) as f32);
                    }
                }
                drop(st);
                self.save_progress();
            };
            if download::is_segmented(f) {
                let out = download::hls(http, f, options.max_height, &dest, cancel, &mut progress)?;
                // A paused live recording stays where it is, so that resuming appends to it.
                if cancel.load(Ordering::Relaxed) && self.update(id, |j| j.state) == Some(State::Paused) {
                    return Err(DlError::Canceled);
                }
                let ext = out.ext.clone();
                if options.subtitles && options.mode == crate::model::Mode::Video && plan.subtitles.is_empty() {
                    for s in out.subtitles {
                        if !hls_subs.iter().any(|h| h.lang == s.lang) {
                            hls_subs.push(s); // one file per language: files are named by it
                        }
                    }
                }
                if let Some(aext) = out.audio {
                    let apath = work.join(format!("audio.{aext}"));
                    std::fs::rename(dest.with_extension("audio"), &apath)?;
                    parts.push(Part { role: Role::Audio, path: apath.to_string_lossy().into(), ext: aext, lang: None });
                }
                let fixed = work.join(format!("{name}.{ext}"));
                if fixed != dest {
                    std::fs::rename(&dest, &fixed)?;
                }
                if extract_audio && parts.iter().any(|p| p.role == Role::Audio) {
                    continue; // The HLS variant supplied a separate audio rendition.
                }
                let role = if parts.iter().any(|p| p.role == Role::Audio) { Role::Video } else { role };
                parts.push(Part { role, path: fixed.to_string_lossy().into(), ext, lang: None });
            } else {
                base += download::http(http, f, &dest, cancel, &mut progress)?;
                parts.push(Part { role, path: dest.to_string_lossy().into(), ext: f.ext.clone(), lang: None });
            }
        }
        Ok(())
        })?;
        if let (Some(_), Some(a), Some(dest)) = (side_bytes, side_audio, audio_dest) {
            parts.push(Part { role: Role::Audio, path: dest.to_string_lossy().into(), ext: a.ext.clone(), lang: None });
        }
        let mut missing_subtitles = Vec::new();
        for s in plan.subtitles.iter().chain(&hls_subs) {
            let dest = work.join(format!("sub.{}.{}", sanitize(&s.lang), s.ext));
            if dest.exists() || download::small(http, &s.url, &dest, cancel).is_ok() {
                parts.push(Part { role: Role::Subtitle, path: dest.to_string_lossy().into(), ext: s.ext.clone(), lang: Some(s.lang.clone()) });
            } else {
                missing_subtitles.push(sanitize(&s.lang));
            }
        }
        let title_stem = match (&media.filename, index) {
            (Some(n), Some(i)) if listed.is_some() => {
                // File-host lists title entries with the file name; don't repeat its extension.
                let t = listed.unwrap_or_default();
                let ext = n.rsplit_once('.').map(|(_, e)| format!(".{e}"));
                format!("{i:02} - {}", ext.and_then(|e| t.strip_suffix(e.as_str()).map(str::to_string)).unwrap_or(t))
            }
            (Some(n), _) => n.rsplit_once('.').map(|(a, _)| a.to_string()).unwrap_or_else(|| n.clone()),
            (None, Some(i)) => format!("{i:02} - {}", media.title),
            (None, None) => format!("{} [{}]", media.title, media.id),
        };
        let ext = plan.ext.clone();
        // shortcut: only the Android finaliser converts (select::choose gates "gif" on media_muxer); desktop keeps the MP4.
        let convert = (ext == "gif").then(|| ext.clone());
        let video = options.mode == Mode::Video && (plan.video.is_some() || plan.single.as_ref().is_some_and(|f| f.has_video()));
        let audio = plan.audio.is_some() || plan.single.as_ref().is_some_and(|f| f.has_audio()) || parts.iter().any(|p| p.role == Role::Audio);
        let expected_media = (video || audio).then_some(ExpectedMedia { video, audio, duration_seconds: media.duration.filter(|&d| d > 0) });
        self.update(id, |j| {
            j.output = Some(Output { stem: sanitize(&title_stem), ext, folder, parts, expected_media, convert });
            j.missing_subtitles = missing_subtitles;
            j.state = if j.state == State::Running { State::Downloaded } else { j.state };
            j.progress = Some(1.0);
        });
        Ok(())
    }

    /// Jobs whose streams are ready for the platform finaliser.
    pub fn ready(&self) -> Vec<Job> {
        self.store.lock().unwrap().jobs.iter().filter(|j| j.state == State::Downloaded).cloned().collect()
    }

    /// Record the result of finalising a job; on success the work folder is removed.
    pub fn finalized(&self, id: u64, results: Vec<String>, error: Option<String>) {
        let ok = error.is_none();
        self.update(id, |j| {
            j.results = results;
            j.state = if ok { State::Done } else { State::Failed };
            j.error = error;
        });
        if ok {
            let _ = std::fs::remove_dir_all(self.work_dir(id));
        }
    }

    /// Record a shared file that the platform copied to the output folder.
    pub fn record_import(&self, title: &str, results: Vec<String>, error: Option<String>) -> Job {
        let j = {
            let mut st = self.store.lock().unwrap();
            let j = st.add(Kind::Import, String::new(), Options::default());
            j.title = Some(title.to_string());
            j.state = if error.is_none() { State::Done } else { State::Failed };
            j.error = error;
            j.results = results;
            j.progress = Some(1.0);
            j.clone()
        };
        self.save();
        j
    }

    /// Drop finished, failed and cancelled entries from the history list.
    pub fn clear_finished(&self) {
        let mut st = self.store.lock().unwrap();
        st.jobs.retain(|j| !matches!(j.state, State::Done | State::Canceled | State::Failed));
        drop(st);
        self.save();
    }

    /// Desktop finaliser: merge/remux with ffmpeg when available and move results into `out_dir`.
    pub fn finalize_local(&self, id: u64, out_dir: &Path, ffmpeg: Option<&Path>) -> Result<crate::finalize::LocalResult, String> {
        let job = self.jobs().into_iter().find(|j| j.id == id).ok_or("No such job")?;
        let out = job.output.ok_or("Job has no downloaded output")?;
        let res = crate::finalize::local(&out, out_dir, ffmpeg);
        match &res {
            Ok(r) => self.finalized(id, r.files.clone(), None),
            Err(e) => self.finalized(id, vec![], Some(e.clone())),
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Format, Protocol};
    use crate::select::Plan;

    fn fmt(ext: &str, size: Option<u64>) -> Format {
        Format { id: ext.into(), url: String::new(), protocol: Protocol::Https, ext: ext.into(), vcodec: None, acodec: None, height: None, fps: None, bitrate: None, filesize: size, language: None, preferred: true, animated_gif: false, headers: vec![] }
    }

    #[test]
    fn space_needed_counts_second_copy_and_resume() {
        let plan = |single, video, audio, ext: &str| Plan { single, video, audio, subtitles: vec![], ext: ext.into() };
        let same = plan(Some(fmt("mp4", Some(100))), None, None, "mp4");
        assert_eq!(super::space_needed(Some(100), &same, 0, false), 100);
        assert_eq!(super::space_needed(Some(100), &same, 40, false), 60, "a resume needs only the missing bytes");
        assert_eq!(super::space_needed(Some(100), &same, 500, false), 0);
        let remux = plan(Some(fmt("ts", Some(100))), None, None, "mp4");
        assert_eq!(super::space_needed(Some(100), &remux, 0, false), 200);
        let mux = plan(None, Some(fmt("mp4", Some(70))), Some(fmt("m4a", Some(30))), "mp4");
        assert_eq!(super::space_needed(Some(100), &mux, 0, false), 200);
        assert_eq!(super::space_needed(Some(100), &mux, 0, true), 300, "Android: parts + merged file + copy in the output folder");
        assert_eq!(super::space_needed(Some(100), &same, 0, true), 200);
        assert_eq!(super::space_needed(None, &mux, 0, false), 0, "unknown size proceeds");
    }

    #[test]
    fn open_sweeps_orphaned_work_folders_only() {
        let dir = std::env::temp_dir().join(format!("dl-sweep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let work = dir.join("work");
        let keep = |id: u64| {
            std::fs::create_dir_all(work.join(id.to_string())).unwrap();
            std::fs::write(work.join(id.to_string()).join("video.mp4"), b"x").unwrap();
        };
        {
            let e = super::Engine::open(&dir, Default::default()).unwrap();
            e.submit("https://example.com/a", &Default::default()).unwrap(); // job 1, queued
            e.submit("https://example.com/b", &Default::default()).unwrap(); // job 2
            e.control(2, "cancel").unwrap();
        }
        (1..=3).for_each(keep); // 1: live job, 2: cancelled, 3: no such job
        std::fs::write(work.join("notes.txt"), b"user").unwrap();
        std::fs::write(dir.join("jobs.json.tmp"), b"{").unwrap();
        super::Engine::open(&dir, Default::default()).unwrap();
        assert!(work.join("1/video.mp4").exists(), "queued job keeps its partial files");
        assert!(!work.join("2").exists() && !work.join("3").exists());
        assert!(work.join("notes.txt").exists() && !dir.join("jobs.json.tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_transient_failures_retry() {
        for e in ["request to vocaroo.com failed: timed out", "download from cdn failed: io", "HTTP 503 from api.x", "HTTP 429 for HLS segment",
                  "connection error: reset", "download stalled: server sent no data", "Vocaroo answered HTTP 502 for this recording"] {
            assert!(super::transient(e), "{e}");
        }
        for e in ["This Vocaroo recording was not found or has expired", "This Substack post is for paid subscribers only", "HTTP 404 from api.x",
                  "HTTP 403 while downloading", "HTTP 410 while downloading", "HTTP 403: the stream link expired again",
                  "This HLS stream uses SAMPLE-AES or DRM encryption, which is not supported", "Unsupported link", "ARTE: Cette vidéo n'est plus disponible.", "HTTP 5"] {
            assert!(!super::transient(e), "{e}");
        }
    }

    #[test]
    fn stop_saves_only_an_active_live_recording() {
        use super::{Engine, Options, State};
        use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

        let dir = std::env::temp_dir().join(format!("dl-stop-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let engine = Engine::open(&dir, Default::default()).unwrap();
        let jobs = engine.submit("https://example.com/radio https://example.com/file", &Options::default()).unwrap();
        let live = jobs[0].id;
        let file = jobs[1].id;
        let live_flag = Arc::new(AtomicBool::new(false));
        let file_flag = Arc::new(AtomicBool::new(false));
        engine.cancels.lock().unwrap().extend([(live, live_flag.clone()), (file, file_flag.clone())]);
        engine.update(live, |j| { j.state = State::Running; j.live = true; });
        engine.update(file, |j| { j.state = State::Running; j.bytes = 1234; });
        assert!(engine.control(file, "stop").is_err());
        assert!(engine.control(live, "stop").is_err(), "a recording needs some bytes to save");
        assert!(!file_flag.load(Ordering::Relaxed) && !live_flag.load(Ordering::Relaxed));
        engine.update(live, |j| j.bytes = 1234);
        engine.control(live, "stop").unwrap();
        assert!(live_flag.load(Ordering::Relaxed));
        assert!(!file_flag.load(Ordering::Relaxed));
        assert_eq!(engine.jobs()[0].state, State::Running, "the downloader may still publish its result");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn live_flag_keeps_the_key_saved_jobs_use() {
        use super::{Engine, Options};
        let dir = std::env::temp_dir().join(format!("dl-live-key-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let engine = Engine::open(&dir, Default::default()).unwrap();
        let job = engine.submit("https://example.com/live", &Options::default()).unwrap().remove(0);
        let mut saved = serde_json::to_value(&job).unwrap();
        assert!(saved.get("live_radio").is_none(), "a job that is not live saves no flag");
        saved["live_radio"] = true.into();
        let loaded: crate::jobs::Job = serde_json::from_value(saved).unwrap();
        assert!(loaded.live);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
