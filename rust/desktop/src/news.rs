//! What stash says when downloads end (UX-GUIDE 2 and 6): one message for what finished close
//! together, and at most one quiet sound. No GPUI here, so it is tested without a window.

use std::path::Path;
use std::time::{Duration, Instant};

/// Endings this close together are told as one.
pub const GATHER: Duration = Duration::from_millis(300);
/// The hush after a finishing sound.
pub const QUIET: Duration = Duration::from_secs(4);

/// A download or playlist that just ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finished {
    pub id: u64,
    pub title: String,
    /// The folder it saved into, by name; the caller fills the base folder's name in.
    pub folder: Option<String>,
    /// How many of a playlist's items were saved.
    pub saved: Option<usize>,
    /// Why it needs the person, in the words of its row; `None` when it was saved.
    pub trouble: Option<String>,
}

/// In order of weight: the heaviest of what gathered is the one played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sound {
    /// A tab passed while dragging along the rail.
    Tick,
    /// A press.
    Tap,
    Stash,
    Done,
    AllDone,
    Fail,
}

impl Sound {
    fn file(self) -> (&'static str, &'static [u8]) {
        match self {
            Sound::Tick => ("tick.wav", include_bytes!("../../../web/app/assets/sounds/tick.wav")),
            Sound::Tap => ("tap.wav", include_bytes!("../../../web/app/assets/sounds/tap.wav")),
            Sound::Stash => ("stash.wav", include_bytes!("../../../web/app/assets/sounds/stash.wav")),
            Sound::Done => ("done.wav", include_bytes!("../../../web/app/assets/sounds/done.wav")),
            Sound::AllDone => ("all-done.wav", include_bytes!("../../../web/app/assets/sounds/all-done.wav")),
            Sound::Fail => ("fail.wav", include_bytes!("../../../web/app/assets/sounds/fail.wav")),
        }
    }

    fn length(self) -> Duration {
        Duration::from_millis(match self {
            Sound::Tick => 45,
            Sound::Tap => 60,
            Sound::Stash => 140,
            Sound::Done => 260,
            Sound::AllDone => 360,
            Sound::Fail => 280,
        })
    }
}

/// A system notification. A tag that ends in a number is the download a click opens; without one it
/// opens the Queue.
#[derive(Debug, PartialEq)]
pub struct Message {
    pub tag: String,
    pub title: String,
    pub body: String,
    pub failed: bool,
}

fn words(batch: &[Finished]) -> Vec<Message> {
    let (failed, saved): (Vec<&Finished>, Vec<&Finished>) = batch.iter().partition(|f| f.trouble.is_some());
    let one = |f: &Finished, body: String| Message { tag: format!("stash-{}", f.id), title: f.title.clone(), body, failed: f.trouble.is_some() };
    let mut out = Vec::new();
    match saved[..] {
        [] => {}
        [f] => {
            let folder = f.folder.as_deref().unwrap_or_default();
            out.push(one(f, f.saved.map_or_else(|| format!("Saved to {folder}"), |n| format!("{n} saved to {folder}"))));
        }
        [first, ..] => out.push(Message {
            tag: format!("stash-saved-{}", first.id),
            title: format!("{} saved", saved.len()),
            body: format!("{} and {} more", first.title, saved.len() - 1),
            failed: false,
        }),
    }
    match failed[..] {
        [] => {}
        [f] => out.push(one(f, f.trouble.clone().unwrap_or_default())),
        _ => out.push(Message { tag: "stash-failed".into(), title: format!("{} need you", failed.len()), body: String::new(), failed: true }),
    }
    out
}

#[derive(Default)]
pub struct News {
    batch: Vec<Finished>,
    since: Option<Instant>,
    /// Until when finishing sounds are dropped; "all done" is owed and plays afterwards.
    quiet: Option<Instant>,
    owed: bool,
    /// When the sound now playing ends.
    playing: Option<Instant>,
    /// Endings since the queue was last idle, for "the last of two or more".
    run: usize,
}

impl News {
    pub fn add(&mut self, done: Vec<Finished>, now: Instant) {
        if !done.is_empty() {
            self.since.get_or_insert(now);
            self.batch.extend(done);
        }
    }

    /// The queue has nothing running or waiting and nothing left to tell.
    pub fn idle(&mut self) {
        if self.since.is_none() {
            self.run = 0;
        }
    }

    /// When [`News::tick`] next has something to do.
    pub fn due(&self) -> Option<Instant> {
        let at = [self.since.map(|t| t + GATHER), self.quiet.filter(|_| self.owed)].into_iter().flatten().min()?;
        // Never two sounds at once: wait for the one playing.
        Some(self.playing.map_or(at, |p| at.max(p)))
    }

    /// `busy`: something is still running or waiting.
    pub fn tick(&mut self, now: Instant, busy: bool) -> (Vec<Message>, Option<Sound>) {
        let mut out = (Vec::new(), None);
        if self.due().is_none_or(|at| now < at) {
            return out;
        }
        if let Some(since) = self.since.filter(|&t| now >= t + GATHER) {
            self.since = None;
            let batch = std::mem::take(&mut self.batch);
            self.run += batch.len();
            let sound = if batch.iter().any(|f| f.trouble.is_some()) {
                Sound::Fail
            } else if !busy && self.run >= 2 {
                Sound::AllDone
            } else {
                Sound::Done
            };
            if !busy {
                self.run = 0;
            }
            out.0 = words(&batch);
            if self.quiet.is_some_and(|q| since < q) {
                self.owed |= sound == Sound::AllDone;
            } else {
                out.1 = Some(self.play(sound, now));
                self.quiet = Some(now + QUIET);
                self.owed = false;
            }
        }
        if self.owed && self.quiet.is_some_and(|q| now >= q) && out.1.is_none() {
            self.owed = false;
            if !busy {
                out.1 = Some(self.play(Sound::AllDone, now));
                self.quiet = Some(now + QUIET);
            }
        }
        out
    }

    /// The person pressed stash and a link was taken: at once, unless a sound is playing.
    pub fn stash(&mut self, now: Instant) -> Option<Sound> {
        self.playing.is_none_or(|p| now >= p).then(|| self.play(Sound::Stash, now))
    }

    fn play(&mut self, s: Sound, now: Instant) -> Sound {
        self.playing = Some(now + s.length());
        s
    }
}

/// Where the sound files are kept, while sounds are on.
static CLICKS: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

pub fn clicks(data: Option<std::path::PathBuf>) {
    *CLICKS.lock().unwrap() = data;
}

/// A tap or tick: at once, beside whatever else plays.
pub fn click(sound: Sound) {
    if let Some(data) = &*CLICKS.lock().unwrap() {
        play(sound, data);
    }
}

#[cfg(target_os = "macos")]
const PLAYERS: &[&str] = &["afplay"];
#[cfg(not(any(target_os = "macos", windows)))]
const PLAYERS: &[&str] = &["pw-play", "paplay", "aplay"];

/// Hands the sound to the system's player at its own level. No player or no audio device is silence.
pub fn play(sound: Sound, data: &Path) {
    let (name, bytes) = sound.file();
    let dir = data.join("sounds");
    std::thread::spawn(move || {
        let path = dir.join(name);
        if std::fs::metadata(&path).map_or(true, |m| m.len() != bytes.len() as u64) && (std::fs::create_dir_all(&dir).is_err() || std::fs::write(&path, bytes).is_err()) {
            return;
        }
        run(&path);
    });
}

#[cfg(not(windows))]
fn run(path: &Path) {
    use std::process::{Command, Stdio};
    for player in PLAYERS {
        if Command::new(player).arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) {
            break;
        }
    }
}

#[cfg(windows)]
fn run(path: &Path) {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(name: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
    }
    const FILENAME_NO_DEFAULT: u32 = 0x2_0000 | 0x2;
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: `name` is a NUL-terminated wide string that outlives this call, which returns when the sound ends.
    unsafe { PlaySoundW(name.as_ptr(), std::ptr::null_mut(), FILENAME_NO_DEFAULT) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(id: u64) -> Finished {
        Finished { id, title: format!("v{id}"), folder: Some("YouTube".into()), ..Default::default() }
    }

    fn failed(id: u64) -> Finished {
        Finished { trouble: Some("No connection".into()), ..saved(id) }
    }

    #[test]
    fn what_finishes_together_is_told_once() {
        let (t, mut n) = (Instant::now(), News::default());
        n.add(vec![saved(1)], t);
        n.add(vec![saved(2), saved(3)], t + Duration::from_millis(100));
        assert_eq!(n.tick(t + Duration::from_millis(200), true).1, None, "still gathering");
        let (m, s) = n.tick(t + GATHER, true);
        assert_eq!(s, Some(Sound::Done));
        assert_eq!((m[0].title.as_str(), m[0].body.as_str()), ("3 saved", "v1 and 2 more"));
        assert_eq!(n.due(), None);
    }

    #[test]
    fn one_message_each_and_failure_is_the_sound() {
        let (t, mut n) = (Instant::now(), News::default());
        n.add(vec![saved(1), failed(2)], t);
        let (m, s) = n.tick(t + GATHER, false);
        assert_eq!(s, Some(Sound::Fail));
        assert_eq!((m[0].body.as_str(), m[1].body.as_str()), ("Saved to YouTube", "No connection"));
        n.add(vec![failed(3), failed(4)], t + QUIET * 2);
        assert_eq!(n.tick(t + QUIET * 2 + GATHER, false).0[0].title, "2 need you");
        n.add(vec![Finished { saved: Some(40), title: "Road trip".into(), folder: Some("Road trip".into()), ..saved(5) }], t + QUIET * 4);
        assert_eq!(n.tick(t + QUIET * 4 + GATHER, false).0[0].body, "40 saved to Road trip");
    }

    #[test]
    fn the_hush_drops_all_but_all_done() {
        let (t, mut n) = (Instant::now(), News::default());
        let s = Duration::from_secs(1);
        n.add(vec![saved(1)], t);
        assert_eq!(n.tick(t + GATHER, true).1, Some(Sound::Done));
        n.add(vec![failed(2)], t + s);
        let (m, sound) = n.tick(t + s + GATHER, true);
        assert_eq!((m.len(), sound), (1, None), "the message shows, the sound is dropped");
        n.add(vec![saved(3)], t + s * 2);
        assert_eq!(n.tick(t + s * 2 + GATHER, false).1, None);
        let after = n.due().unwrap();
        assert_eq!(after, t + GATHER + QUIET, "all done waits for the hush to end");
        assert_eq!(n.tick(after, false).1, Some(Sound::AllDone));
    }

    #[test]
    fn a_single_download_is_done_not_all_done_and_stash_never_overlaps() {
        let (t, mut n) = (Instant::now(), News::default());
        assert_eq!(n.stash(t), Some(Sound::Stash));
        assert_eq!(n.stash(t + Duration::from_millis(50)), None);
        n.add(vec![saved(1)], t);
        assert_eq!(n.tick(t + GATHER, false).1, Some(Sound::Done));
        n.idle();
        n.add(vec![saved(2)], t + QUIET * 2);
        assert_eq!(n.tick(t + QUIET * 2 + GATHER, false).1, Some(Sound::Done), "a new run starts after idle");
    }
}
