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

    /// Items of a playlist, as (finished, total).
    pub fn children(&self, parent: u64) -> (usize, usize) {
        let kids = self.jobs.values().filter(|j| j.parent == Some(parent));
        kids.fold((0, 0), |(d, t), j| (d + (j.state == State::Done) as usize, t + 1))
    }

    /// Jobs that need the user: shown as the Queue badge.
    pub fn needs_you(&self) -> usize {
        self.jobs.values().filter(|j| group(j) == Some(Group::NeedsYou)).count()
    }

    /// The spotlight card. Open decision (see docs/DESKTOP-SCREENS.md): the newest running job,
    /// else the newest one being finalised.
    pub fn spotlight(&self) -> Option<&Job> {
        let newest = |s: State| self.jobs.values().rev().find(|j| j.kind != Kind::Playlist && j.state == s);
        newest(State::Running).or_else(|| newest(State::Downloaded))
    }

    /// Rows of one group, newest first for Done, oldest first otherwise (queue order).
    pub fn rows(&self, g: Group) -> Vec<&Job> {
        let mut v: Vec<&Job> = self.jobs.values().filter(|j| group(j) == Some(g)).collect();
        if g == Group::Done {
            v.sort_by_key(|j| std::cmp::Reverse((j.updated, j.id)));
        }
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Now,
    NeedsYou,
    UpNext,
    Done,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::Now, Group::NeedsYou, Group::UpNext, Group::Done];
    pub fn label(self) -> &'static str {
        match self {
            Group::Now => "Now",
            Group::NeedsYou => "Needs you",
            Group::UpNext => "Up next",
            Group::Done => "Done",
        }
    }
}

/// Playlist parents are not rows: their items are.
pub fn group(j: &Job) -> Option<Group> {
    if j.kind == Kind::Playlist {
        return None;
    }
    Some(match j.state {
        State::Running | State::Downloaded => Group::Now,
        State::Failed | State::Paused => Group::NeedsYou,
        State::Queued => Group::UpNext,
        State::Done | State::Canceled => Group::Done,
    })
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

/// The line under a row's title. `failed` tells the UI to draw it in red.
/// `size` is the saved file size from [`Jobs::sizes`], shown on finished rows.
pub fn meta(j: &Job, size: Option<u64>) -> (String, bool) {
    let site = j.site.clone().unwrap_or_else(|| if j.kind == Kind::Import { "Imported".into() } else { "Link".into() });
    let text = match j.state {
        State::Running => match percent(j) {
            Some(p) => format!("{site} · {p}% · {}", bytes(j.bytes)),
            // Live recordings and streams of unknown size both land here; the engine does not say which.
            None if j.bytes > 0 => format!("{site} · {} so far", bytes(j.bytes)),
            None => format!("{site} · Starting"),
        },
        State::Downloaded => format!("{site} · Finishing"),
        State::Queued => format!("{site} · Waiting"),
        State::Paused => match percent(j) {
            Some(p) => format!("Paused at {p}%"),
            None => "Paused".into(),
        },
        State::Failed => return (j.error.clone().unwrap_or_else(|| "Failed".into()), true),
        State::Canceled => "Canceled".into(),
        // The size is the files on disk, never `bytes` (the last progress tick, before merging).
        State::Done => {
            let mut t = format!("{site} · Saved");
            if let Some(n) = size {
                t.push_str(&format!(" · {}", bytes(n)));
            }
            if !j.missing_subtitles.is_empty() {
                t.push_str(&format!(" · no subtitles for {}", j.missing_subtitles.join(", ")));
            }
            t
        }
    };
    (text, false)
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
    pub fn label(self) -> &'static str {
        match self {
            Act::Pause => "Pause",
            Act::Resume => "Resume",
            Act::Retry => "Retry",
            Act::Cancel => "Cancel",
            Act::Remove => "Remove",
            Act::Open => "Open",
            Act::Reveal => "Show",
        }
    }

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

/// Buttons a row offers; each is a move `Engine::control` accepts in that state.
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
            assert!(group(&j).is_some(), "{s:?}");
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
        let mut p = job(2, State::Done);
        p.kind = Kind::Playlist;
        assert_eq!(group(&p), None);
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
    fn spotlight_prefers_newest_running_and_skips_playlists() {
        let mut m = Jobs::default();
        let mut pl = job(10, State::Running);
        pl.kind = Kind::Playlist;
        for j in [job(1, State::Running), job(2, State::Running), job(3, State::Downloaded), pl] {
            m.jobs.insert(j.id, j);
        }
        assert_eq!(m.spotlight().map(|j| j.id), Some(2));
        m.jobs.retain(|id, _| *id == 3);
        assert_eq!(m.spotlight().map(|j| j.id), Some(3));
    }

    #[test]
    fn row_text() {
        assert_eq!(bytes(999), "999 B");
        assert_eq!(bytes(47_300_000), "47.3 MB");
        assert_eq!(bytes(210_000_000), "210 MB");
        let mut j = job(1, State::Running);
        j.progress = Some(0.321);
        j.bytes = 3_200_000;
        assert_eq!(meta(&j, None), ("example · 32% · 3.2 MB".into(), false));
        j.progress = None;
        assert_eq!(meta(&j, None).0, "example · 3.2 MB so far");
        j.state = State::Done;
        assert_eq!(meta(&j, Some(47_300_000)).0, "example · Saved · 47.3 MB");
        assert_eq!(meta(&j, None).0, "example · Saved", "no size when the files are gone");
        j.state = State::Failed;
        j.error = Some("This video is private".into());
        assert_eq!(meta(&j, None), ("This video is private".into(), true));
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
