//! Queue controls across processes.
//!
//! One process owns a data folder at a time (`download serve`, or a `download get`/`run` still
//! running): the job store and the running downloads' cancel flags live in it. A second process that
//! is asked to pause, resume, retry, cancel or remove jobs cannot open the store, so it leaves a
//! request in `<data>/control/` and waits for the owner's answer.
//!
//!   client  writes  .<name>.tmp            then renames it to  <name>.req      (atomic)
//!   owner   renames <name>.req   to  <name>.claimed                             (exactly one side wins)
//!   owner   writes  .<name>.reply.tmp       then renames it to  <name>.reply    (atomic)
//!   client  reads and removes <name>.reply
//!
//! If the owner never claims a request, the client takes it back by removing `<name>.req`: when that
//! succeeds, the owner has not seen it and never will. A request is a verb and job numbers, nothing
//! else; both sides check it. Files that do not match the naming pattern, are not plain files, or are
//! larger than `MAX_FILE` are ignored.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

pub const VERBS: [&str; 6] = ["pause", "resume", "retry", "cancel", "remove", "now"];
/// Job numbers in one request.
pub const MAX_IDS: usize = 1000;
const MAX_FILE: u64 = 64 * 1024;
/// Requests handled per poll, so a flood cannot stall the owner's other work.
const PER_POLL: usize = 16;
/// Left-over files older than this are removed by the owner.
const STALE: Duration = Duration::from_secs(60);

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub v: u32,
    pub action: String,
    #[serde(default)]
    pub ids: Vec<u64>,
    #[serde(default)]
    pub all: bool,
}

impl Request {
    pub fn check(&self) -> Result<(), String> {
        if self.v != 1 {
            return Err(format!("unknown request version {}", self.v));
        }
        if !VERBS.contains(&self.action.as_str()) {
            return Err(format!("unknown action \"{}\"", crate::style::fit(&self.action, 24)));
        }
        if self.all == !self.ids.is_empty() {
            return Err("give job numbers or `all`, not both or neither".into());
        }
        if self.ids.len() > MAX_IDS {
            return Err(format!("at most {MAX_IDS} job numbers at once"));
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Outcome {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Reply {
    /// `serve` or `run`: what the owning process is doing.
    pub owner: String,
    #[serde(default)]
    pub results: Vec<Outcome>,
    /// Set when the whole request was refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn dir(data: &Path) -> PathBuf {
    data.join("control")
}

fn make_dir(data: &Path) -> Result<PathBuf, String> {
    let d = dir(data);
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(&d).map_err(|e| format!("cannot create {}: {e}", d.display()))?;
    Ok(d)
}

/// `<20 digits>-<pid>-<8 hex>`: the stem of a request's files.
fn valid_stem(s: &str) -> bool {
    let mut p = s.split('-');
    let (Some(t), Some(pid), Some(r), None) = (p.next(), p.next(), p.next(), p.next()) else { return false };
    t.len() == 20 && t.bytes().all(|b| b.is_ascii_digit())
        && (1..=10).contains(&pid.len()) && pid.bytes().all(|b| b.is_ascii_digit())
        && r.len() == 8 && r.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Write `bytes` to `dir/final_name` through a temporary file and a rename.
fn put(dir: &Path, final_name: &str, bytes: &[u8]) -> Result<(), String> {
    let tmp = dir.join(format!(".{final_name}.tmp"));
    let mut o = std::fs::File::options();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&tmp).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    let res = f.write_all(bytes).and_then(|_| f.sync_all()).and_then(|_| std::fs::rename(&tmp, dir.join(final_name)));
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("cannot write {}: {e}", dir.join(final_name).display()));
    }
    Ok(())
}

/// Read a small plain file; `None` for anything else (a link, a folder, too big, gone).
fn take_small(path: &Path) -> Option<Vec<u8>> {
    let m = std::fs::symlink_metadata(path).ok()?;
    if !m.file_type().is_file() || m.len() > MAX_FILE {
        return None;
    }
    let mut b = Vec::new();
    std::fs::File::open(path).ok()?.take(MAX_FILE + 1).read_to_end(&mut b).ok()?;
    (b.len() as u64 <= MAX_FILE).then_some(b)
}

fn stem() -> String {
    let t = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let mut r = [0u8; 4];
    let _ = aws_lc_rs::rand::fill(&mut r);
    format!("{:020}-{}-{}", t % 10u128.pow(20), std::process::id(), r.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// How a request sent to another process ended.
pub enum Sent {
    Answered(Reply),
    /// The owner went away before seeing the request; the caller now holds the lock and acts itself.
    Yours(std::fs::File),
    /// Nobody claimed it in time; it was taken back.
    NoAnswer,
}

/// Leave `req` for the owner of `data` and wait up to `wait` for its answer. `try_lock` is polled so
/// that, if the owner exits first, the request is taken back and the caller does the work itself.
pub fn send(data: &Path, req: &Request, wait: Duration, try_lock: impl Fn() -> Option<std::fs::File>) -> Result<Sent, String> {
    req.check()?;
    let d = make_dir(data)?;
    let s = stem();
    let (req_file, reply_file) = (d.join(format!("{s}.req")), d.join(format!("{s}.reply")));
    put(&d, &format!("{s}.req"), &serde_json::to_vec(req).map_err(|e| e.to_string())?)?;
    let start = Instant::now();
    let mut deadline = start + wait;
    loop {
        if let Some(b) = take_small(&reply_file) {
            let _ = std::fs::remove_file(&reply_file);
            return serde_json::from_slice(&b).map(Sent::Answered).map_err(|e| format!("unreadable answer from the other process: {e}"));
        }
        if let Some(lock) = try_lock() {
            // The owner is gone. Take the request back if it never saw it; if it did, its answer is
            // written before it lets go of the lock.
            return match std::fs::remove_file(&req_file) {
                Ok(()) => Ok(Sent::Yours(lock)),
                Err(_) => match take_small(&reply_file) {
                    Some(b) => {
                        let _ = std::fs::remove_file(&reply_file);
                        serde_json::from_slice(&b).map(Sent::Answered).map_err(|e| format!("unreadable answer from the other process: {e}"))
                    }
                    None => Err("the other process stopped while handling the request; check `download queue`".into()),
                },
            };
        }
        if Instant::now() >= deadline {
            if std::fs::remove_file(&req_file).is_ok() {
                return Ok(Sent::NoAnswer);
            }
            // Claimed: the answer is on its way. Give it a little longer, once.
            if deadline - start < wait * 2 {
                deadline += wait;
            } else {
                return Err("the other process took the request but did not answer; check `download queue`".into());
            }
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

/// The owner's side: claim waiting requests, answer each with `apply`. Returns how many were handled.
pub fn serve(data: &Path, owner: &str, mut apply: impl FnMut(&Request) -> Vec<Outcome>) -> usize {
    let d = dir(data);
    let Ok(entries) = std::fs::read_dir(&d) else { return 0 };
    let mut stems: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".req")).filter(|s| valid_stem(s)).map(str::to_string))
        .collect();
    stems.sort();
    let mut n = 0;
    for s in stems.into_iter().take(PER_POLL) {
        let (req, claimed) = (d.join(format!("{s}.req")), d.join(format!("{s}.claimed")));
        if !std::fs::symlink_metadata(&req).is_ok_and(|m| m.file_type().is_file()) || std::fs::rename(&req, &claimed).is_err() {
            continue; // taken back by its sender
        }
        let reply = match take_small(&claimed).map(|b| serde_json::from_slice::<Request>(&b)) {
            None => Reply { owner: owner.into(), results: vec![], error: Some("request file is not readable".into()) },
            Some(Err(e)) => Reply { owner: owner.into(), results: vec![], error: Some(format!("malformed request: {e}")) },
            Some(Ok(r)) => match r.check() {
                Err(e) => Reply { owner: owner.into(), results: vec![], error: Some(e) },
                Ok(()) => Reply { owner: owner.into(), results: apply(&r), error: None },
            },
        };
        if let Ok(b) = serde_json::to_vec(&reply) {
            let _ = put(&d, &format!("{s}.reply"), &b);
        }
        let _ = std::fs::remove_file(&claimed);
        n += 1;
    }
    n
}

/// Remove what earlier owners and senders left behind: claims (only one owner exists at a time, so
/// any claim found at start-up is dead), and anything older than `STALE`.
pub fn sweep(data: &Path, starting: bool) {
    let Ok(entries) = std::fs::read_dir(dir(data)) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let old = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|a| a > STALE);
        if (old || (starting && name.ends_with(".claimed"))) && e.file_type().is_ok_and(|t| t.is_file() || t.is_symlink()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dl-inbox-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn req(action: &str, ids: &[u64], all: bool) -> Request {
        Request { v: 1, action: action.into(), ids: ids.to_vec(), all }
    }

    #[test]
    fn requests_are_checked() {
        assert!(req("pause", &[1, 2], false).check().is_ok());
        assert!(req("cancel", &[], true).check().is_ok());
        assert!(req("delete", &[1], false).check().is_err());
        assert!(req("pause", &[], false).check().is_err(), "neither");
        assert!(req("pause", &[1], true).check().is_err(), "both");
        assert!(req("pause", &vec![1; MAX_IDS + 1], false).check().is_err());
        assert!(Request { v: 2, ..req("pause", &[1], false) }.check().is_err());
        assert!(serde_json::from_str::<Request>(r#"{"v":1,"action":"pause","ids":[1],"cmd":"rm"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"v":1,"action":"pause","ids":[-1]}"#).is_err());
    }

    #[test]
    fn stems_match_the_pattern_only() {
        assert!(valid_stem(&stem()));
        for bad in ["", "x", "../../etc/passwd", "00000000000000000001-1-zzzzzzzz", "00000000000000000001-1-abcdef01-x", "1-1-abcdef01"] {
            assert!(!valid_stem(bad), "{bad}");
        }
    }

    #[test]
    fn owner_answers_and_ignores_junk() {
        let data = scratch("answer");
        let d = make_dir(&data).unwrap();
        // Junk the owner must skip or refuse.
        std::fs::write(d.join("notes.req"), b"{}").unwrap();
        std::fs::write(d.join("00000000000000000001-1-abcdef01.req"), b"not json").unwrap();
        std::fs::write(d.join("00000000000000000002-1-abcdef02.req"), vec![b' '; MAX_FILE as usize + 1]).unwrap();
        std::fs::create_dir(d.join("00000000000000000003-1-abcdef03.req")).unwrap();
        let owner = {
            let data = data.clone();
            std::thread::spawn(move || {
                let mut seen = Vec::new();
                for _ in 0..100 {
                    serve(&data, "serve", |r| {
                        seen.push((r.action.clone(), r.ids.clone()));
                        r.ids.iter().map(|&id| Outcome { id, error: (id == 9).then(|| "no such job".into()) }).collect()
                    });
                    std::thread::sleep(Duration::from_millis(20));
                }
                seen
            })
        };
        let Sent::Answered(r) = send(&data, &req("pause", &[3, 9], false), Duration::from_secs(3), || None).unwrap() else { panic!("no answer") };
        assert_eq!(r.owner, "serve");
        assert_eq!(r.results, vec![Outcome { id: 3, error: None }, Outcome { id: 9, error: Some("no such job".into()) }]);
        assert_eq!(owner.join().unwrap(), vec![("pause".to_string(), vec![3, 9])], "only the real request reached apply");
        // The malformed and oversized requests were answered with an error, the others left alone.
        let left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(left.contains(&"notes.req".to_string()));
        let bad: Reply = serde_json::from_slice(&std::fs::read(d.join("00000000000000000001-1-abcdef01.reply")).unwrap()).unwrap();
        assert!(bad.error.unwrap().contains("malformed"));
        let big: Reply = serde_json::from_slice(&std::fs::read(d.join("00000000000000000002-1-abcdef02.reply")).unwrap()).unwrap();
        assert!(big.error.is_some());
        assert!(!left.iter().any(|n| n.ends_with(".claimed") || n.ends_with(".tmp")), "{left:?}");
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn unanswered_request_is_taken_back() {
        let data = scratch("noanswer");
        assert!(matches!(send(&data, &req("cancel", &[1], false), Duration::from_millis(200), || None).unwrap(), Sent::NoAnswer));
        assert_eq!(std::fs::read_dir(dir(&data)).unwrap().count(), 0, "nothing left behind");
        // The owner going away hands the work back.
        let lock = std::fs::File::create(data.join("lock")).unwrap();
        let got = send(&data, &req("cancel", &[1], false), Duration::from_secs(2), || lock.try_clone().ok()).unwrap();
        assert!(matches!(got, Sent::Yours(_)));
        assert_eq!(std::fs::read_dir(dir(&data)).unwrap().count(), 0);
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn sweep_removes_dead_claims() {
        let data = scratch("sweep");
        let d = make_dir(&data).unwrap();
        std::fs::write(d.join("00000000000000000001-1-abcdef01.claimed"), b"{}").unwrap();
        std::fs::write(d.join("00000000000000000002-1-abcdef02.req"), b"{}").unwrap();
        sweep(&data, true);
        let left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(left, vec!["00000000000000000002-1-abcdef02.req".to_string()]);
        std::fs::remove_dir_all(&data).unwrap();
    }
}
