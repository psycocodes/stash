//! Persistent job records. The store is a JSON file replaced atomically on every save.

use crate::model::Options;
use serde::{Deserialize, Serialize};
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub role: Role,
    pub path: String,
    pub ext: String,
    pub lang: Option<String>,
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
    pub error: Option<String>,
    pub attempts: u32,
    /// Selected format IDs; a changed selection discards stale part files.
    pub formats: Vec<String>,
    pub output: Option<Output>,
    /// Final file locations (paths on desktop, content URIs on Android).
    pub results: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Store {
    pub next_id: u64,
    pub jobs: Vec<Job>,
    /// Remembered default options (the last ones the user chose).
    #[serde(default)]
    pub prefs: Options,
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Store {
    fn file(dir: &Path) -> PathBuf {
        dir.join("jobs.json")
    }

    pub fn load(dir: &Path) -> Result<Store, String> {
        match std::fs::read_to_string(Self::file(dir)) {
            Ok(s) => {
                let mut st: Store = serde_json::from_str(&s).map_err(|e| format!("job store is corrupt: {e}"))?;
                for j in &mut st.jobs {
                    if j.state == State::Running {
                        j.state = State::Queued; // the process died mid-download; part files remain
                    }
                }
                Ok(st)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Store { next_id: 1, ..Store::default() }),
            Err(e) => Err(format!("cannot read job store: {e}")),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let tmp = dir.join("jobs.json.tmp");
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, data).map_err(|e| format!("cannot write job store: {e}"))?;
        std::fs::rename(&tmp, Self::file(dir)).map_err(|e| format!("cannot replace job store: {e}"))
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
            error: None,
            attempts: 0,
            formats: vec![],
            output: None,
            results: vec![],
        });
        self.jobs.last_mut().unwrap()
    }

    pub fn get(&mut self, id: u64) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.id == id)
    }
}

/// Make `s` safe as a file or folder name on Android, Linux and Windows.
pub fn sanitize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else if c.is_control() || r#"/\:*?"<>|"#.contains(c) { '_' } else { c })
        .collect();
    // Linux and Android commonly limit each component to 255 bytes. Reserve space
    // for duplicate counters, subtitle language and extension, e.g. " (1).hi.vtt".
    const MAX_STEM_BYTES: usize = 220;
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
                    parts: ["video", "audio"].iter().map(|r| Part { role: Role::Media, path: format!("/data/user/0/dev.download.app/files/engine/work/{i}/{r}.mp4"), ext: "mp4".into(), lang: None }).collect(),
                    expected_media: None,
                });
            }
            let mut times: Vec<f64> = (0..21)
                .map(|_| {
                    let t = std::time::Instant::now();
                    s.save(&dir).unwrap();
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(|a, b| a.total_cmp(b));
            let bytes = std::fs::metadata(dir.join("jobs.json")).unwrap().len();
            let mut ser: Vec<f64> = (0..21)
                .map(|_| {
                    let t = std::time::Instant::now();
                    std::hint::black_box(serde_json::to_vec(&s).unwrap());
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            ser.sort_by(|a, b| a.total_cmp(b));
            println!("{n} jobs: {} KB, save median {:.2} ms, min {:.2}, max {:.2}; serialising alone {:.2} ms", bytes / 1000, times[10], times[0], times[20], ser[10]);
            std::fs::remove_file(dir.join("jobs.json")).unwrap();
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
