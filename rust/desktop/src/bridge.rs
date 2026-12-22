//! Everything between the shared engine and the window: where data lives, the single-instance
//! lock, desktop-only settings the engine does not own, the worker thread and file imports.
//! No GPUI here, so all of it is unit-testable without a display.

use stash_engine::finalize::unique_path;
use stash_engine::{Engine, State};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

fn env_path(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn home() -> PathBuf {
    env_path(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_else(|| PathBuf::from("."))
}

/// The app's own data folder (job store, work files, settings). Kept apart from the CLI's
/// `download` folder: the job store has no cross-process lock.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = env_path("STASH_DATA") {
        return dir;
    }
    #[cfg(target_os = "windows")]
    return env_path("APPDATA").unwrap_or_else(|| home().join("AppData").join("Roaming")).join("Stash");
    #[cfg(target_os = "macos")]
    return home().join("Library").join("Application Support").join("Stash");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    return env_path("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local").join("share")).join("stash");
}

/// Default output folder (`Downloads/stash` for new installs; keeps an existing `Downloads/Stash`).
/// Onboarding offers it first.
// shortcut: ignores a localised XDG_DOWNLOAD_DIR / Windows known folder; read user-dirs.dirs or SHGetKnownFolderPath if users ask.
pub fn default_out_dir() -> PathBuf {
    default_out_dir_in(&home(), cfg!(any(target_os = "macos", target_os = "windows")))
}

fn default_out_dir_in(home: &Path, case_insensitive: bool) -> PathBuf {
    let downloads = home.join("Downloads");
    if case_insensitive {
        if let Ok(entries) = std::fs::read_dir(&downloads) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str()
                    && name.eq_ignore_ascii_case("stash")
                {
                    return downloads.join(name);
                }
            }
        }
    } else if downloads.join("Stash").exists() {
        return downloads.join("Stash");
    }
    downloads.join("stash")
}

/// Holds the data folder for this process. A second window on the same store would clobber `jobs.json`.
pub fn lock_data_dir(data: &Path) -> Result<std::fs::File, String> {
    std::fs::create_dir_all(data).map_err(|e| format!("cannot create {}: {e}", data.display()))?;
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(data.join("stash.lock")).map_err(|e| format!("cannot open the lock file: {e}"))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => Err("stash is already open. Use the window that is running.".into()),
        Err(std::fs::TryLockError::Error(e)) => Err(format!("cannot lock {}: {e}", data.display())),
    }
}

/// Desktop-only settings: the engine keeps download options; the window keeps where files go and how
/// many download at once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub out_dir: PathBuf,
    pub workers: usize,
    /// "Less motion": every animation off. GPUI does not read the system setting yet.
    pub reduce_motion: bool,
    /// Onboarding has been finished (or skipped through); it shows once.
    pub onboarded: bool,
    /// Notify when a download finishes, and when one fails.
    pub notify_done: bool,
    pub notify_fail: bool,
    /// The four short sounds (UX-GUIDE 6).
    pub sounds: bool,
    /// The coffee card was answered; it shows once.
    pub coffee_answered: bool,
    /// How the Vault is ordered (`vault_ui::SORTS`), and whether folders lead.
    pub vault_sort: u8,
    pub folders_first: bool,
}

pub const MAX_WORKERS: usize = 6;

impl Default for Settings {
    fn default() -> Self {
        Settings { out_dir: default_out_dir(), workers: 3, reduce_motion: false, onboarded: false, notify_done: true, notify_fail: true, sounds: true, coffee_answered: false, vault_sort: 0, folders_first: true }
    }
}

impl Settings {
    fn file(data: &Path) -> PathBuf {
        data.join("desktop.json")
    }

    /// A missing or unreadable file gives the defaults; the problem is returned so the UI can say so.
    pub fn load(data: &Path) -> (Settings, Option<String>) {
        match std::fs::read(Self::file(data)) {
            Ok(b) => match serde_json::from_slice::<Settings>(&b) {
                Ok(mut s) => {
                    s.workers = s.workers.clamp(1, MAX_WORKERS);
                    (s, None)
                }
                Err(e) => (Settings::default(), Some(format!("desktop.json is unreadable ({e}); using defaults"))),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Settings::default(), None),
            Err(e) => (Settings::default(), Some(format!("cannot read desktop.json: {e}"))),
        }
    }

    pub fn save(&self, data: &Path) -> Result<(), String> {
        let tmp = data.join("desktop.json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, Self::file(data))).map_err(|e| format!("cannot save settings: {e}"))
    }
}

enum Msg {
    Kick,
    Quit,
}

/// `Engine::run_all` with a limit that follows the setting while it runs, so "Do it now" counts
/// against the number that really download at once.
fn drain(engine: &Engine, settings: &Mutex<Settings>, stopping: &AtomicBool, after: impl Fn(u64) + Sync) {
    let limit = || settings.lock().unwrap().workers;
    engine.set_slots(limit());
    std::thread::scope(|s| {
        for i in 0..MAX_WORKERS {
            let (limit, after) = (&limit, &after);
            s.spawn(move || {
                loop {
                    if i < limit()
                        && let Some(id) = engine.run_next()
                    {
                        after(id);
                        continue;
                    }
                    // A running playlist may still queue items, and the limit may be raised.
                    if stopping.load(Ordering::Relaxed) || !engine.has_work() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            });
        }
    });
}

/// One background thread that drains the queue and finalises each finished
/// download with ffmpeg, as the CLI does. It sleeps until kicked (submit, resume, retry).
pub struct Runner {
    tx: Sender<Msg>,
    thread: Mutex<Option<JoinHandle<()>>>,
    stopping: Arc<AtomicBool>,
}

fn finish(engine: &Engine, id: u64, settings: &Mutex<Settings>, ffmpeg: Option<&Path>) {
    if engine.jobs().iter().any(|j| j.id == id && j.state == State::Downloaded) {
        let out = settings.lock().unwrap().out_dir.clone();
        // finalize_local records success or the error on the job; the queue shows either.
        let _ = engine.finalize_local(id, &out, ffmpeg);
    }
}

impl Runner {
    pub fn start(engine: Arc<Engine>, settings: Arc<Mutex<Settings>>, ffmpeg: Option<PathBuf>) -> Runner {
        let (tx, rx) = channel();
        let stopping = Arc::new(AtomicBool::new(false));
        let stop = stopping.clone();
        let thread = std::thread::Builder::new()
            .name("stash-runner".into())
            .spawn(move || {
                loop {
                    // Downloads a previous run finished but did not finalise come first.
                    for j in engine.ready() {
                        finish(&engine, j.id, &settings, ffmpeg.as_deref());
                    }
                    drain(&engine, &settings, &stop, |id| finish(&engine, id, &settings, ffmpeg.as_deref()));
                    // Kicks that piled up during a run collapse into one; a Quit among them wins.
                    let Ok(first) = rx.recv() else { break };
                    if std::iter::once(first).chain(rx.try_iter()).any(|m| matches!(m, Msg::Quit)) {
                        break;
                    }
                }
            })
            .expect("cannot start the download thread");
        let _ = tx.send(Msg::Kick);
        Runner { tx, thread: Mutex::new(Some(thread)), stopping }
    }

    pub fn kick(&self) {
        let _ = self.tx.send(Msg::Kick);
    }

    /// Stop for app exit: running downloads resume next start, live recordings keep what they have.
    /// Waits up to `grace` for the thread; a finaliser still running then is redone at next start.
    pub fn quit(&self, engine: &Engine, grace: Duration) {
        self.stopping.store(true, Ordering::Relaxed);
        engine.stop_all();
        let _ = self.tx.send(Msg::Quit);
        let Some(t) = self.thread.lock().unwrap().take() else { return };
        let deadline = Instant::now() + grace;
        while !t.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        if t.is_finished() {
            let _ = t.join();
        }
    }
}

/// Copy a dropped file into the output folder, byte for byte, and record it in the history
/// (the desktop form of "share a file into Stash").
pub fn import_file(engine: &Engine, src: &Path, out_dir: &Path) -> Result<PathBuf, String> {
    let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
    let result = (|| {
        if !src.is_file() {
            return Err(format!("{name} is not a file"));
        }
        std::fs::create_dir_all(out_dir).map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
        let p = Path::new(&name);
        let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| name.clone());
        let dest = match p.extension() {
            Some(ext) => unique_path(out_dir, &stem, &ext.to_string_lossy()),
            // shortcut: unique_path always adds a dot; an extensionless file keeps its name unless taken, then gets " (n)".
            None => (0..).map(|n| out_dir.join(if n == 0 { name.clone() } else { format!("{name} ({n})") })).find(|d| !d.exists()).unwrap(),
        };
        std::fs::copy(src, &dest).map_err(|e| {
            let _ = std::fs::remove_file(&dest);
            format!("cannot copy {name}: {e}")
        })?;
        Ok(dest)
    })();
    match &result {
        Ok(dest) => engine.record_import(&name, vec![dest.to_string_lossy().into_owned()], None),
        Err(e) => engine.record_import(&name, vec![], Some(e.clone())),
    };
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("stash-desktop-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn settings_round_trip_and_bad_file_falls_back() {
        let d = temp("settings");
        assert_eq!(Settings::load(&d), (Settings::default(), None));
        let s = Settings { out_dir: d.join("out"), workers: 5, reduce_motion: true, onboarded: true, ..Settings::default() };
        s.save(&d).unwrap();
        assert_eq!(Settings::load(&d).0, s);
        std::fs::write(d.join("desktop.json"), br#"{"workers": 99}"#).unwrap();
        assert_eq!(Settings::load(&d).0.workers, MAX_WORKERS, "workers are clamped");
        std::fs::write(d.join("desktop.json"), b"{").unwrap();
        let (s, err) = Settings::load(&d);
        assert_eq!(s, Settings::default());
        assert!(err.unwrap().contains("unreadable"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn second_lock_on_the_same_folder_is_refused() {
        let d = temp("lock");
        let first = lock_data_dir(&d).unwrap();
        assert!(lock_data_dir(&d).unwrap_err().contains("already open"));
        drop(first);
        lock_data_dir(&d).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn import_copies_bytes_dedupes_names_and_records_history() {
        let d = temp("import");
        let engine = Engine::open(&d.join("data"), Default::default()).unwrap();
        let src = d.join("notes.pdf");
        std::fs::write(&src, b"%PDF-1.7 bytes").unwrap();
        let out = d.join("out");
        let a = import_file(&engine, &src, &out).unwrap();
        let b = import_file(&engine, &src, &out).unwrap();
        assert_eq!(a, out.join("notes.pdf"));
        assert_eq!(b, out.join("notes (1).pdf"));
        assert_eq!(std::fs::read(&b).unwrap(), b"%PDF-1.7 bytes");
        assert!(import_file(&engine, &d, &out).is_err(), "a folder is refused");
        let jobs = engine.jobs();
        assert_eq!(jobs.len(), 3);
        assert_eq!(jobs.iter().filter(|j| j.state == State::Done).count(), 2);
        assert!(jobs.iter().any(|j| j.state == State::Failed && j.error.as_deref().is_some_and(|e| e.contains("not a file"))));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn existing_stash_folder_is_kept() {
        let d = temp("default-out");
        let downloads = d.join("Downloads");
        std::fs::create_dir_all(&downloads).unwrap();
        assert_eq!(default_out_dir_in(&d, false), downloads.join("stash"));
        assert_eq!(default_out_dir_in(&d, true), downloads.join("stash"));
        let legacy = downloads.join("Stash");
        std::fs::create_dir_all(&legacy).unwrap();
        assert_eq!(default_out_dir_in(&d, false), legacy);
        assert_eq!(default_out_dir_in(&d, true), legacy);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn runner_quits_promptly_when_idle() {
        let d = temp("runner");
        let engine = Arc::new(Engine::open(&d, Default::default()).unwrap());
        let r = Runner::start(engine.clone(), Arc::new(Mutex::new(Settings::default())), None);
        r.kick();
        let t = Instant::now();
        r.quit(&engine, Duration::from_secs(5));
        assert!(t.elapsed() < Duration::from_secs(2));
        assert!(r.thread.lock().unwrap().is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
