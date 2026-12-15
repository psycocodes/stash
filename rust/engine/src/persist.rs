//! Values worth keeping between runs: anonymous session tokens that sites hand to every visitor
//! (YouTube visitor data, SoundCloud's public client id). Fetching them again costs a page load at
//! the start of every run. Stored in `<data>/session-cache.json`; nothing is written until
//! [`init`] names the data folder, and a missing or unreadable file only means a cold start.

use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static FILE: OnceLock<PathBuf> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

pub fn init(dir: &std::path::Path) {
    let _ = FILE.set(dir.join("session-cache.json"));
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn load(path: &PathBuf) -> Map<String, Value> {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// `key`'s value if it was stored less than `ttl` ago.
pub fn get(key: &str, ttl: Duration) -> Option<String> {
    let path = FILE.get()?;
    let _g = LOCK.lock().unwrap();
    let e = load(path).remove(key)?;
    let age = now().saturating_sub(e["at"].as_u64()?);
    (age < ttl.as_secs()).then(|| e["value"].as_str().map(str::to_string)).flatten()
}

pub fn put(key: &str, value: &str) {
    let Some(path) = FILE.get() else { return };
    let _g = LOCK.lock().unwrap();
    let mut m = load(path);
    m.insert(key.into(), json!({ "at": now(), "value": value }));
    // Write and rename, so a concurrent run never reads half a file.
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    if std::fs::write(&tmp, Value::Object(m).to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trip_and_expiry() {
        let dir = std::env::temp_dir().join(format!("persist-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        super::init(&dir);
        super::put("k", "v1");
        assert_eq!(super::get("k", std::time::Duration::from_secs(60)).as_deref(), Some("v1"));
        assert_eq!(super::get("k", std::time::Duration::ZERO), None);
        assert_eq!(super::get("missing", std::time::Duration::from_secs(60)), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
