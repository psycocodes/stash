//! The queue runner shared by every platform.

use crate::command::{self, Command};
use crate::download::{self, Error as DlError};
use crate::extract::{self, youtube};
use crate::http::Http;
use crate::errors::{EMPTY, ErrorCode};
use crate::jobs::{Cut, ExpectedMedia, Job, Kind, Output, Part, Role, Stage, State, Store, now, part_stem, sanitize};
use crate::model::{Extracted, Mode, Options};
use crate::select::{self, Caps, Plan};
use crate::storage;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Tries before a job is left failed; a retry by hand starts another round.
const MAX_ATTEMPTS: u32 = 3;

/// The job `run_next` starts: the oldest "Do it now" job that waits, else the oldest waiting one.
/// `held` names jobs that are not to start yet. A playlist's own row never runs: its items do.
fn next_queued(jobs: &[Job], held: impl Fn(&Job) -> bool) -> Option<usize> {
    let ready = |j: &Job| j.state == State::Queued && j.kind == Kind::Download && !held(j);
    jobs.iter()
        .position(|j| j.priority && ready(j))
        .or_else(|| jobs.iter().position(ready))
}

/// See [`Engine::links`].
#[derive(serde::Serialize)]
pub struct Links {
    pub links: Vec<Link>,
    pub options: Options,
}

#[derive(serde::Serialize)]
pub struct Link {
    pub url: String,
    pub site: Option<&'static str>,
}

/// What [`Engine::stash`] did with a text.
#[derive(serde::Serialize)]
pub struct Submitted {
    pub jobs: Vec<Job>,
    pub skipped: Vec<Skipped>,
}

/// What a link leads to, for the preview before stashing; see [`Engine::probe`].
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Probe {
    pub title: String,
    pub site: String,
    /// Picture address from the site. A page cannot always show it: hosts pass on a cached copy.
    pub thumbnail: Option<String>,
    /// Seconds.
    pub duration: Option<u64>,
    /// `video`, `audio`, `photo`, `gif`, `file`, `live` or `playlist`.
    pub kind: &'static str,
    /// A playlist's length.
    pub count: Option<usize>,
    /// Bytes of the whole thing with the saved options, when the site gives its sizes. A part of it weighs
    /// about its share of `duration`.
    pub size: Option<u64>,
}

impl From<Extracted> for Probe {
    fn from(e: Extracted) -> Probe {
        match e {
            Extracted::Playlist(p) => Probe {
                thumbnail: p.thumbnail.clone().or_else(|| crate::model::first_thumbnail(&p.entries)),
                title: p.title,
                site: p.extractor,
                duration: None,
                kind: "playlist",
                count: Some(p.entries.len()),
                size: None,
            },
            Extracted::Media(m) => {
                let any = |f: fn(&crate::model::Format) -> bool| m.formats.iter().any(f);
                let kind = if crate::extract::is_live(&m) {
                    "live"
                } else if any(|f| f.animated_gif || f.ext == "gif") {
                    "gif"
                } else if any(|f| f.has_video()) {
                    "video"
                } else if any(|f| f.has_audio()) {
                    "audio"
                } else if any(|f| matches!(f.ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "avif" | "heic" | "bmp")) {
                    "photo"
                } else {
                    "file"
                };
                Probe { title: m.title, site: m.extractor, thumbnail: m.thumbnail, duration: m.duration, kind, count: None, size: None }
            }
        }
    }
}

/// A link that was not queued, and why.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Skipped {
    pub url: String,
    pub reason: ErrorCode,
}

pub struct Engine {
    dir: PathBuf,
    http: Http,
    caps: Caps,
    store: Mutex<Store>,
    cancels: Mutex<HashMap<u64, Arc<AtomicBool>>>,
    /// Set by `stop_all`: no queued job starts any more.
    draining: AtomicBool,
    /// How many downloads run at once, for "Do it now"; see [`Engine::set_slots`].
    slots: AtomicUsize,
    /// Failed jobs that try again on their own, and when.
    held: Mutex<HashMap<u64, Instant>>,
    youtube: Mutex<YoutubePace>,
    /// When progress was last written to disk; progress ticks save at most every `PROGRESS_SAVE`.
    saved: Mutex<Instant>,
    /// Vault folders and their routing rules (`vault.json`).
    vault: Mutex<crate::rules::Tree>,
    thumbs: crate::thumbs::Thumbs,
    /// Bumped on every save, so [`Engine::wait_changes`] can sleep until something changes.
    generation: Mutex<u64>,
    changed: Condvar,
}

/// The type a download is routed by before its media is known.
fn routing_type(o: &Options) -> crate::rules::MediaType {
    match o.mode {
        Mode::Audio => crate::rules::MediaType::Audio,
        Mode::Video => crate::rules::MediaType::Video,
    }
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

/// Seconds before a refused download is tried again; doubled for the last try.
const REFUSED_WAIT: u64 = 5;

/// The same after a YouTube bot check, which takes minutes to pass. Every YouTube job waits it out.
const BOT_CHECK_WAIT: u64 = 180;

/// YouTube doubts a guest who asks for video after video, so a long list starts one every `YOUTUBE_GAP`
/// after the first `YOUTUBE_BURST`. About 300 an hour is the known limit for a guest.
const YOUTUBE_GAP: Duration = Duration::from_secs(10);
const YOUTUBE_BURST: u32 = 5;

/// When YouTube jobs may start. "Do it now" does not wait for it.
#[derive(Default)]
struct YoutubePace {
    /// When every start so far would have happened, had they all been `YOUTUBE_GAP` apart.
    paid_until: Option<Instant>,
    /// Set by a bot check.
    blocked_until: Option<Instant>,
}

impl YoutubePace {
    fn must_wait(&self, now: Instant) -> bool {
        self.blocked_until.is_some_and(|t| t > now)
            || self.paid_until.is_some_and(|t| t.saturating_duration_since(now) > YOUTUBE_GAP * (YOUTUBE_BURST - 1))
    }

    fn started(&mut self, now: Instant) {
        self.paid_until = Some(self.paid_until.map_or(now, |t| t.max(now)) + YOUTUBE_GAP);
    }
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
        let vault = crate::rules::Tree::load(dir)?;
        let e = Engine {
            dir: dir.to_path_buf(),
            http: Http::new(),
            caps,
            store: Mutex::new(store),
            cancels: Mutex::default(),
            draining: AtomicBool::new(false),
            slots: AtomicUsize::new(1),
            held: Mutex::default(),
            youtube: Mutex::default(),
            saved: Mutex::new(Instant::now()),
            vault: Mutex::new(vault),
            thumbs: crate::thumbs::Thumbs::new(dir),
            generation: Mutex::new(0),
            changed: Condvar::new(),
        };
        e.save();
        Ok(e)
    }

    fn save(&self) {
        *self.saved.lock().unwrap() = Instant::now();
        {
            let mut st = self.store.lock().unwrap();
            if let Err(e) = st.save(&self.dir) {
                eprintln!("stash-engine: {e}");
            }
        }
        *self.generation.lock().unwrap() += 1;
        self.changed.notify_all();
    }

    /// Like [`Engine::changes_since`], but waits up to `timeout` for a change when there is none yet.
    /// Progress counts as a change: it wakes this every two seconds (`PROGRESS_SAVE`), and a call that
    /// returns for any reason carries what is in memory.
    pub fn wait_changes(&self, since: u64, timeout: Duration) -> crate::jobs::Changes {
        let deadline = Instant::now() + timeout;
        loop {
            let seen = *self.generation.lock().unwrap();
            let c = self.changes_since(since);
            if c.full || c.rev > since || !c.jobs.is_empty() || !c.removed.is_empty() {
                return c;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return c;
            }
            let g = self.generation.lock().unwrap();
            let _ = self.changed.wait_timeout_while(g, left, |g| *g == seen).unwrap();
        }
    }

    /// The Vault folder tree and its rules.
    pub fn folders(&self) -> crate::rules::Tree {
        self.vault.lock().unwrap().clone()
    }

    /// Change the folder tree; the change is saved only when `f` succeeds.
    pub fn edit_folders<R>(&self, f: impl FnOnce(&mut crate::rules::Tree) -> Result<R, String>) -> Result<R, String> {
        let mut v = self.vault.lock().unwrap();
        let mut next = v.clone();
        let r = f(&mut next)?;
        next.save(&self.dir)?;
        *v = next;
        drop(v);
        *self.generation.lock().unwrap() += 1;
        self.changed.notify_all();
        Ok(r)
    }

    /// Where a download from `url` of type `media` is saved, below the base folder (`None`: the base folder).
    pub fn route(&self, url: &str, media: crate::rules::MediaType) -> Option<String> {
        self.vault.lock().unwrap().place(url, Some(media)).folder
    }

    /// Every Vault rule, in the order they win.
    pub fn rules(&self) -> Vec<crate::rules::RuleRow> {
        self.vault.lock().unwrap().rules()
    }

    /// "Where would this go?": the folder and the rule that sends it there. Rules only decide for new
    /// downloads; saved files stay where they are.
    pub fn place(&self, url: &str, media: Option<crate::rules::MediaType>) -> crate::rules::Place {
        self.vault.lock().unwrap().place(url, media.or(Some(routing_type(&self.prefs()))))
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
        self.store.lock().unwrap().prefs = o.lasting(); // a part or a stop time is for one download
        self.save();
        Ok(())
    }

    /// Parse without touching the network, for the confirmation UI.
    pub fn preview(&self, text: &str, base: &Options) -> Result<Command, String> {
        command::parse(text, base)
    }

    /// The links a paste of `text` would stash, with their sites, and the options its words ask for on
    /// top of the saved ones. Nothing is fetched.
    pub fn links(&self, text: &str) -> Result<Links, String> {
        let c = command::parse(text, &self.prefs())?;
        let links = c.urls.into_iter().filter(|u| !extract::unsupported(u, &c.options)).map(|url| Link { site: extract::site_for(&url), url }).collect();
        Ok(Links { links, options: c.options })
    }

    /// Read what `url` leads to from its site, without queueing it.
    pub fn probe(&self, url: &str) -> Result<Probe, String> {
        let options = Options { playlist: None, ..self.prefs() };
        let found = extract::extract(&self.http, url, &options)?;
        let (mut size, mut length) = (None, None);
        if let Extracted::Media(m) = &found
            && !extract::is_live(m)
            && let Ok(plan) = select::choose(m, &options, &self.caps)
        {
            size = plan.size();
            // A stream's playlist knows its length when the site does not say.
            if let Some(f) = plan.video.or(plan.single).or(plan.audio).filter(|f| m.duration.is_none() && download::is_segmented(f)) {
                length = download::stream_length(&self.http, &f, options.max_height).map(|s| s.round() as u64);
            }
        }
        let mut probe = Probe::from(found);
        (probe.size, probe.duration) = (size, probe.duration.or(length));
        if probe.count == Some(0) { Err(EMPTY.into()) } else { Ok(probe) }
    }

    /// A small cached picture for job `id`: the one its site gave, else one of its saved file.
    pub fn thumb_job(&self, id: u64, ffmpeg: Option<&Path>) -> Option<Vec<u8>> {
        let (url, file) = {
            let mut st = self.store.lock().unwrap();
            let j = st.get(id)?;
            (j.thumbnail.clone(), j.results.first().map(PathBuf::from))
        };
        url.and_then(|u| self.thumb_url(&u, ffmpeg)).or_else(|| self.thumb_file(&file?, ffmpeg))
    }

    /// A small cached picture of a saved file. The caller has checked that the path may be read.
    pub fn thumb_file(&self, path: &Path, ffmpeg: Option<&Path>) -> Option<Vec<u8>> {
        self.thumbs.file(path, ffmpeg)
    }

    /// A small cached copy of a picture on the web.
    pub fn thumb_url(&self, url: &str, ffmpeg: Option<&Path>) -> Option<Vec<u8>> {
        self.thumbs.remote(&self.http, url, ffmpeg)
    }

    /// Queue every link in `text`. Options come from `base` plus any words in the text.
    pub fn submit(&self, text: &str, base: &Options) -> Result<Vec<Job>, String> {
        self.submit_to(text, base, None)
    }

    /// Like [`Engine::submit`], into `folder`; see [`Engine::stash`].
    pub fn submit_to(&self, text: &str, base: &Options, folder: Option<&str>) -> Result<Vec<Job>, String> {
        let done = self.stash(text, &command::parse(text, base)?.options, folder)?;
        if done.jobs.is_empty() {
            return Err("Unsupported link: stash cannot save from there".into());
        }
        Ok(done.jobs)
    }

    /// Queue every link in `text`, each once, into `folder` (below the base folder), or into the folder
    /// its Vault rules choose when `folder` is `None`. An explicit folder overrides routing. Links stash
    /// cannot use are named in `skipped` and do not stop the rest. `options` are used as they are: words
    /// in the text change nothing here.
    pub fn stash(&self, text: &str, options: &Options, folder: Option<&str>) -> Result<Submitted, String> {
        options.validate()?;
        let folder = match folder.map(str::trim).filter(|f| !f.is_empty()) {
            Some(f) => Some(
                crate::vault::clean_rel(f)
                    .ok_or_else(|| format!("“{f}” is not a folder inside the base folder"))?,
            ),
            None => None,
        };
        let (urls, mut bad): (Vec<String>, Vec<String>) = crate::links::extract_links(text).into_iter().partition(|u| !extract::unsupported(u, options));
        bad.extend(crate::links::other_links(text));
        if urls.is_empty() && bad.is_empty() {
            return Err("No link found in the text".into());
        }
        let mut jobs = Vec::new();
        {
            let mut st = self.store.lock().unwrap();
            for u in urls {
                let routed = folder
                    .clone()
                    .or_else(|| self.route(&u, routing_type(options)));
                let j = st.add(Kind::Download, u.clone(), options.clone());
                j.site = extract::site_for(&u).map(str::to_string);
                j.folder = routed;
                jobs.push(j.clone());
            }
        }
        self.save();
        Ok(Submitted { jobs, skipped: bad.into_iter().map(|url| Skipped { url, reason: ErrorCode::Unsupported }).collect() })
    }

    /// Remember `dir` as where these jobs are saved; see [`Job::save_to`].
    pub fn save_to(&self, jobs: &[Job], dir: &Path) {
        {
            let mut st = self.store.lock().unwrap();
            for j in jobs {
                if let Some(j) = st.get(j.id) {
                    j.save_to = Some(dir.into());
                }
            }
        }
        self.save();
    }

    pub fn jobs(&self) -> Vec<Job> {
        let mut st = self.store.lock().unwrap();
        st.settle();
        st.jobs.clone()
    }

    /// Jobs changed and removed after store revision `since`; see [`crate::jobs::Changes`].
    pub fn changes_since(&self, since: u64) -> crate::jobs::Changes {
        self.store.lock().unwrap().changes_since(since)
    }

    pub fn has_work(&self) -> bool {
        self.store.lock().unwrap().jobs.iter().any(|j| j.kind == Kind::Download && matches!(j.state, State::Queued | State::Running))
    }

    /// How many downloads the platform runs at once. "Do it now" sends one back to waiting only when
    /// that many are running.
    pub fn set_slots(&self, n: usize) {
        self.slots.store(n.max(1), Ordering::Relaxed);
    }

    /// The step the platform finaliser is at. It only moves forward within an attempt.
    pub fn stage(&self, id: u64, stage: Stage) {
        let moved = {
            let mut st = self.store.lock().unwrap();
            st.get(id)
                .filter(|j| matches!(j.state, State::Running | State::Downloaded) && j.stage < Some(stage))
                .map(|j| j.stage = Some(stage))
                .is_some()
        };
        if moved {
            self.save();
        }
    }

    /// pause | resume | cancel | retry | remove | now | stop (save a live recording). On a playlist
    /// the action goes to the items it applies to.
    pub fn control(&self, id: u64, action: &str) -> Result<(), String> {
        let mut st = self.store.lock().unwrap();
        st.settle();
        // Read under the store's lock, so no worker can claim the job in between.
        let flag = self.cancels.lock().unwrap().get(&id).cloned();
        let running = flag.is_some();
        let j = st.get(id).ok_or("No such job")?;
        if j.kind == Kind::Playlist {
            drop(st);
            return self.control_playlist(id, action);
        }
        let mut wipe = false;
        match action {
            "stop" => {
                if let Some(flag) = flag.as_ref().filter(|_| j.live && j.state == State::Running && j.bytes > 0) {
                    // Retain Running so the downloader can publish the recording when it returns.
                    flag.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                return Err("There is no active live recording to save yet".into());
            }
            "now" if matches!(j.state, State::Done | State::Downloaded) => return Err("This download has already finished".into()),
            "now" => {
                drop(st);
                self.do_now(&[id]);
                return Ok(());
            }
            "pause" if matches!(j.state, State::Queued | State::Running) => j.state = State::Paused,
            "resume" | "retry" if matches!(j.state, State::Paused | State::Failed | State::Canceled) => {
                j.state = State::Queued;
                j.clear_error();
            }
            "cancel" if !matches!(j.state, State::Done) => {
                j.state = State::Canceled;
                wipe = !running;
            }
            "remove" => {
                st.jobs.retain(|x| x.id != id);
                wipe = !running; // otherwise `run_next` clears its work folder once it has stopped
            }
            _ => return Err(format!("Cannot {action} a job that is {:?}", j.state).to_lowercase()),
        }
        drop(st);
        self.held.lock().unwrap().remove(&id);
        if matches!(action, "resume" | "retry") {
            self.youtube.lock().unwrap().blocked_until = None; // asked for by hand: try at once
        }
        if let Some(f) = flag && matches!(action, "pause" | "cancel" | "remove") {
            f.store(true, Ordering::Relaxed);
        }
        if wipe {
            let _ = std::fs::remove_dir_all(self.work_dir(id));
        }
        self.save();
        Ok(())
    }

    /// Pause and cancel act on every unfinished item, resume on the paused ones and retry on the failed
    /// ones. Remove takes the row and all its items away, running ones too. Saved files are never touched.
    fn control_playlist(&self, id: u64, action: &str) -> Result<(), String> {
        use State::*;
        let mut st = self.store.lock().unwrap();
        let canceled = st.get(id).is_some_and(|j| j.state == Canceled);
        let mine = |j: &Job| j.parent == Some(id);
        let applies = |s: State| match action {
            "pause" => matches!(s, Queued | Running),
            "resume" => s == Paused || canceled,
            "retry" => s == Failed || canceled,
            "cancel" => matches!(s, Queued | Running | Paused | Downloaded),
            "now" => matches!(s, Queued | Running | Paused),
            _ => action == "remove",
        };
        let items: Vec<u64> = st.jobs.iter().filter(|j| mine(j) && applies(j.state)).map(|j| j.id).collect();
        if action == "remove" {
            st.jobs.retain(|j| j.id != id && !mine(j));
            drop(st);
            let cancels = self.cancels.lock().unwrap();
            for c in items {
                match cancels.get(&c) {
                    // `run_next` clears its work folder once it has stopped.
                    Some(f) => f.store(true, Ordering::Relaxed),
                    None => _ = std::fs::remove_dir_all(self.work_dir(c)),
                }
            }
            drop(cancels);
            self.save();
            return Ok(());
        }
        drop(st);
        if items.is_empty() {
            return Err(format!("Nothing in this playlist to {action}"));
        }
        if action == "now" {
            self.do_now(&items);
            return Ok(());
        }
        for c in items {
            let _ = self.control(c, action); // an item that finished meanwhile needs nothing
        }
        Ok(())
    }

    /// Put `ids` before every other waiting job. The others keep running; only when every slot is taken
    /// does the last running one go back to waiting, from where it stopped. Live recordings and other
    /// "Do it now" jobs are left alone.
    fn do_now(&self, ids: &[u64]) {
        let mut st = self.store.lock().unwrap();
        let mut waits = false;
        for &id in ids {
            let Some(j) = st.get(id) else { continue };
            if matches!(j.state, State::Paused | State::Failed | State::Canceled) {
                j.state = State::Queued;
                j.clear_error();
            }
            waits |= j.state == State::Queued && !j.priority;
            j.priority = true;
            j.updated = now();
        }
        let running: Vec<&Job> = st.jobs.iter().filter(|j| j.kind == Kind::Download && j.state == State::Running).collect();
        let full = running.len() >= self.slots.load(Ordering::Relaxed);
        let stoppable: Vec<u64> = running.iter().rev().filter(|j| !j.live && !j.priority).map(|j| j.id).collect();
        drop(st);
        self.held.lock().unwrap().retain(|id, _| !ids.contains(id));
        if waits && full {
            let cancels = self.cancels.lock().unwrap();
            // Its state stays Running, which `run_next` turns back into Queued.
            if let Some(f) = stoppable.iter().filter_map(|id| cancels.get(id)).find(|f| !f.load(Ordering::Relaxed)) {
                f.store(true, Ordering::Relaxed);
            }
        }
        self.save();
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
        let flag = Arc::new(AtomicBool::new(false));
        let (id, url, options) = loop {
            if self.draining.load(Ordering::Relaxed) {
                return None;
            }
            {
                let mut st = self.store.lock().unwrap();
                let mut held = self.held.lock().unwrap();
                held.retain(|_, until| *until > Instant::now());
                let mut cancels = self.cancels.lock().unwrap();
                let mut youtube = self.youtube.lock().unwrap();
                let pause = youtube.must_wait(Instant::now());
                // A job stopped and started again at once waits until its worker has let go of it.
                match next_queued(&st.jobs, |j| held.contains_key(&j.id) || cancels.contains_key(&j.id) || pause && !j.priority && youtube::is_link(&j.url)) {
                    Some(i) => {
                        let j = &mut st.jobs[i];
                        if youtube::is_link(&j.url) {
                            youtube.started(Instant::now());
                        }
                        j.state = State::Running;
                        j.clear_error();
                        j.stage = Some(Stage::Details);
                        j.missing_subtitles.clear();
                        j.updated = now();
                        cancels.insert(j.id, flag.clone());
                        break (j.id, j.url.clone(), j.options.clone());
                    }
                    // Nothing waits at all; otherwise a job is only held for a while.
                    None => _ = next_queued(&st.jobs, |_| false)?,
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        self.save();
        let res = self.process(id, &url, &options, &flag);
        self.cancels.lock().unwrap().remove(&id);
        if let Ok(()) = res {
            self.update(id, |j| j.priority = false);
        }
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
            Err(DlError::Expired(code)) => self.failed(id, format!("The site refused the download (HTTP {code})"), Some(REFUSED_WAIT)),
            Err(DlError::Failed(e)) => {
                let wait = if ErrorCode::of(&e) == ErrorCode::BotCheck { Some(BOT_CHECK_WAIT) } else { transient(&e).then_some(2) };
                self.failed(id, e, wait);
            }
        }
        if self.store.lock().unwrap().get(id).is_none() {
            let _ = std::fs::remove_dir_all(self.work_dir(id)); // removed while it ran
        }
        Some(id)
    }

    /// Record a failed try of `id`. With `wait` seconds it is worth another, until its tries are used up.
    fn failed(&self, id: u64, e: String, wait: Option<u64>) {
        let mut st = self.store.lock().unwrap();
        let mut gave_up = false;
        if let Some(j) = st.get(id) {
            // Count failures, not starts: a restart after process death must not use up retries.
            j.attempts += 1;
            let round = j.attempts % MAX_ATTEMPTS;
            let retry = wait.filter(|_| round > 0);
            if j.state == State::Running {
                j.state = if retry.is_some() { State::Queued } else { State::Failed };
            }
            j.fail(e.clone());
            j.updated = now();
            let bot_check = j.error_code == Some(ErrorCode::BotCheck);
            if let Some(wait) = retry {
                // Longer each time: asking again at once is what got it refused.
                let until = Instant::now() + Duration::from_secs(wait << (round - 1));
                self.held.lock().unwrap().insert(id, until);
                if bot_check {
                    self.youtube.lock().unwrap().blocked_until = Some(until);
                }
            }
            gave_up = bot_check && retry.is_none();
        }
        if gave_up {
            // The check is about this address, not this video: the rest of the list would only prolong it.
            for j in st.jobs.iter_mut().filter(|j| j.state == State::Queued && j.kind == Kind::Download && youtube::is_link(&j.url)) {
                j.state = State::Failed;
                j.fail(e.clone());
                j.updated = now();
            }
        }
        drop(st);
        self.save();
    }

    /// Run queued jobs on `workers` threads until none is left (playlist items included, as
    /// expanding a playlist queues them). `after(id)` runs on the worker thread after each job.
    pub fn run_all(&self, workers: usize, after: impl Fn(u64) + Sync) {
        self.set_slots(workers);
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

    /// `process_with_http`, stopped when `Options::stop_after` or `stop_at` says so.
    fn process(&self, id: u64, url: &str, options: &Options, cancel: &AtomicBool) -> Result<(), DlError> {
        if options.stop_after.is_none() && options.stop_at.is_none() {
            return self.process_untimed(id, url, options, cancel);
        }
        // Set when the download is over, a panic in it included: the scope waits for the timer.
        struct Over<'a>(&'a AtomicBool);
        impl Drop for Over<'_> {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Relaxed);
            }
        }
        let over = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    if self.recording_due(id, options) {
                        // As "stop" does: what was recorded is kept.
                        return cancel.store(true, Ordering::Relaxed);
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            });
            let _over = Over(&over);
            self.process_untimed(id, url, options, cancel)
        })
    }

    /// Whether a running recording has reached its stop time. Never before something is recorded, as an
    /// empty recording cannot be saved.
    fn recording_due(&self, id: u64, o: &Options) -> bool {
        self.store.lock().unwrap().get(id).is_some_and(|j| {
            let seconds = j.recorded.filter(|&s| j.live && j.state == State::Running && s > 0.0);
            seconds.is_some_and(|s| o.stop_after.is_some_and(|after| s >= after as f64) || o.stop_at.is_some_and(|at| now() >= at))
        })
    }

    fn process_untimed(&self, id: u64, url: &str, options: &Options, cancel: &AtomicBool) -> Result<(), DlError> {
        match self.process_with_http(id, url, options, cancel, &self.http) {
            Err(DlError::Expired(_)) if cancel.load(Ordering::Relaxed) => Err(DlError::Canceled),
            Err(DlError::Expired(_)) => {
                // A fresh client bypasses cached pages and redirects carrying stale URLs.
                extract::forget_session(url);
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
                if options.part().is_some() {
                    return Err(DlError::Failed(crate::model::PART_OF_PLAYLIST.into()));
                }
                if p.entries.is_empty() {
                    return Err(DlError::Failed(EMPTY.into()));
                }
                let folder = sanitize(&p.title);
                {
                    let mut st = self.store.lock().unwrap();
                    // Paused, cancelled or removed while its page was read: it queues nothing.
                    let Some(j) = st.get(id).filter(|j| j.state == State::Running) else { return Err(DlError::Canceled) };
                    let (mut parent_folder, urgent) = (j.folder.clone(), j.priority);
                    // A folder chosen by the rules for this link's mode is chosen again now that it is a playlist.
                    if parent_folder.is_some()
                        && parent_folder == self.route(url, routing_type(options))
                    {
                        parent_folder = self
                            .route(url, crate::rules::MediaType::Playlist)
                            .or(parent_folder);
                    }
                    for (i, e) in p.entries.iter().enumerate() {
                        let o = Options { playlist: Some(false), ..options.clone() };
                        let c = st.add(Kind::Download, e.url.clone(), o);
                        c.parent = Some(id);
                        c.index = Some(i as u32 + 1);
                        c.title = e.title.clone();
                        c.site = Some(p.extractor.clone());
                        c.thumbnail = e.thumbnail.clone();
                        c.folder = Some(parent_folder.clone().map(|f| format!("{f}/{folder}")).unwrap_or_else(|| folder.clone()));
                        c.priority = urgent;
                    }
                    let j = st.get(id).unwrap();
                    j.kind = Kind::Playlist;
                    j.title = Some(p.title.clone());
                    j.site = Some(p.extractor.clone());
                    j.thumbnail = p.thumbnail.clone().or_else(|| crate::model::first_thumbnail(&p.entries));
                }
                self.save();
                return Ok(());
            }
            Extracted::Media(m) => m,
        };
        let plan = select::choose(&media, options, &self.caps)?;
        let live = extract::is_live(&media);
        let part = options.part();
        if let Some((start, _)) = part {
            let playable = plan.ext != "gif" && [&plan.single, &plan.video, &plan.audio].into_iter().flatten().any(|f| f.has_video() || f.has_audio());
            if live {
                return Err(DlError::Failed(crate::part::OF_LIVE.into()));
            }
            if !playable {
                return Err(DlError::Failed("Only a video or audio can be saved in part".into()));
            }
            if !self.caps.ffmpeg && !self.caps.media_muxer {
                return Err(DlError::Failed("Saving a part needs ffmpeg; install it, or save the whole video".into()));
            }
            if let Some(length) = media.duration.filter(|&d| d > 0) {
                crate::part::check_start(start, length as f64)?;
            }
        }
        let ids: Vec<String> = [&plan.single, &plan.video, &plan.audio].into_iter().flatten().map(|f| {
            // Keep partial ICY streams created before the extractor identified them explicitly.
            if media.extractor == extract::generic::NAME && live { "direct".into() } else { f.id.clone() }
        }).collect();
        let work = self.work_dir(id);
        let (index, folder, stale, listed, before) = self
            .update(id, |j| {
                // A direct file listed in a feed or playlist keeps the entry's title (its file name is often "default.mp3").
                let listed = j.parent.and(media.filename.as_ref()).and(j.title.clone());
                j.title = Some(listed.clone().unwrap_or_else(|| media.title.clone()));
                j.site = Some(media.extractor.clone());
                j.live = live;
                if media.thumbnail.is_some() {
                    j.thumbnail = media.thumbnail.clone();
                }
                let stale = j.formats != ids;
                j.formats = ids.clone();
                if stale || !work.exists() {
                    (j.bytes, j.recorded) = (0, None); // it starts over
                }
                (j.index, j.folder.clone(), stale, listed, j.recorded)
            })
            .ok_or(DlError::Canceled)?;
        if live && before.is_none() && options.stop_at.is_some_and(|at| now() >= at) {
            return Err(DlError::Failed("The time to stop this recording passed before it began".into()));
        }
        if stale {
            let _ = std::fs::remove_dir_all(&work);
        }
        std::fs::create_dir_all(&work)?;
        download::remove_spills(&work);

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
        let audio_only = extract_audio || plan.single.as_ref().is_some_and(|f| f.has_audio() && !f.has_video());
        self.stage(id, if audio_only { Stage::Audio } else { Stage::Video });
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
        let recorded = std::sync::atomic::AtomicU64::new(0);
        let take = download::Take { part, recorded: Some(&recorded) };
        // Its bytes, and where in the whole video it begins.
        let side = side_audio.zip(audio_dest.clone()).map(|(a, dest)| {
            let audio_done = &audio_done;
            move |stop: &AtomicBool| match a.protocol {
                crate::model::Protocol::Dash => download::hls(http, a, None, take, &dest, stop, &mut |_, _| {}).map(|out| (0, out.starts.0)),
                _ => download::http(http, a, &dest, stop, &mut |done, _| audio_done.store(done, Ordering::Relaxed)).map(|n| (n, 0.0)),
            }
        });
        let streams: Vec<(Role, &crate::model::Format)> = [(Role::Media, &plan.single), (Role::Video, &plan.video), (Role::Audio, &plan.audio)]
            .into_iter()
            .filter_map(|(r, f)| f.as_ref().map(|f| (r, f)))
            .filter(|(r, _)| !(side_audio.is_some() && *r == Role::Audio))
            .collect();
        let (_, side_got) = download::alongside(cancel, side, |cancel| -> Result<(), DlError> {
        for (role, f) in streams {
            let name = match role {
                Role::Video => "video",
                Role::Audio if !extract_audio => "audio",
                _ => "media",
            };
            if role == Role::Audio {
                self.stage(id, Stage::Audio);
            }
            let dest = work.join(format!("{name}.{}", f.ext));
            let mut progress = |done: u64, t: Option<u64>| {
                // Every segment of a live stream counts, for `recording_due`.
                if last.elapsed() < Duration::from_millis(500) && !(download::is_segmented(f) && t.is_none()) {
                    return;
                }
                let since = std::mem::replace(&mut last, Instant::now()).elapsed();
                let mut st = self.store.lock().unwrap();
                if let Some(j) = st.get(id) {
                    if download::is_segmented(f) {
                        j.progress = t.map(|t| done as f32 / t.max(1) as f32);
                        if t.is_none() {
                            // A playlist with no total is a live edge, even if the extractor did not say so.
                            j.live = true;
                            j.bytes = done; // a live recording counts bytes
                            j.recorded = Some(before.unwrap_or(0.0) + recorded.load(Ordering::Relaxed) as f64 / 1000.0);
                        }
                    } else {
                        let all = base + done + audio_done.load(Ordering::Relaxed);
                        j.bytes = all;
                        j.progress = total.map(|t| all as f32 / t.max(1) as f32);
                        if live {
                            // Radio has no timestamps here: the time it was received.
                            j.recorded = Some(j.recorded.unwrap_or(0.0) + since.as_secs_f64());
                        }
                    }
                }
                drop(st);
                self.save_progress();
            };
            if download::is_segmented(f) {
                let out = download::hls(http, f, options.max_height, take, &dest, cancel, &mut progress)?;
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
                    parts.push(Part { role: Role::Audio, path: apath.to_string_lossy().into(), ext: aext, lang: None, starts: part.map(|_| out.starts.1) });
                }
                let fixed = work.join(format!("{name}.{ext}"));
                if fixed != dest {
                    std::fs::rename(&dest, &fixed)?;
                }
                if extract_audio && parts.iter().any(|p| p.role == Role::Audio) {
                    continue; // The HLS variant supplied a separate audio rendition.
                }
                let role = if parts.iter().any(|p| p.role == Role::Audio) { Role::Video } else { role };
                parts.push(Part { role, path: fixed.to_string_lossy().into(), ext, lang: None, starts: part.map(|_| out.starts.0) });
            } else {
                base += download::http(http, f, &dest, cancel, &mut progress)?;
                parts.push(Part { role, path: dest.to_string_lossy().into(), ext: f.ext.clone(), lang: None, starts: None });
            }
        }
        Ok(())
        })?;
        let whole = base + side_got.map_or(0, |(bytes, _)| bytes);
        if let (Some((_, start)), Some(a), Some(dest)) = (side_got, side_audio, audio_dest) {
            parts.push(Part { role: Role::Audio, path: dest.to_string_lossy().into(), ext: a.ext.clone(), lang: None, starts: part.map(|_| start) });
        }
        if part.is_some() {
            let start = |r: Role| parts.iter().find(|p| p.role == r).and_then(|p| Some((Path::new(&p.path), p.starts?)));
            let exact = start(Role::Video).zip(start(Role::Audio)).map(|(v, a)| crate::part::audio_start(v, a));
            if let Some(a) = parts.iter_mut().find(|p| p.role == Role::Audio) {
                a.starts = exact.or(a.starts);
            }
        }
        let mut missing_subtitles = Vec::new();
        for s in plan.subtitles.iter().chain(&hls_subs) {
            let dest = work.join(format!("sub.{}.{}", sanitize(&s.lang), s.ext));
            if part.is_some() && !crate::part::can_cut_subtitle(&s.ext) {
                missing_subtitles.push(sanitize(&s.lang)); // whole, it would not match the part
            } else if dest.exists() || download::small(http, &s.url, &dest, cancel).is_ok() {
                parts.push(Part { role: Role::Subtitle, path: dest.to_string_lossy().into(), ext: s.ext.clone(), lang: Some(s.lang.clone()), starts: None });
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
        // Only X's silent MP4 needs making into a GIF; a file served as a GIF is one already.
        let convert = plan.single.as_ref().filter(|f| ext == "gif" && f.ext != "gif").map(|_| ext.clone());
        let video = options.mode == Mode::Video && (plan.video.is_some() || plan.single.as_ref().is_some_and(|f| f.has_video()));
        // One file with a picture may well be silent, whatever the site's list says (X gives silent videos an audio codec).
        let audio = parts.iter().any(|p| p.role == Role::Audio) || plan.single.as_ref().is_some_and(|f| f.has_audio() && !f.has_video());
        let duration = media.duration.filter(|&d| d > 0);
        let duration_seconds = match part {
            None => duration,
            Some((start, end)) => {
                let end = end.into_iter().chain(duration.map(|d| d as f64)).reduce(f64::min);
                end.map(|e| (e - start).round() as u64).filter(|&d| d > 0)
            }
        };
        let expected_media = (video || audio).then_some(ExpectedMedia { video, audio, duration_seconds });
        let stem = sanitize(&title_stem);
        let stem = part.map(|p| part_stem(&stem, p)).unwrap_or(stem);
        let cut = part.map(|(start, end)| Cut { start, end });
        self.update(id, |j| {
            j.output = Some(Output { stem, ext, folder, parts, expected_media, convert, cut });
            j.missing_subtitles = missing_subtitles;
            j.state = if j.state == State::Running { State::Downloaded } else { j.state };
            j.progress = Some(1.0);
            if whole > 0 {
                j.bytes = whole; // the last progress report was up to half a second before the end
            }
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
        let known = self.update(id, |j| {
            j.results = results;
            match error {
                None => {
                    j.state = State::Done;
                    j.clear_error();
                }
                // Cancelled while it was being saved.
                Some(_) if j.state == State::Canceled => {}
                Some(e) => {
                    j.state = State::Failed;
                    j.attempts += 1;
                    j.fail(e);
                }
            }
        });
        if ok || known.is_none() {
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
            if let Some(e) = error {
                j.fail(e);
            }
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
        st.settle();
        let over = |j: &Job| matches!(j.state, State::Done | State::Canceled | State::Failed);
        // Items stay for as long as their playlist does: its counts come from them.
        let kept: std::collections::HashSet<u64> = st.jobs.iter().filter(|j| j.kind == Kind::Playlist && !over(j)).map(|j| j.id).collect();
        st.jobs.retain(|j| !over(j) || j.parent.is_some_and(|p| kept.contains(&p)));
        drop(st);
        self.save();
    }

    /// Desktop finaliser: merge/remux with ffmpeg when available and move results into `out_dir`.
    pub fn finalize_local(&self, id: u64, out_dir: &Path, ffmpeg: Option<&Path>) -> Result<crate::finalize::LocalResult, String> {
        let job = self.jobs().into_iter().find(|j| j.id == id).ok_or("No such job")?;
        let out = job.output.ok_or("Job has no downloaded output")?;
        let pair = [Role::Video, Role::Audio].iter().all(|r| out.parts.iter().any(|p| p.role == *r));
        self.stage(id, if pair { Stage::Joining } else { Stage::Saving });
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
                  "The site refused the download (HTTP 403)",
                  "This HLS stream uses SAMPLE-AES or DRM encryption, which is not supported", "Unsupported link", "ARTE: Cette vidéo n'est plus disponible.", "HTTP 5"] {
            assert!(!super::transient(e), "{e}");
        }
    }

    #[test]
    fn a_long_youtube_list_starts_a_few_and_then_one_at_a_time() {
        use super::{YOUTUBE_BURST, YOUTUBE_GAP, YoutubePace};
        let (mut pace, t) = (YoutubePace::default(), std::time::Instant::now());
        for _ in 0..YOUTUBE_BURST {
            assert!(!pace.must_wait(t));
            pace.started(t);
        }
        assert!(pace.must_wait(t));
        assert!(!pace.must_wait(t + YOUTUBE_GAP));
        pace.started(t + YOUTUBE_GAP);
        assert!(pace.must_wait(t + YOUTUBE_GAP));
    }

    #[test]
    fn a_bot_check_makes_all_of_youtube_wait_and_then_give_up() {
        use super::{BOT_CHECK_WAIT, Engine, ErrorCode, Options, State};
        let dir = std::env::temp_dir().join(format!("dl-bot-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let e = Engine::open(&dir, Default::default()).unwrap();
        let links = "https://youtu.be/aaaaaaaaaaa https://youtu.be/bbbbbbbbbbb https://example.com/file";
        let id: Vec<u64> = e.submit(links, &Options::default()).unwrap().iter().map(|j| j.id).collect();
        let waits = || e.youtube.lock().unwrap().must_wait(std::time::Instant::now());
        let state = |id: u64| e.jobs().into_iter().find(|j| j.id == id).map(|j| (j.state, j.error_code)).unwrap();
        let refuse = || {
            e.update(id[0], |j| j.state = State::Running);
            e.failed(id[0], crate::errors::BOT_CHECK.into(), Some(BOT_CHECK_WAIT));
        };
        refuse();
        assert_eq!(state(id[0]), (State::Queued, Some(ErrorCode::BotCheck)));
        assert!(waits());
        assert_eq!(state(id[1]), (State::Queued, None));
        refuse();
        assert_eq!(state(id[0]).0, State::Queued);
        refuse();
        for i in 0..2 {
            assert_eq!(state(id[i]), (State::Failed, Some(ErrorCode::BotCheck)));
        }
        assert_eq!(state(id[2]), (State::Queued, None), "other sites carry on");
        e.control(id[1], "retry").unwrap();
        assert!(!waits(), "a retry by hand does not wait");
        std::fs::remove_dir_all(&dir).unwrap();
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
    fn a_recording_is_due_by_recorded_seconds_or_the_clock() {
        use super::{Engine, Options, State, now};
        let dir = std::env::temp_dir().join(format!("dl-due-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let engine = Engine::open(&dir, Default::default()).unwrap();
        let id = engine.submit("https://example.com/live", &Options::default()).unwrap().remove(0).id;
        let after = Options { stop_after: Some(10), ..Options::default() };
        let at = |t| Options { stop_at: Some(t), ..Options::default() };
        engine.update(id, |j| { j.state = State::Running; j.live = true; });
        assert!(!engine.recording_due(id, &at(now())), "nothing is recorded yet");
        engine.update(id, |j| j.recorded = Some(9.9));
        assert!(!engine.recording_due(id, &after) && !engine.recording_due(id, &at(now() + 60)));
        assert!(engine.recording_due(id, &at(now())));
        engine.update(id, |j| j.recorded = Some(10.0));
        assert!(engine.recording_due(id, &after));
        engine.update(id, |j| j.live = false);
        assert!(!engine.recording_due(id, &after), "an ordinary download is never cut short");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_part_is_for_one_download_and_its_errors_are_shown() {
        use super::{Engine, Options};
        let dir = std::env::temp_dir().join(format!("dl-part-prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let engine = Engine::open(&dir, Default::default()).unwrap();
        engine.set_prefs(Options { start: Some(5.0), stop_after: Some(9), max_height: Some(720), ..Options::default() }).unwrap();
        assert_eq!(engine.prefs(), Options { max_height: Some(720), ..Options::default() });
        // The page shows an error's own words only under this code.
        for e in [crate::model::PART_OF_PLAYLIST, crate::part::OF_LIVE, &crate::part::check_start(90.0, 60.0).unwrap_err()] {
            assert_eq!(serde_json::to_value(crate::errors::ErrorCode::of(e)).unwrap(), "internal", "{e}");
        }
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

#[cfg(test)]
mod priority_tests {
    use super::*;

    fn engine() -> (PathBuf, Engine) {
        let d = std::env::temp_dir().join(format!(
            "stash-now-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        let e = Engine::open(&d, Caps::default()).unwrap();
        (d, e)
    }

    fn submit(e: &Engine, n: usize) -> Vec<u64> {
        let text: Vec<String> = (0..n).map(|i| format!("https://example.com/{i}")).collect();
        e.submit(&text.join(" "), &Options::default()).unwrap().iter().map(|j| j.id).collect()
    }

    fn state(e: &Engine, id: u64) -> State {
        e.jobs().into_iter().find(|j| j.id == id).unwrap().state
    }

    /// Mark `ids` as running, each with the flag its worker would watch.
    fn start(e: &Engine, ids: &[u64]) -> Vec<Arc<AtomicBool>> {
        ids.iter()
            .map(|&id| {
                let f = Arc::new(AtomicBool::new(false));
                e.cancels.lock().unwrap().insert(id, f.clone());
                e.update(id, |j| j.state = State::Running);
                f
            })
            .collect()
    }

    fn stopped(flags: &[Arc<AtomicBool>]) -> Vec<bool> {
        flags.iter().map(|f| f.load(Ordering::Relaxed)).collect()
    }

    #[test]
    fn do_it_now_goes_first_and_the_others_keep_going() {
        let (d, e) = engine();
        let ids = submit(&e, 6);
        let next = || next_queued(&e.jobs(), |_| false).map(|i| e.jobs()[i].id);
        assert_eq!(next(), Some(ids[0]));
        e.set_slots(3);
        let flags = start(&e, &ids[..2]);
        e.control(ids[4], "now").unwrap();
        assert_eq!(next(), Some(ids[4]));
        assert_eq!(stopped(&flags), [false, false], "a slot is free: nothing has to stop");
        let more = start(&e, &ids[4..5]);
        assert_eq!(next(), Some(ids[2]), "the rest go on starting");
        e.control(ids[5], "now").unwrap();
        assert_eq!((stopped(&flags), stopped(&more)), (vec![false, true], vec![false]), "every slot taken: the last ordinary one steps back");
        e.control(ids[5], "now").unwrap();
        assert_eq!(stopped(&flags), [false, true], "asking twice stops no second one");
        // A live recording cannot be continued later, so it is never the one.
        e.update(ids[0], |j| j.live = true);
        e.control(ids[3], "now").unwrap();
        assert_eq!(stopped(&flags), [false, true]);
        // A paused job told to go now is queued again; a finished one cannot be.
        e.control(ids[2], "pause").unwrap();
        e.control(ids[2], "now").unwrap();
        assert_eq!(state(&e, ids[2]), State::Queued);
        e.update(ids[2], |j| j.state = State::Done);
        assert!(e.control(ids[2], "now").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Job 1 as an expanded playlist with `n` items, as `process_with_http` leaves it.
    fn playlist(e: &Engine, n: usize) -> (u64, Vec<u64>) {
        let ids = submit(e, n + 1);
        e.update(ids[0], |j| j.kind = Kind::Playlist);
        ids[1..].iter().for_each(|&c| _ = e.update(c, |j| j.parent = Some(ids[0])));
        (ids[0], ids[1..].to_vec())
    }

    #[test]
    fn a_playlist_row_acts_on_its_items() {
        use State::*;
        let (d, e) = engine();
        let (p, c) = playlist(&e, 5);
        assert_eq!(state(&e, p), Queued);
        assert!(next_queued(&e.jobs(), |_| false).is_some_and(|i| e.jobs()[i].id == c[0]), "the row itself never runs");
        e.finalized(c[0], vec!["/x/1.mp4".into()], None);
        e.finalized(c[1], vec![], Some("HTTP 404".into()));
        let flags = start(&e, &c[2..3]);
        e.control(p, "pause").unwrap();
        assert_eq!(stopped(&flags), [true]);
        assert_eq!(c.iter().map(|&i| state(&e, i)).collect::<Vec<_>>(), [Done, Failed, Paused, Paused, Paused]);
        assert_eq!(state(&e, p), Paused);
        e.cancels.lock().unwrap().clear(); // its worker returned
        assert!(e.control(p, "pause").is_err());
        e.control(p, "resume").unwrap();
        assert_eq!(c.iter().map(|&i| state(&e, i)).collect::<Vec<_>>(), [Done, Failed, Queued, Queued, Queued]);
        for &i in &c[2..] {
            e.finalized(i, vec![format!("/x/{i}.mp4")], None);
        }
        assert_eq!(state(&e, p), Done);
        e.control(p, "retry").unwrap();
        assert_eq!(c.iter().map(|&i| state(&e, i)).collect::<Vec<_>>(), [Done, Queued, Done, Done, Done], "only the failed one");
        // Items of a playlist in progress stay when the history is cleared.
        e.clear_finished();
        assert_eq!(e.jobs().len(), 6);
        // Remove takes a running item along, and stops it.
        let flags = start(&e, &c[1..2]);
        e.control(p, "remove").unwrap();
        assert!(e.jobs().is_empty() && stopped(&flags) == [true]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn several_links_are_taken_once_and_the_unusable_ones_named() {
        let (d, e) = engine();
        let text = "https://youtu.be/jNQXAC9IVRw\nhttps://youtu.be/jNQXAC9IVRw\nhttps://example.com/a ftp://x/y https://x.com/someone";
        let r = e.stash(text, &Options::default(), None).unwrap();
        assert_eq!(r.jobs.iter().map(|j| j.url.as_str()).collect::<Vec<_>>(), ["https://youtu.be/jNQXAC9IVRw", "https://example.com/a"]);
        let skipped = |u: &str| Skipped { url: u.into(), reason: ErrorCode::Unsupported };
        assert_eq!(r.skipped, [skipped("https://x.com/someone"), skipped("ftp://x/y")]);
        let l = e.links(&format!("as audio {text}")).unwrap();
        assert_eq!((l.links.len(), l.links[0].site, l.options.mode), (2, Some("youtube"), Mode::Audio), "what a paste would stash");
        let r = e.stash("ftp://x/y", &Options::default(), None).unwrap();
        assert!(r.jobs.is_empty() && r.skipped.len() == 1);
        assert!(e.stash("no link", &Options::default(), None).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_stage_only_moves_forward_and_ends_with_the_job() {
        let (d, e) = engine();
        let id = submit(&e, 1)[0];
        let stage = || e.jobs()[0].stage;
        e.stage(id, Stage::Video);
        assert_eq!(stage(), None, "not running yet");
        e.update(id, |j| j.state = State::Running);
        e.stage(id, Stage::Video);
        e.stage(id, Stage::Details);
        assert_eq!(stage(), Some(Stage::Video));
        e.update(id, |j| j.state = State::Downloaded);
        e.stage(id, Stage::Saving);
        assert_eq!(stage(), Some(Stage::Saving));
        e.finalized(id, vec![], Some("cannot write x: No space left on device".into()));
        let j = e.jobs().remove(0);
        assert_eq!((j.stage, j.error_code, j.attempts), (None, Some(ErrorCode::DiskFull), 1));
        e.control(id, "retry").unwrap();
        let j = e.jobs().remove(0);
        assert_eq!((j.error, j.error_code, j.attempts), (None, None, 1));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn submit_routes_by_rules_and_explicit_folder_wins() {
        let (d, e) = engine();
        e.edit_folders(|t| t.create(None, "YouTube Music", &crate::rules::RuleChoice::Auto, None))
            .unwrap();
        e.edit_folders(|t| t.create(None, "Videos", &crate::rules::RuleChoice::Auto, None))
            .unwrap();
        let audio = Options {
            mode: Mode::Audio,
            ..Options::default()
        };
        let j = e
            .submit("https://music.youtube.com/watch?v=jNQXAC9IVRw", &audio)
            .unwrap()
            .remove(0);
        assert_eq!(j.folder.as_deref(), Some("YouTube Music"));
        let j = e
            .submit("https://vimeo.com/1", &Options::default())
            .unwrap()
            .remove(0);
        assert_eq!(j.folder.as_deref(), Some("Videos"));
        let j = e
            .submit_to(
                "https://vimeo.com/2",
                &Options::default(),
                Some("Trips/2026"),
            )
            .unwrap()
            .remove(0);
        assert_eq!(j.folder.as_deref(), Some("Trips/2026"));
        assert!(
            e.submit_to("https://vimeo.com/3", &Options::default(), Some("../x"))
                .is_err()
        );
        // Rules persist across a restart.
        drop(e);
        let e = Engine::open(&d, Caps::default()).unwrap();
        assert_eq!(e.folders().folders.len(), 2);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn wait_changes_wakes_on_a_change() {
        let (d, e) = engine();
        e.submit("https://example.com/first", &Options::default())
            .unwrap();
        let rev = e.changes_since(0).rev;
        assert!(rev > 0);
        let t0 = Instant::now();
        let quiet = e.wait_changes(rev, Duration::from_millis(150));
        assert!(quiet.jobs.is_empty() && t0.elapsed() >= Duration::from_millis(140));
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(50));
                e.submit("https://example.com/x", &Options::default())
                    .unwrap();
            });
            let c = e.wait_changes(rev, Duration::from_secs(5));
            assert_eq!(c.jobs.len(), 1);
        });
        let _ = std::fs::remove_dir_all(&d);
    }
}
