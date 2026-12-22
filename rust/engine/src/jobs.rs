//! Persistent job records: `jobs.json` is a snapshot, replaced atomically; `jobs.log` holds one JSON
//! line per change since that snapshot. A save appends only what changed, and the log is folded into a
//! new snapshot once it outgrows the old one. A store written before the log existed is a snapshot alone.

use crate::errors::{EMPTY, ErrorCode};
use crate::model::Options;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Queued,
    Running,
    Paused,
    /// Streams are on disk in the work folder; the platform must merge/copy them out.
    Downloaded,
    Done,
    Failed,
    Canceled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Download,
    Playlist,
    /// A file shared into the app and copied to the output folder.
    Import,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// A complete file as served (muxed media, audio-only, a PDF ...).
    Media,
    Video,
    Audio,
    Subtitle,
}

/// What a running download is doing. Ordered: within one attempt it only moves forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Details,
    /// The picture, with its sound when both come together; also a photo or any other single file.
    Video,
    Audio,
    Joining,
    Saving,
}

/// A playlist's items, without the ones that were cancelled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Items {
    pub total: u32,
    pub saved: u32,
    pub failed: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub role: Role,
    pub path: String,
    pub ext: String,
    pub lang: Option<String>,
    /// For [`Output::cut`]: where in the whole video, in seconds, this file begins. Absent: at its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts: Option<f64>,
}

/// The part of the whole video to keep, in its own seconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    pub start: f64,
    /// Absent: to the end.
    pub end: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExpectedMedia {
    pub video: bool,
    pub audio: bool,
    pub duration_seconds: Option<u64>,
}

/// What the platform finaliser must produce.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Output {
    /// File name without extension, already sanitised.
    pub stem: String,
    /// Wanted extension of the main file. When a container change is impossible on the
    /// platform, the finaliser keeps the part's own extension instead.
    pub ext: String,
    /// Sub-folder inside the user's output folder (playlist name), sanitised.
    pub folder: Option<String>,
    pub parts: Vec<Part>,
    /// Absent for non-media files and jobs downloaded by older versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_media: Option<ExpectedMedia>,
    /// Format the platform finaliser must convert the parts to, when `ext` is not a container it can copy to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert: Option<String>,
    /// Only this part is wanted; `expected_media` has the part's length. The parts may hold more around
    /// it, or the whole video. Without `ffmpeg` it may begin at the keyframe before `start`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut: Option<Cut>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    pub kind: Kind,
    pub url: String,
    pub options: Options,
    pub state: State,
    pub title: Option<String>,
    pub site: Option<String>,
    pub folder: Option<String>,
    pub index: Option<u32>,
    pub parent: Option<u64>,
    pub created: u64,
    pub updated: u64,
    /// 0.0–1.0 when known.
    pub progress: Option<f32>,
    pub bytes: u64,
    /// A live stream or radio being recorded: it has no total and ends when the stream does or is stopped.
    /// Serialized as `live_radio`: the app reads that key, and saved jobs.log entries use it.
    #[serde(default, rename = "live_radio", skip_serializing_if = "std::ops::Not::not")]
    pub live: bool,
    /// Seconds recorded so far of a live stream, across pauses; `Options::stop_after` counts these.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded: Option<f64>,
    /// Only while the job is running or downloaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<Stage>,
    /// Picture address from the site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    pub error: Option<String>,
    /// Set and cleared with `error`, through [`Job::fail`] and [`Job::clear_error`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    /// Requested caption languages that could not be saved alongside the media.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_subtitles: Vec<String>,
    /// Failed tries so far, a retry by hand included.
    pub attempts: u32,
    /// Playlist only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Items>,
    /// Selected format IDs; a changed selection discards stale part files.
    pub formats: Vec<String>,
    pub output: Option<Output>,
    /// Final file locations (paths on desktop, content URIs on Android).
    pub results: Vec<String>,
    /// Store revision of this job's latest change (see [`Store::rev`]).
    #[serde(default)]
    pub rev: u64,
    /// "Do it now": this job starts before every other waiting one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub priority: bool,
    /// Where the CLI saves it (`--out` when it was queued), so a later run from another folder does not
    /// save it there. A playlist's items follow their parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save_to: Option<PathBuf>,
}

impl Job {
    pub fn fail(&mut self, error: String) {
        let code = ErrorCode::of(&error);
        self.error = Some(if code == ErrorCode::Empty { EMPTY.into() } else { error });
        self.error_code = Some(code);
    }

    pub fn clear_error(&mut self) {
        (self.error, self.error_code) = (None, None);
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Store {
    pub next_id: u64,
    pub jobs: Vec<Job>,
    /// Remembered default options (the last ones the user chose).
    #[serde(default)]
    pub prefs: Options,
    /// Revision of the newest change. Each [`Store::save`] that finds changes takes the next number
    /// and stamps it on the jobs it changed; it only ever grows, across restarts too.
    #[serde(default)]
    pub rev: u64,
    /// Each job as last saved: `save` compares against it to find what changed, wherever it changed.
    #[serde(skip)]
    seen: HashMap<u64, Job>,
    #[serde(skip)]
    seen_meta: (u64, Options),
    /// Changes found by `commit` and not yet appended to the log.
    #[serde(skip)]
    pending: Vec<Entry>,
    /// Recently removed jobs and the revision they went at, for [`Store::changes_since`].
    #[serde(skip)]
    gone: VecDeque<(u64, u64)>,
    /// Oldest revision a client can still be brought up to date from with a delta.
    #[serde(skip)]
    floor: u64,
    #[serde(skip)]
    snapshot_bytes: u64,
    #[serde(skip)]
    log_bytes: u64,
    /// An append failed, so the log may end mid-line: the next save writes a snapshot instead.
    #[serde(skip)]
    log_broken: bool,
}

/// What changed since a revision, as returned by [`Store::changes_since`].
#[derive(Serialize)]
pub struct Changes {
    /// Pass this as `since` next time.
    pub rev: u64,
    /// The client cannot be brought up to date from a delta: replace its whole list with `jobs`.
    pub full: bool,
    pub jobs: Vec<Job>,
    /// Jobs removed since (always empty when `full`).
    pub removed: Vec<u64>,
    pub prefs: Options,
}

/// Removals remembered for deltas; a client that is further behind gets a full list.
const MAX_GONE: usize = 1024;

/// One line of `jobs.log`. Every entry carries the revision it was saved at, so replaying entries a
/// newer snapshot already contains (a crash between writing it and removing the log) changes nothing.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Entry {
    Job(Box<Job>),
    Remove { id: u64, rev: u64 },
    Meta { next_id: u64, prefs: Options, rev: u64 },
    /// One save's changes when there are several, on one line, so a crash keeps all of them or none:
    /// half of a playlist's items, or items without the next free ID, would be lost or doubled later.
    Batch(Vec<Entry>),
}

impl Entry {
    fn rev(&self) -> u64 {
        match self {
            Entry::Job(j) => j.rev,
            Entry::Remove { rev, .. } | Entry::Meta { rev, .. } => *rev,
            Entry::Batch(b) => b.iter().map(Entry::rev).max().unwrap_or(0),
        }
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The log is folded into a snapshot once it passes the snapshot's size, and at least this big.
const MIN_LOG_BYTES: u64 = 1 << 20;

impl Store {
    fn file(dir: &Path) -> PathBuf {
        dir.join("jobs.json")
    }

    fn log_file(dir: &Path) -> PathBuf {
        dir.join("jobs.log")
    }

    /// The store as another process last wrote it, for read-only views while that process owns the
    /// folder: running jobs stay running, and nothing is written (no compaction, which would race the
    /// owner's own writes). A log line being appended at this moment reads as cut short and is skipped.
    pub fn read(dir: &Path) -> Result<Store, String> {
        let mut st = Self::snapshot(dir)?;
        st.replay(dir)?;
        Ok(st)
    }

    fn snapshot(dir: &Path) -> Result<Store, String> {
        Ok(match std::fs::read(Self::file(dir)) {
            Ok(b) => {
                let mut st: Store = serde_json::from_slice(&b).map_err(|e| format!("job store is corrupt: {e}"))?;
                st.snapshot_bytes = b.len() as u64;
                st
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Store { next_id: 1, ..Store::default() },
            Err(e) => return Err(format!("cannot read job store: {e}")),
        })
    }

    pub fn load(dir: &Path) -> Result<Store, String> {
        let mut st = Self::snapshot(dir)?;
        let replayed = st.replay(dir)?;
        for j in &mut st.jobs {
            if j.state == State::Running {
                j.state = State::Queued; // the process died mid-download; part files remain
            }
        }
        st.seen = st.jobs.iter().map(|j| (j.id, j.clone())).collect();
        st.seen_meta = (st.next_id, st.prefs.clone());
        st.floor = st.rev; // removals before this start are not remembered
        if replayed {
            st.compact(dir).unwrap_or_else(|e| {
                eprintln!("download-engine: {e}");
                st.log_broken = true;
            });
        }
        Ok(st)
    }

    /// Apply `jobs.log` on top of the snapshot. Returns whether a log existed. A last line cut short
    /// by a crash is ignored; a damaged line anywhere else is an error.
    fn replay(&mut self, dir: &Path) -> Result<bool, String> {
        // Bytes, not text: a line can be cut inside a character.
        let log = match std::fs::read(Self::log_file(dir)) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(format!("cannot read job store log: {e}")),
        };
        let base = self.rev;
        let mut index: HashMap<u64, usize> = self.jobs.iter().enumerate().map(|(i, j)| (j.id, i)).collect();
        let mut removed = HashSet::new();
        let mut lines = log.strip_suffix(b"\n").unwrap_or(&log).split(|&b| b == b'\n').enumerate().peekable();
        while let Some((n, line)) = lines.next() {
            let entry = match serde_json::from_slice::<Entry>(line) {
                Ok(e) => e,
                Err(_) if lines.peek().is_none() => break,
                Err(e) => return Err(format!("job store log is corrupt at line {}: {e}", n + 1)),
            };
            let batch = match entry {
                Entry::Batch(b) => b,
                one => vec![one],
            };
            for entry in batch {
                if entry.rev() <= base {
                    continue; // already in the snapshot
                }
                self.rev = self.rev.max(entry.rev());
                match entry {
                    Entry::Job(j) => {
                        self.next_id = self.next_id.max(j.id + 1); // logs from before batches could lose it
                        match index.get(&j.id) {
                            Some(&i) => self.jobs[i] = *j,
                            None => {
                                index.insert(j.id, self.jobs.len());
                                self.jobs.push(*j);
                            }
                        }
                    }
                    Entry::Remove { id, .. } => {
                        removed.insert(id);
                    }
                    Entry::Meta { next_id, prefs, .. } => (self.next_id, self.prefs) = (next_id, prefs),
                    Entry::Batch(_) => {} // never nested
                }
            }
        }
        self.jobs.retain(|j| !removed.contains(&j.id));
        Ok(true)
    }

    /// Bring the derived fields up to date: a stage only on a job in progress, and on a playlist's row
    /// what its items add up to. Every read and save goes through here, so nothing else sets them.
    pub fn settle(&mut self) {
        #[derive(Default)]
        struct Sum {
            items: Items,
            progress: f32,
            bytes: u64,
            updated: u64,
            running: bool,
            queued: bool,
            paused: bool,
            priority: bool,
            code: Option<ErrorCode>,
        }
        let mut sums: HashMap<u64, Sum> = HashMap::new();
        for j in &mut self.jobs {
            if !matches!(j.state, State::Running | State::Downloaded) {
                j.stage = None;
            }
            if let (Some(e), None) = (&j.error, j.error_code) {
                j.error_code = Some(ErrorCode::of(e)); // saved before codes existed
            }
            let Some(parent) = j.parent else { continue };
            let s = sums.entry(parent).or_default();
            s.updated = s.updated.max(j.updated);
            if j.state == State::Canceled {
                continue;
            }
            s.items.total += 1;
            s.bytes += j.bytes;
            s.priority |= j.priority;
            match j.state {
                State::Done => s.items.saved += 1,
                State::Failed => {
                    s.items.failed += 1;
                    s.code = s.code.or(j.error_code);
                }
                State::Running | State::Downloaded => s.running = true,
                State::Queued => s.queued = true,
                State::Paused | State::Canceled => s.paused = true,
            }
            s.progress += if matches!(j.state, State::Done | State::Failed) { 1.0 } else { j.progress.unwrap_or(0.0) };
        }
        for j in self.jobs.iter_mut().filter(|j| j.kind == Kind::Playlist) {
            let Some(s) = sums.get(&j.id) else {
                // Its items were all removed: nothing is left to wait for.
                if !matches!(j.state, State::Done | State::Failed | State::Canceled) {
                    j.state = State::Done;
                }
                continue;
            };
            j.state = match s.items {
                _ if s.running => State::Running,
                _ if s.queued => State::Queued,
                _ if s.paused => State::Paused,
                Items { total: 0, .. } => State::Canceled,
                Items { saved: 0, .. } => State::Failed,
                _ => State::Done,
            };
            j.items = Some(s.items);
            j.progress = Some(if s.items.total == 0 { 0.0 } else { s.progress / s.items.total as f32 });
            j.bytes = s.bytes;
            j.updated = j.updated.max(s.updated);
            j.priority = s.priority;
            if j.state == State::Failed {
                j.error = Some("Nothing in this playlist could be saved".into());
                j.error_code = s.code.or(Some(ErrorCode::Internal));
            } else {
                j.clear_error();
            }
        }
    }

    /// Find everything that differs from the last commit and stamp it with the next revision.
    fn commit(&mut self) {
        self.settle();
        let rev = self.rev + 1;
        let (known, mut found) = (self.seen.len(), 0);
        let mut out = std::mem::take(&mut self.pending);
        let queued = out.len();
        for j in &mut self.jobs {
            match self.seen.get(&j.id) {
                Some(old) if old == j => {
                    found += 1;
                    continue;
                }
                Some(_) => found += 1,
                None => {}
            }
            j.rev = rev;
            self.seen.insert(j.id, j.clone());
            out.push(Entry::Job(Box::new(j.clone())));
        }
        if found < known {
            let live: HashSet<u64> = self.jobs.iter().map(|j| j.id).collect();
            let gone: Vec<u64> = self.seen.keys().filter(|id| !live.contains(id)).copied().collect();
            for id in gone {
                self.seen.remove(&id);
                self.gone.push_back((rev, id));
                if self.gone.len() > MAX_GONE {
                    self.floor = self.floor.max(self.gone.pop_front().map_or(0, |g| g.0));
                }
                out.push(Entry::Remove { id, rev });
            }
        }
        if (self.next_id, &self.prefs) != (self.seen_meta.0, &self.seen_meta.1) {
            self.seen_meta = (self.next_id, self.prefs.clone());
            out.push(Entry::Meta { next_id: self.next_id, prefs: self.prefs.clone(), rev });
        }
        if out.len() > queued {
            self.rev = rev;
        }
        self.pending = out;
    }

    /// The jobs changed and removed after revision `since` (0 asks for everything). Picks up changes
    /// made since the last save, so progress is as fresh as the engine's memory.
    pub fn changes_since(&mut self, since: u64) -> Changes {
        self.commit();
        let full = since == 0 || since < self.floor || since > self.rev;
        Changes {
            rev: self.rev,
            full,
            jobs: self.jobs.iter().filter(|j| full || j.rev > since).cloned().collect(),
            removed: if full { vec![] } else { self.gone.iter().filter(|g| g.0 > since).map(|g| g.1).collect() },
            prefs: self.prefs.clone(),
        }
    }

    /// Write what changed since the last save: a few appended lines, or a fresh snapshot when the
    /// log has grown large.
    pub fn save(&mut self, dir: &Path) -> Result<(), String> {
        self.commit();
        let mut entries = std::mem::take(&mut self.pending);
        if entries.is_empty() && !self.log_broken {
            return Ok(());
        }
        let line = if entries.len() == 1 { entries.remove(0) } else { Entry::Batch(entries) };
        let mut buf = serde_json::to_vec(&line).map_err(|e| e.to_string())?;
        buf.push(b'\n');
        if self.log_broken || self.log_bytes + buf.len() as u64 > MIN_LOG_BYTES.max(self.snapshot_bytes) {
            return self.compact(dir);
        }
        use std::io::Write;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(Self::log_file(dir))
            .and_then(|mut f| f.write_all(&buf))
            .map_err(|e| {
                self.log_broken = true;
                format!("cannot append to job store log: {e}")
            })?;
        self.log_bytes += buf.len() as u64;
        Ok(())
    }

    /// Replace the snapshot with the current state and drop the log.
    fn compact(&mut self, dir: &Path) -> Result<(), String> {
        let tmp = dir.join("jobs.json.tmp");
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        // Synced before it replaces the old one, so a power cut cannot leave an empty store.
        std::fs::File::create(&tmp).and_then(|mut f| std::io::Write::write_all(&mut f, &data).and_then(|_| f.sync_data())).map_err(|e| {
            let _ = std::fs::remove_file(&tmp); // a full disk gets its space back
            format!("cannot write job store: {e}")
        })?;
        std::fs::rename(&tmp, Self::file(dir)).map_err(|e| format!("cannot replace job store: {e}"))?;
        // A crash before this point leaves a log whose entries all sit at or below the snapshot's revision.
        match std::fs::remove_file(Self::log_file(dir)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("cannot remove job store log: {e}")),
            _ => {}
        }
        (self.snapshot_bytes, self.log_bytes, self.log_broken) = (data.len() as u64, 0, false);
        Ok(())
    }

    pub fn add(&mut self, kind: Kind, url: String, options: Options) -> &mut Job {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        let t = now();
        self.jobs.push(Job {
            id,
            kind,
            url,
            options,
            state: State::Queued,
            title: None,
            site: None,
            folder: None,
            index: None,
            parent: None,
            created: t,
            updated: t,
            progress: None,
            bytes: 0,
            live: false,
            recorded: None,
            stage: None,
            thumbnail: None,
            error: None,
            error_code: None,
            missing_subtitles: vec![],
            attempts: 0,
            items: None,
            formats: vec![],
            output: None,
            results: vec![],
            rev: 0,
            priority: false,
            save_to: None,
        });
        self.jobs.last_mut().unwrap()
    }

    pub fn get(&mut self, id: u64) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.id == id)
    }
}

/// Make `s` safe as a file or folder name on Android, Linux and Windows.
/// `stem`, already sanitised, naming the part it holds, so that the file never takes the name of the whole
/// video or of another part: "Title [id] (12m30s-18m05s)".
pub fn part_stem(stem: &str, (start, end): (f64, Option<f64>)) -> String {
    let clock = |t: f64| {
        let ms = (t * 1000.0).round() as u64;
        let (h, m, s) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60);
        let part = match ms % 1000 {
            0 => String::new(),
            f => format!(".{f:03}").trim_end_matches('0').to_string(),
        };
        if h > 0 { format!("{h}h{m:02}m{s:02}{part}s") } else { format!("{m}m{s:02}{part}s") }
    };
    let label = format!(" ({}-{})", clock(start), end.map_or("end".into(), clock));
    format!("{}{label}", stem[..stem.floor_char_boundary(MAX_STEM_BYTES - label.len())].trim_end())
}

// Linux and Android commonly limit each component to 255 bytes. Reserve space
// for duplicate counters, subtitle language and extension, e.g. " (1).hi.vtt".
const MAX_STEM_BYTES: usize = 220;

pub fn sanitize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else if c.is_control() || r#"/\:*?"<>|"#.contains(c) { '_' } else { c })
        .collect();
    let compact = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = compact.trim_matches(['.', ' ']);
    let end = name.char_indices().nth(150).map_or(name.len(), |(i, _)| i);
    let mut t = name[..name.floor_char_boundary(end.min(MAX_STEM_BYTES))]
        .trim_end_matches(['.', ' '])
        .to_string();
    let upper = t.to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "LPT1", "LPT2", "LPT3"];
    if t.is_empty() || reserved.contains(&upper.as_str()) {
        t = format!("_{t}");
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_named_after_its_times() {
        assert_eq!(part_stem("Clip [x]", (750.0, Some(1085.0))), "Clip [x] (12m30s-18m05s)");
        assert_eq!(part_stem("Clip", (0.0, Some(3723.25))), "Clip (0m00s-1h02m03.25s)");
        assert_eq!(part_stem("Clip", (90.5, None)), "Clip (1m30.5s-end)");
        let long = part_stem(&sanitize(&"खेल🏏".repeat(40)), (750.0, Some(1085.0)));
        assert!(long.len() <= MAX_STEM_BYTES && long.ends_with(" (12m30s-18m05s)"), "{long}");
    }

    #[test]
    fn sanitizes() {
        assert_eq!(sanitize("a/b: c?  \"d\"."), "a_b_ c_ _d_");
        assert_eq!(sanitize(".."), "_");
        assert_eq!(sanitize("CON"), "_CON");
        assert_eq!(sanitize("live!\n\nNow\tshare"), "live! Now share");
        assert_eq!(sanitize(&"a".repeat(200)), "a".repeat(150));
        assert_eq!(sanitize(&"é".repeat(200)), "é".repeat(110));
        assert_eq!(sanitize(&format!("{}🏏", "अ".repeat(73))), "अ".repeat(73));
    }

    #[test]
    fn roundtrip_and_recovery() {
        let dir = std::env::temp_dir().join(format!("dl-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Store::load(&dir).unwrap();
        s.add(Kind::Download, "https://a".into(), Options::default()).state = State::Running;
        s.save(&dir).unwrap();
        let s2 = Store::load(&dir).unwrap();
        assert_eq!(s2.jobs[0].state, State::Queued);
        assert_eq!(s2.next_id, 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dl-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn ids(s: &Store) -> Vec<(u64, State)> {
        s.jobs.iter().map(|j| (j.id, j.state)).collect()
    }

    /// A job store as the previous version wrote it: one JSON file, no log, no revisions.
    #[test]
    fn reads_the_old_single_file_format() {
        let dir = scratch("old");
        let job = r#"{"id":4,"kind":"download","url":"https://a/x","options":{},"state":"running","title":"T","site":null,"folder":null,"index":null,"parent":null,"created":1,"updated":2,"progress":0.5,"bytes":9,"error":null,"attempts":1,"formats":["18"],"output":null,"results":[]}"#;
        std::fs::write(dir.join("jobs.json"), format!(r#"{{"next_id":5,"jobs":[{job}],"prefs":{{}}}}"#)).unwrap();
        let mut s = Store::load(&dir).unwrap();
        assert_eq!((s.next_id, s.jobs.len(), s.jobs[0].state, s.jobs[0].rev), (5, 1, State::Queued, 0));
        s.add(Kind::Download, "https://b".into(), Options::default());
        s.save(&dir).unwrap();
        assert_eq!(ids(&Store::load(&dir).unwrap()), vec![(4, State::Queued), (5, State::Queued)]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Before playlists followed their items, one was `done` as soon as its items were queued.
    #[test]
    fn an_old_playlist_takes_the_state_of_its_items() {
        let dir = scratch("oldlist");
        let line = |id: u64, kind: &str, state: &str, parent: &str| {
            format!(r#"{{"job":{{"id":{id},"kind":"{kind}","url":"https://a/{id}","options":{{}},"state":"{state}","title":"T (3 items)","site":null,"folder":null,"index":null,"parent":{parent},"created":1,"updated":2,"progress":1.0,"bytes":0,"error":null,"attempts":0,"formats":[],"output":null,"results":[],"rev":{id}}}}}"#)
        };
        let log = [line(1, "playlist", "done", "null"), line(2, "download", "done", "1"), line(3, "download", "running", "1"), line(4, "download", "failed", "1"), line(5, "playlist", "done", "null")];
        std::fs::write(dir.join("jobs.log"), log.join("\n") + "\n").unwrap();
        let mut s = Store::load(&dir).unwrap();
        s.save(&dir).unwrap();
        assert_eq!(s.jobs[0].state, State::Queued);
        assert_eq!(s.jobs[0].items, Some(Items { total: 3, saved: 1, failed: 1 }));
        assert_eq!((s.jobs[4].state, s.jobs[4].items), (State::Done, None), "items cleared long ago: left as it was");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_playlist_follows_its_items() {
        use State::*;
        let mut s = Store::default();
        s.add(Kind::Playlist, "https://p".into(), Options::default());
        for i in 0..4 {
            s.add(Kind::Download, format!("https://p/{i}"), Options::default()).parent = Some(1);
        }
        let mut with = |states: [State; 4]| {
            for (j, state) in s.jobs[1..].iter_mut().zip(states) {
                (j.state, j.progress) = (state, Some(0.5));
            }
            s.settle();
            let i = s.jobs[0].items.unwrap();
            (s.jobs[0].state, (i.total, i.saved, i.failed), s.jobs[0].progress.unwrap(), s.jobs[0].error_code)
        };
        assert_eq!(with([Done, Running, Queued, Paused]), (Running, (4, 1, 0), 0.625, None));
        assert_eq!(with([Done, Downloaded, Queued, Failed]).0, Running, "still being saved");
        assert_eq!(with([Done, Queued, Queued, Paused]).0, Queued);
        assert_eq!(with([Done, Failed, Paused, Paused]), (Paused, (4, 1, 1), 0.75, None));
        assert_eq!(with([Done, Failed, Failed, Done]), (Done, (4, 2, 2), 1.0, None), "partly saved");
        assert_eq!(with([Failed; 4]), (Failed, (4, 0, 4), 1.0, Some(ErrorCode::Internal)));
        assert_eq!(with([Done, Canceled, Done, Done]), (Done, (3, 3, 0), 1.0, None));
        assert_eq!(with([Canceled; 4]).0, Canceled);
    }

    #[test]
    fn saves_append_and_survive_restart() {
        let dir = scratch("log");
        let mut s = Store::load(&dir).unwrap();
        for u in ["a", "b", "c"] {
            s.add(Kind::Download, format!("https://{u}"), Options::default());
        }
        s.save(&dir).unwrap();
        let first = std::fs::metadata(dir.join("jobs.log")).unwrap().len();
        s.get(2).unwrap().state = State::Done;
        s.jobs.retain(|j| j.id != 3);
        s.prefs.max_height = Some(480);
        s.save(&dir).unwrap();
        s.save(&dir).unwrap(); // nothing changed: nothing written
        let second = std::fs::metadata(dir.join("jobs.log")).unwrap().len();
        assert!(second > first && second < first * 2, "a change appends a few lines, not the whole store ({first} -> {second})");
        let l = Store::load(&dir).unwrap();
        assert_eq!(ids(&l), vec![(1, State::Queued), (2, State::Done)]);
        assert_eq!((l.next_id, l.prefs.max_height, l.rev), (4, Some(480), s.rev));
        assert!(!dir.join("jobs.log").exists(), "opening folds the log into the snapshot");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn torn_last_line_is_ignored_and_a_damaged_middle_is_an_error() {
        use std::io::Write;
        let dir = scratch("torn");
        let mut s = Store::load(&dir).unwrap();
        s.add(Kind::Download, "https://a".into(), Options::default());
        s.save(&dir).unwrap();
        let log = || std::fs::OpenOptions::new().append(true).open(dir.join("jobs.log")).unwrap();
        log().write_all(b"{\"job\":{\"id\":9,\"ki").unwrap(); // the process died mid-write
        assert_eq!(ids(&Store::load(&dir).unwrap()), vec![(1, State::Queued)]);
        std::fs::write(dir.join("jobs.log"), "not json\n{\"remove\":{\"id\":1,\"rev\":9}}\n").unwrap();
        assert!(Store::load(&dir).err().unwrap().contains("line 1"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The process can die with any part of the last save written.
    #[test]
    fn a_save_cut_anywhere_is_kept_whole_or_not_at_all() {
        let dir = scratch("cut");
        let mut s = Store::load(&dir).unwrap();
        s.add(Kind::Download, "https://p".into(), Options::default());
        s.save(&dir).unwrap();
        let before = std::fs::read(dir.join("jobs.log")).unwrap().len();
        s.get(1).unwrap().kind = Kind::Playlist;
        for i in 0..3 {
            let c = s.add(Kind::Download, format!("https://p/{i}"), Options::default());
            (c.parent, c.title) = (Some(1), Some("ひとつ".into())); // a cut can fall inside a character
        }
        s.save(&dir).unwrap();
        let log = std::fs::read(dir.join("jobs.log")).unwrap();
        let _ = std::fs::remove_file(dir.join("jobs.json"));
        for cut in before..=log.len() {
            std::fs::write(dir.join("jobs.log"), &log[..cut]).unwrap();
            let l = Store::read(&dir).unwrap();
            let whole = cut >= log.len() - 1; // only the line break may be missing
            assert_eq!((l.jobs.len(), l.next_id), if whole { (4, 5) } else { (1, 2) }, "cut at {cut} of {}", log.len());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The process died after the snapshot was replaced but before the log was removed: the log's
    /// older entries must not roll the newer snapshot back.
    #[test]
    fn stale_log_after_a_snapshot_changes_nothing() {
        let dir = scratch("stale");
        let mut s = Store::load(&dir).unwrap();
        s.add(Kind::Download, "https://a".into(), Options::default());
        s.add(Kind::Download, "https://b".into(), Options::default());
        s.save(&dir).unwrap();
        s.get(1).unwrap().progress = Some(0.2);
        s.save(&dir).unwrap();
        let old_log = std::fs::read(dir.join("jobs.log")).unwrap();
        s.get(1).unwrap().progress = Some(0.9);
        s.jobs.retain(|j| j.id != 2);
        s.save(&dir).unwrap();
        s.compact(&dir).unwrap();
        std::fs::write(dir.join("jobs.log"), old_log).unwrap();
        let l = Store::load(&dir).unwrap();
        assert_eq!(ids(&l), vec![(1, State::Queued)], "the removed job stays removed");
        assert_eq!(l.jobs[0].progress, Some(0.9));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_large_log_is_folded_into_the_snapshot() {
        let dir = scratch("fold");
        let mut s = Store::load(&dir).unwrap();
        s.add(Kind::Download, "https://a".into(), Options::default());
        s.get(1).unwrap().title = Some("x".repeat(100_000));
        for i in 0..20 {
            s.get(1).unwrap().bytes = i;
            s.save(&dir).unwrap();
        }
        let log = std::fs::metadata(dir.join("jobs.log")).map_or(0, |m| m.len());
        assert!(log < MIN_LOG_BYTES, "20 saves of a 100 kB job stayed bounded: {log}");
        assert!(std::fs::metadata(dir.join("jobs.json")).unwrap().len() > 100_000);
        assert_eq!(Store::load(&dir).unwrap().jobs[0].bytes, 19);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn feed(c: &Changes) -> (Vec<u64>, Vec<u64>) {
        (c.jobs.iter().map(|j| j.id).collect(), c.removed.clone())
    }

    #[test]
    fn change_feed_returns_only_what_changed() {
        let mut s = Store::default();
        for u in ["a", "b", "c"] {
            s.add(Kind::Download, format!("https://{u}"), Options::default());
        }
        let all = s.changes_since(0);
        assert!(all.full && feed(&all) == (vec![1, 2, 3], vec![]));
        let r0 = all.rev;
        assert!(r0 > 0 && s.changes_since(r0).jobs.is_empty() && s.changes_since(r0).rev == r0, "no change, no news, same revision");
        s.get(2).unwrap().progress = Some(0.5); // changed in memory, never saved
        let c = s.changes_since(r0);
        assert!(!c.full && feed(&c) == (vec![2], vec![]) && c.rev > r0);
        s.jobs.retain(|j| j.id != 1);
        s.add(Kind::Download, "https://d".into(), Options::default());
        let d = s.changes_since(c.rev);
        assert_eq!(feed(&d), (vec![4], vec![1]));
        assert_eq!(feed(&s.changes_since(r0)), (vec![2, 4], vec![1]), "a client further behind gets the union");
        assert!(s.changes_since(d.rev + 5).full, "a revision from the future means another run: start over");
    }

    #[test]
    fn change_feed_after_restart_and_with_forgotten_removals() {
        let dir = scratch("feed");
        let mut s = Store::load(&dir).unwrap();
        for u in ["a", "b"] {
            s.add(Kind::Download, format!("https://{u}"), Options::default());
        }
        s.save(&dir).unwrap();
        let before = s.changes_since(0).rev;
        let mut l = Store::load(&dir).unwrap();
        assert_eq!(l.rev, before, "revisions continue where they stopped");
        assert!(l.changes_since(before).jobs.is_empty(), "a client that is current stays current");
        l.add(Kind::Download, "https://c".into(), Options::default());
        assert!(l.changes_since(before).rev > before);
        let (old, now) = (before - 1, l.rev);
        assert!(l.changes_since(old).full || old == 0, "removals before the restart are unknown");
        // Removals past the cap are forgotten; a client that missed them starts over.
        let start = l.changes_since(0).rev;
        for _ in 0..MAX_GONE + 2 {
            l.add(Kind::Download, "https://x".into(), Options::default());
            l.changes_since(0);
            l.jobs.pop();
            l.changes_since(0);
        }
        assert!(l.changes_since(start).full && l.gone.len() == MAX_GONE && now >= before);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Run: `DL_BENCH_DIR=<folder> cargo test --release -p download-engine store_save_time -- --ignored --nocapture`
    #[test]
    #[ignore = "timing measurement, not a check"]
    fn store_save_time() {
        let dir = std::env::var_os("DL_BENCH_DIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("dl-store-bench-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for n in [1_000usize, 10_000] {
            let mut s = Store::load(&dir).unwrap();
            for i in 0..n {
                let j = s.add(Kind::Download, format!("https://example.com/watch?v=abcdefghijk{i}"), Options::default());
                j.state = State::Done;
                j.title = Some(format!("A typical video title number {i} with some words"));
                j.site = Some("example".into());
                j.progress = Some(1.0);
                j.formats = vec!["137".into(), "140".into()];
                j.results = vec![format!("content://com.android.externalstorage.documents/tree/primary%3ADownload/document/primary%3ADownload%2Fvideo{i}.mp4")];
                j.output = Some(Output {
                    stem: format!("A typical video title number {i} with some words [abcdefghijk]"),
                    ext: "mp4".into(),
                    folder: None,
                    parts: ["video", "audio"].iter().map(|r| Part { role: Role::Media, path: format!("/data/user/0/dev.download.app/files/engine/work/{i}/{r}.mp4"), ext: "mp4".into(), lang: None, starts: None }).collect(),
                    expected_media: None,
                    convert: None,
                cut: None,
                });
            }
            let median = |mut v: Vec<f64>| {
                v.sort_by(|a, b| a.total_cmp(b));
                v[v.len() / 2]
            };
            let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
            // A save after one job's progress moved, the common case while downloading.
            let save = median((0..21).map(|i| {
                s.jobs[n / 2].progress = Some(i as f32 / 21.0);
                let t = std::time::Instant::now();
                s.save(&dir).unwrap();
                ms(t)
            }).collect());
            let fold = median((0..11).map(|_| {
                let t = std::time::Instant::now();
                s.compact(&dir).unwrap();
                ms(t)
            }).collect());
            let load = median((0..11).map(|_| {
                let t = std::time::Instant::now();
                std::hint::black_box(Store::load(&dir).unwrap());
                ms(t)
            }).collect());
            let bytes = std::fs::metadata(dir.join("jobs.json")).unwrap().len();
            println!("{n} jobs: snapshot {} KB; save after one change {save:.3} ms; full snapshot {fold:.2} ms; load {load:.2} ms", bytes / 1000);
            let _ = std::fs::remove_file(dir.join("jobs.log"));
            std::fs::remove_file(dir.join("jobs.json")).unwrap();
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
