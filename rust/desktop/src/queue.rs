//! The window's copy of the job list, kept current from the engine's change feed, and the pure
//! rules the Queue page draws from: groups, the spotlight pick, row text and row actions.

use download_engine::jobs::Changes;
use download_engine::{Job, Kind, Options, State};
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub struct Jobs {
    pub jobs: BTreeMap<u64, Job>,
    pub prefs: Options,
    pub rev: u64,
    /// Final size on disk of each saved job, read once when it is first seen saved. The engine's
    /// `bytes` is the last progress tick, not the merged file, so the label reads the files.
    pub sizes: HashMap<u64, u64>,
    loaded: bool,
}

/// Total size of a saved job's files; `None` when none of them can be read (moved or deleted).
pub fn saved_size(j: &Job) -> Option<u64> {
    let sizes: Vec<u64> = j.results.iter().filter_map(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len()).collect();
    (!sizes.is_empty()).then(|| sizes.iter().sum())
}

/// A job that reached an end state since the last feed: worth a notification.
pub struct Finished {
    /// Notifications for playlist items replace each other under the playlist's tag.
    pub tag: u64,
    pub title: String,
    pub error: Option<String>,
}

impl Jobs {
    /// Apply one delta from `Engine::changes_since`. Returns jobs that just finished or failed,
    /// never on the first (full) load.
    pub fn apply(&mut self, c: Changes) -> Vec<Finished> {
        let first = !self.loaded;
        self.loaded = true;
        self.rev = c.rev;
        self.prefs = c.prefs;
        if c.full {
            self.jobs.clear();
            self.sizes.clear();
        }
        for id in c.removed {
            self.jobs.remove(&id);
            self.sizes.remove(&id);
        }
        let mut done = Vec::new();
        for j in c.jobs {
            let was = self.jobs.get(&j.id).map(|o| o.state);
            // A short download can go from queued to done between two polls, so a job first seen
            // already finished still counts, unless this delta is a full reload.
            let ended = matches!(j.state, State::Done | State::Failed) && was != Some(j.state) && !c.full;
            if !first && ended && j.kind == Kind::Download {
                done.push(Finished { tag: j.parent.unwrap_or(j.id), title: title(&j), error: j.error.clone() });
            }
            if j.state == State::Done {
                if !self.sizes.contains_key(&j.id)
                    && let Some(n) = saved_size(&j)
                {
                    self.sizes.insert(j.id, n);
                }
            } else {
                self.sizes.remove(&j.id);
            }
            self.jobs.insert(j.id, j);
        }
        done
    }

    /// The playlist a job is an item of, while that playlist is still listed.
    fn playlist_of(&self, j: &Job) -> Option<u64> {
        j.parent.filter(|p| self.jobs.get(p).is_some_and(|p| p.kind == Kind::Playlist))
    }

    pub fn items(&self, id: u64) -> impl Iterator<Item = &Job> {
        self.jobs.values().filter(move |j| j.parent == Some(id))
    }

    /// The row for a job: itself, or a playlist summed up from its items.
    pub fn entry(&self, id: u64) -> Option<Entry> {
        let j = self.jobs.get(&id)?;
        if j.kind != Kind::Playlist {
            return Some(Entry { job: j.clone(), items: None });
        }
        playlist(j, &self.items(id).collect::<Vec<_>>())
    }

    /// Everything the Queue lists: a playlist is one entry and its items are not.
    pub fn entries(&self) -> Vec<Entry> {
        self.jobs.values().filter(|j| self.playlist_of(j).is_none()).filter_map(|j| self.entry(j.id)).collect()
    }

    /// The rows below the Spotlight's lead, in the order they are drawn.
    pub fn listing(&self, lead: Option<u64>) -> Vec<(Group, Entry)> {
        let mut v: Vec<(Group, Entry)> = self.entries().into_iter().filter(|e| Some(e.job.id) != lead).map(|e| (group(&e.job), e)).collect();
        v.sort_by_key(|(g, e)| {
            let j = &e.job;
            match g {
                Group::Done => (*g, false, u64::MAX - j.updated, u64::MAX - j.id),
                _ => (*g, !j.priority, u64::from(j.live), j.id),
            }
        });
        v
    }

    /// Final size on disk of an entry, when its files can be read.
    pub fn size(&self, e: &Entry) -> Option<u64> {
        match e.items {
            None => self.sizes.get(&e.job.id).copied(),
            Some(_) => self.items(e.job.id).filter_map(|j| self.sizes.get(&j.id)).copied().reduce(|a, b| a + b),
        }
    }

    /// The Queue tab's badge: everything not finished, a playlist counting once.
    pub fn badge(&self) -> usize {
        self.entries().iter().filter(|e| !matches!(e.job.state, State::Done | State::Canceled)).count()
    }
}

/// A playlist's items by outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Items {
    pub total: usize,
    pub saved: usize,
    pub failed: usize,
    pub running: usize,
}

#[derive(Clone)]
pub struct Entry {
    pub job: Job,
    pub items: Option<Items>,
}

// shortcut: the playlist's state is derived here from its items; take the engine's `items` and
// `state` fields when the contract lands.
fn playlist(p: &Job, kids: &[&Job]) -> Option<Entry> {
    if kids.is_empty() {
        return None;
    }
    let count = |s: State| kids.iter().filter(|k| k.state == s).count();
    let items = Items { total: kids.len(), saved: count(State::Done), failed: count(State::Failed), running: count(State::Running) + count(State::Downloaded) };
    let mut job = p.clone();
    job.state = if count(State::Running) > 0 {
        State::Running
    } else if count(State::Downloaded) > 0 {
        State::Downloaded
    } else if count(State::Queued) > 0 {
        State::Queued
    } else if items.failed > 0 {
        State::Failed
    } else if count(State::Paused) > 0 {
        State::Paused
    } else if items.saved == 0 {
        State::Canceled
    } else {
        State::Done
    };
    job.progress = Some((items.saved + items.failed) as f32 / items.total as f32);
    job.bytes = kids.iter().map(|k| k.bytes).sum();
    job.updated = kids.iter().map(|k| k.updated).max().unwrap_or(p.updated);
    job.priority = kids.iter().any(|k| k.priority);
    job.live = false;
    job.folder = kids[0].folder.clone();
    let count_suffix = format!(" ({} items)", items.total);
    job.title = p.title.as_ref().map(|t| t.strip_suffix(&count_suffix).unwrap_or(t).to_string());
    job.error = (job.state == State::Failed).then(|| {
        if items.saved == 0 {
            format!("None of the {} could be saved", items.total)
        } else {
            format!("{} of {} saved, {} failed", items.saved, items.total, items.failed)
        }
    });
    Some(Entry { job, items: Some(items) })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// Downloading now, under the Spotlight's lead.
    Lane,
    Now,
    NeedsYou,
    UpNext,
    Done,
}

pub fn group(j: &Job) -> Group {
    match j.state {
        State::Running | State::Downloaded => Group::Lane,
        State::Paused => Group::Now,
        State::Failed | State::Canceled => Group::NeedsYou,
        State::Queued => Group::UpNext,
        State::Done => Group::Done,
    }
}

pub fn title(j: &Job) -> String {
    j.title.clone().unwrap_or_else(|| j.url.clone())
}

pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1000.0 && u < UNITS.len() - 1 {
        v /= 1000.0;
        u += 1;
    }
    if u == 0 || v >= 100.0 { format!("{v:.0} {}", UNITS[u]) } else { format!("{v:.1} {}", UNITS[u]) }
}

pub fn percent(j: &Job) -> Option<u32> {
    j.progress.map(|p| (p.clamp(0.0, 1.0) * 100.0).round() as u32)
}

/// The folder a job saves into, by its own name; `base` is the Vault's base folder.
pub fn folder_name<'a>(j: &'a Job, base: &'a str) -> &'a str {
    j.folder.as_deref().and_then(|f| f.rsplit('/').next()).filter(|f| !f.is_empty()).unwrap_or(base)
}

pub fn ago(then: u64, now: u64) -> String {
    let m = now.saturating_sub(then) / 60;
    match m {
        0 => "just now".into(),
        1..60 => format!("{m} min ago"),
        60..1440 => format!("{} h ago", (m + 30) / 60),
        _ => format!("{} d ago", (m + 720) / 1440),
    }
}

fn subtitles_note(missing: &[String]) -> Option<String> {
    let name = |c: &String| match c.split(['-', '_']).next().unwrap_or(c) {
        "en" => "English".to_string(),
        "es" => "Spanish".into(),
        "fr" => "French".into(),
        "de" => "German".into(),
        "hi" => "Hindi".into(),
        "bn" => "Bengali".into(),
        "pt" => "Portuguese".into(),
        "ja" => "Japanese".into(),
        _ => c.clone(),
    };
    match missing {
        [] => None,
        [a] => Some(format!("Saved without {} captions", name(a))),
        [a, b] => Some(format!("Saved without {} and {} captions", name(a), name(b))),
        more => Some(format!("Saved without {} captions", more.len())),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Dim,
    Note,
    Bad,
}

/// The line under a row's title. `size` is the saved size on disk, `base` the Vault's base folder.
/// Downloads in progress are lanes, not rows, and say nothing here.
pub fn meta(e: &Entry, size: Option<u64>, base: &str, now: u64) -> (String, Tone) {
    let j = &e.job;
    let text = match j.state {
        State::Paused => match (e.items, percent(j)) {
            (Some(i), _) => format!("Paused · {}/{}", i.saved, i.total),
            (None, Some(p)) => format!("Paused · {p}%"),
            (None, None) => "Paused".into(),
        },
        State::Queued => match e.items {
            Some(i) => format!("Waiting, {} items", i.total),
            None if j.bytes > 0 => format!("Waiting · {}", bytes(j.bytes)),
            None => "Waiting".into(),
        },
        // shortcut: the engine's own words, one line; the error_code table replaces this.
        State::Failed => {
            let first = j.error.as_deref().and_then(|e| e.lines().next()).unwrap_or("Stopped");
            let short = if first.chars().count() > 80 { format!("{}…", first.chars().take(78).collect::<String>()) } else { first.to_string() };
            return (short, Tone::Bad);
        }
        State::Canceled => "Canceled".into(),
        State::Done => {
            if let Some(note) = subtitles_note(&j.missing_subtitles) {
                return (note, Tone::Note);
            }
            let mut t = match e.items {
                Some(i) => format!("{} saved · {}", i.saved, folder_name(j, base)),
                None => folder_name(j, base).to_string(),
            };
            // The size is the files on disk, never `bytes` (the last progress tick, before merging).
            if let Some(n) = size {
                t.push_str(&format!(" · {}", bytes(n)));
            }
            t.push_str(&format!(" · {}", ago(j.updated, now)));
            t
        }
        State::Running | State::Downloaded => String::new(),
    };
    (text, Tone::Dim)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Pause,
    Resume,
    Retry,
    Cancel,
    Remove,
    Open,
    Reveal,
}

impl Act {
    /// The engine `control` word, for actions that go to the engine.
    pub fn control(self) -> Option<&'static str> {
        match self {
            Act::Pause => Some("pause"),
            Act::Resume => Some("resume"),
            Act::Retry => Some("retry"),
            Act::Cancel => Some("cancel"),
            Act::Remove => Some("remove"),
            Act::Open | Act::Reveal => None,
        }
    }
}

/// Moves `Engine::control` accepts in each state (the tests pin the words against the engine):
/// the right-click menu lists them.
pub fn actions(j: &Job) -> &'static [Act] {
    match j.state {
        State::Running | State::Queued => &[Act::Pause, Act::Cancel],
        State::Paused => &[Act::Resume, Act::Cancel],
        State::Failed | State::Canceled => &[Act::Retry, Act::Remove],
        State::Done if !j.results.is_empty() => &[Act::Open, Act::Reveal, Act::Remove],
        State::Done => &[Act::Remove],
        State::Downloaded => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use download_engine::Engine;

    fn job(id: u64, state: State) -> Job {
        let mut j: Job = serde_json::from_value(serde_json::json!({
            "id": id, "kind": "download", "url": format!("https://example.com/{id}"), "options": {}, "state": "queued",
            "title": null, "site": "example", "folder": null, "index": null, "parent": null, "created": 0, "updated": id,
            "progress": null, "bytes": 0, "error": null, "attempts": 0, "formats": [], "output": null, "results": []
        }))
        .unwrap();
        j.state = state;
        j
    }

    #[test]
    fn every_state_has_a_group_and_engine_accepted_actions() {
        let dir = std::env::temp_dir().join(format!("stash-queue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let all = [State::Queued, State::Running, State::Paused, State::Downloaded, State::Done, State::Failed, State::Canceled];
        for s in all {
            let j = job(1, s);
            for a in actions(&j) {
                let Some(word) = a.control() else { continue };
                if s == State::Running {
                    continue; // needs a live worker; pause/cancel of running jobs is covered by the engine's tests
                }
                // Each offered action must be one the engine accepts from that state.
                let e = Engine::open(&dir, Default::default()).unwrap();
                e.submit("https://example.com/x", &Default::default()).unwrap();
                let id = e.jobs()[0].id;
                drive(&e, id, s);
                assert_eq!(e.control(id, word), Ok(()), "{word} from {s:?}");
                drop(e);
                std::fs::remove_dir_all(&dir).unwrap();
            }
        }
    }

    #[test]
    fn a_playlist_is_one_entry_summed_from_its_items() {
        let mut m = Jobs::default();
        let mut p = job(1, State::Done);
        p.kind = Kind::Playlist;
        p.title = Some("Road trip (3 items)".into());
        let mut kids = vec![job(2, State::Done), job(3, State::Running), job(4, State::Queued)];
        for k in &mut kids {
            k.parent = Some(1);
            k.folder = Some("YouTube/Road trip".into());
        }
        for j in [p].into_iter().chain(kids).chain([job(5, State::Paused)]) {
            m.jobs.insert(j.id, j);
        }
        assert_eq!(m.entries().iter().map(|e| e.job.id).collect::<Vec<_>>(), vec![1, 5]);
        let e = m.entry(1).unwrap();
        assert_eq!((e.job.state, e.items), (State::Running, Some(Items { total: 3, saved: 1, failed: 0, running: 1 })));
        assert_eq!(e.job.title.as_deref(), Some("Road trip"));
        assert_eq!(m.badge(), 2, "the playlist counts once");
        m.jobs.get_mut(&3).unwrap().state = State::Failed;
        m.jobs.get_mut(&4).unwrap().state = State::Done;
        let e = m.entry(1).unwrap();
        assert_eq!(group(&e.job), Group::NeedsYou, "any failed item needs you");
        assert_eq!(e.job.error.as_deref(), Some("2 of 3 saved, 1 failed"));
        m.jobs.retain(|id, _| *id == 1);
        assert!(m.entries().is_empty(), "a playlist with no items left is not listed");
    }

    #[test]
    fn rows_are_grouped_and_ordered() {
        let mut m = Jobs::default();
        let mut urgent = job(6, State::Queued);
        urgent.priority = true;
        for j in [job(1, State::Done), job(2, State::Done), job(3, State::Queued), job(4, State::Running), job(5, State::Failed), urgent, job(7, State::Running)] {
            m.jobs.insert(j.id, j);
        }
        let got: Vec<(Group, u64)> = m.listing(Some(4)).iter().map(|(g, e)| (*g, e.job.id)).collect();
        use Group::*;
        assert_eq!(got, vec![(Lane, 7), (NeedsYou, 5), (UpNext, 6), (UpNext, 3), (Done, 2), (Done, 1)]);
    }

    /// Put a fresh queued job into `s` using only public engine calls.
    fn drive(e: &Engine, id: u64, s: State) {
        match s {
            State::Queued => {}
            State::Paused => e.control(id, "pause").unwrap(),
            State::Canceled => e.control(id, "cancel").unwrap(),
            State::Failed | State::Done | State::Downloaded => {
                // finalized() is the public way to end a job; Downloaded has no actions.
                e.finalized(id, vec!["/tmp/x.mp4".into()], (s == State::Failed).then(|| "boom".into()));
            }
            State::Running => unreachable!(),
        }
    }

    #[test]
    fn feed_tracks_changes_and_reports_endings_once() {
        let mut m = Jobs::default();
        let full = |jobs: Vec<Job>, rev| Changes { rev, full: true, jobs, removed: vec![], prefs: Options::default() };
        assert!(m.apply(full(vec![job(1, State::Done), job(2, State::Running)], 5)).is_empty(), "no alerts for history on first load");
        let mut j2 = job(2, State::Done);
        j2.title = Some("Clip".into());
        let ended = m.apply(Changes { rev: 6, full: false, jobs: vec![j2.clone()], removed: vec![1], prefs: Options::default() });
        assert_eq!(ended.len(), 1);
        assert_eq!((ended[0].tag, ended[0].title.as_str()), (2, "Clip"));
        assert!(m.apply(Changes { rev: 7, full: false, jobs: vec![j2], removed: vec![], prefs: Options::default() }).is_empty(), "unchanged state is not a new ending");
        assert_eq!(m.jobs.keys().copied().collect::<Vec<_>>(), vec![2]);
        assert_eq!(m.rev, 7);
        m.apply(full(vec![job(9, State::Queued)], 8));
        assert_eq!(m.jobs.keys().copied().collect::<Vec<_>>(), vec![9], "a full delta replaces the list");
        let quick = m.apply(Changes { rev: 9, full: false, jobs: vec![job(10, State::Done)], removed: vec![], prefs: Options::default() });
        assert_eq!(quick.len(), 1, "a job first seen already done still alerts");
        assert!(m.apply(full(vec![job(11, State::Done)], 10)).is_empty(), "a reload never alerts");
    }

    #[test]
    fn row_text() {
        assert_eq!(bytes(999), "999 B");
        assert_eq!(bytes(47_300_000), "47.3 MB");
        assert_eq!(bytes(210_000_000), "210 MB");
        assert_eq!((ago(100, 130), ago(0, 90 * 60), ago(0, 3 * 86_400)), ("just now".into(), "2 h ago".into(), "3 d ago".into()));
        let row = |j: Job, size| meta(&Entry { job: j, items: None }, size, "Stash", 7200);
        let mut j = job(1, State::Paused);
        j.progress = Some(0.432);
        assert_eq!(row(j.clone(), None), ("Paused · 43%".into(), Tone::Dim));
        j.state = State::Done;
        j.updated = 0;
        j.folder = Some("Web/YouTube".into());
        assert_eq!(row(j.clone(), Some(47_300_000)).0, "YouTube · 47.3 MB · 2 h ago");
        j.folder = None;
        assert_eq!(row(j.clone(), None).0, "Stash · 2 h ago", "no size when the files are gone");
        j.missing_subtitles = vec!["en".into()];
        assert_eq!(row(j.clone(), None), ("Saved without English captions".into(), Tone::Note));
        j.state = State::Failed;
        j.error = Some("This video is private".into());
        assert_eq!(row(j, None), ("This video is private".into(), Tone::Bad));
    }

    #[test]
    fn saved_size_reads_the_files_on_disk_once() {
        let d = std::env::temp_dir().join(format!("stash-size-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (a, b) = (d.join("a.mp4"), d.join("a.en.vtt"));
        std::fs::write(&a, vec![0u8; 1500]).unwrap();
        std::fs::write(&b, vec![0u8; 500]).unwrap();
        let mut j = job(4, State::Done);
        j.bytes = 9; // a stale progress tick must not leak into the label
        j.results = vec![a.to_string_lossy().into(), b.to_string_lossy().into(), d.join("gone").to_string_lossy().into()];
        let mut m = Jobs::default();
        m.apply(Changes { rev: 1, full: true, jobs: vec![j.clone()], removed: vec![], prefs: Options::default() });
        assert_eq!(m.sizes.get(&4), Some(&2000));
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(saved_size(&j), None);
        m.apply(Changes { rev: 2, full: false, jobs: vec![], removed: vec![4], prefs: Options::default() });
        assert!(m.sizes.is_empty());
    }
}
