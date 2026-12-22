//! Data shared by extractors, format selection, jobs and the platform bindings.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Video,
    Audio,
}

/// User-facing download options. Every field is validated by [`Options::validate`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub mode: Mode,
    /// Upper bound on video height in pixels.
    pub max_height: Option<u32>,
    /// Compatibility preset: H.264 + AAC in MP4 (or AAC in M4A for audio).
    pub compat: bool,
    /// Save existing subtitle tracks as sidecar files.
    pub subtitles: bool,
    /// `Some(true)` expands a playlist link, `Some(false)` keeps only the linked item,
    /// `None` follows the link's shape.
    pub playlist: Option<bool>,
    /// Save only the part of a video or audio from `start` to `end`, in seconds; see [`Options::part`].
    pub start: Option<f64>,
    pub end: Option<f64>,
    /// End a live recording once it holds this many seconds. Time spent paused does not count.
    pub stop_after: Option<u64>,
    /// End a live recording at this Unix time, in seconds.
    pub stop_at: Option<u64>,
}

/// The longest part or recording that can be asked for: a week.
const LONGEST: u64 = 7 * 24 * 3600;

impl Default for Options {
    fn default() -> Self {
        Self { mode: Mode::Video, max_height: None, compat: false, subtitles: true, playlist: None, start: None, end: None, stop_after: None, stop_at: None }
    }
}

impl Options {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(h) = self.max_height {
            if !(144..=4320).contains(&h) {
                return Err(format!("max height {h} is outside 144–4320"));
            }
        }
        for t in [self.start, self.end].into_iter().flatten() {
            if !(0.0..=LONGEST as f64).contains(&t) {
                return Err("The start and end of a part are seconds from 0 to 604800 (a week)".into());
            }
        }
        // Shorter than this can hold no picture at all.
        if self.end.is_some_and(|end| end - self.start.unwrap_or(0.0) < 0.1) {
            return Err("The end of a part must come after its start".into());
        }
        if self.part().is_some() && self.playlist == Some(true) {
            return Err(PART_OF_PLAYLIST.into());
        }
        if self.stop_after.is_some_and(|s| !(1..=LONGEST).contains(&s)) {
            return Err("A recording can stop after 1 to 604800 seconds (a week)".into());
        }
        if let Some(at) = self.stop_at {
            let now = crate::jobs::now();
            if at <= now {
                return Err("The time to stop the recording has already passed".into());
            }
            if at > now + LONGEST {
                return Err("The time to stop the recording is more than a week away; it is a Unix time in seconds".into());
            }
        }
        Ok(())
    }

    /// The part to save, `(start, end)`, or `None` for the whole thing. Without an end it runs to the end.
    pub fn part(&self) -> Option<(f64, Option<f64>)> {
        let start = self.start.unwrap_or(0.0);
        (start > 0.0 || self.end.is_some()).then_some((start, self.end))
    }

    /// These options for one download with a part or a stop time. A part is of the one video a link names, so
    /// a saved wish for whole playlists does not apply.
    pub fn timed(self, start: Option<f64>, end: Option<f64>, stop_after: Option<u64>, stop_at: Option<u64>) -> Options {
        let o = Options { start, end, stop_after, stop_at, ..self };
        if o.part().is_some() { Options { playlist: Some(false), ..o } } else { o }
    }

    /// These options without what belongs to one download only: a part and a stop time.
    pub fn lasting(self) -> Options {
        Options { start: None, end: None, stop_after: None, stop_at: None, ..self }
    }
}

pub const PART_OF_PLAYLIST: &str = "A part can be saved from one video, not from a whole playlist";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Https,
    Hls,
    /// One representation of a static DASH manifest built from segments; `url` is the manifest and the
    /// format id is `dash-<Representation id>`.
    Dash,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Format {
    pub id: String,
    pub url: String,
    pub protocol: Protocol,
    /// File extension for the stream as served (mp4, m4a, webm, ts, jpg, pdf ...).
    pub ext: String,
    pub vcodec: Option<String>,
    pub acodec: Option<String>,
    pub height: Option<u32>,
    pub fps: Option<u32>,
    /// Bits per second.
    pub bitrate: Option<u64>,
    pub filesize: Option<u64>,
    /// Audio language when the source offers several tracks.
    pub language: Option<String>,
    /// False for secondary audio tracks or dynamic-range-compressed variants.
    pub preferred: bool,
    /// X's animated GIF: a silent MP4 that the platform finaliser converts to a real GIF.
    #[serde(default)]
    pub animated_gif: bool,
    pub headers: Vec<(String, String)>,
}

impl Format {
    pub fn has_video(&self) -> bool {
        self.vcodec.is_some()
    }
    pub fn has_audio(&self) -> bool {
        self.acodec.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Subtitle {
    pub lang: String,
    pub name: String,
    pub url: String,
    pub ext: String,
    /// Site-generated (automatic) captions. These already exist on the site; the app never runs speech recognition.
    pub auto: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    pub title: String,
    pub uploader: Option<String>,
    pub duration: Option<u64>,
    pub extractor: String,
    pub webpage_url: String,
    pub thumbnail: Option<String>,
    pub formats: Vec<Format>,
    pub subtitles: Vec<Subtitle>,
    /// Name to use for single files that are not media (a direct PDF link, for example).
    pub filename: Option<String>,
    /// A broadcast still on air: recorded until it ends or is stopped, and stopping keeps what was recorded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub live: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaylistEntry {
    pub url: String,
    pub title: Option<String>,
    /// Absent in JSON written before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Length in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<u64>,
    /// Media kind: "video", "photo" or "audio". Absent when the source does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub extractor: String,
    pub entries: Vec<PlaylistEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
}

/// Playlist thumbnail fallback when the source has none: the first entry that has one.
pub fn first_thumbnail(entries: &[PlaylistEntry]) -> Option<String> {
    entries.iter().find_map(|e| e.thumbnail.clone())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Extracted {
    Media(Media),
    Playlist(Playlist),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_and_a_stop_time_are_checked() {
        let part = |start, end| Options { start, end, ..Options::default() };
        for (start, end) in [(None, None), (Some(0.0), None), (Some(90.0), None), (None, Some(5.0)), (Some(1.5), Some(604800.0))] {
            assert_eq!(part(start, end).validate(), Ok(()), "{start:?} {end:?}");
        }
        for (start, end) in [(Some(5.0), Some(5.0)), (Some(6.0), Some(5.0)), (Some(-1.0), None), (Some(f64::NAN), None), (None, Some(f64::NAN)),
                             (None, Some(f64::INFINITY)), (Some(604801.0), None), (None, Some(0.0))] {
            assert!(part(start, end).validate().is_err(), "{start:?} {end:?}");
        }
        assert_eq!((part(None, None).part(), part(Some(0.0), None).part()), (None, None), "from 0 to the end is the whole video");
        assert_eq!((part(None, Some(5.0)).part(), part(Some(2.0), None).part()), (Some((0.0, Some(5.0))), Some((2.0, None))));
        assert_eq!(Options { playlist: Some(true), ..part(Some(2.0), None) }.validate(), Err(PART_OF_PLAYLIST.into()));
        let always = Options { playlist: Some(true), ..Options::default() };
        assert_eq!(always.clone().timed(Some(2.0), None, None, None).validate(), Ok(()), "a saved preference does not refuse the part");
        assert_eq!(always.timed(None, None, Some(60), None).playlist, Some(true));
        let now = crate::jobs::now();
        let stop = |stop_after, stop_at| Options { stop_after, stop_at, ..Options::default() }.validate().is_ok();
        assert!(stop(Some(1), None) && stop(None, Some(now + 60)) && stop(Some(3600), Some(now + 60)));
        assert!(!stop(Some(0), None) && !stop(Some(604801), None) && !stop(None, Some(now)) && !stop(None, Some(now * 1000)));
        // Options saved before these fields existed.
        let old: Options = serde_json::from_str(r#"{"mode":"audio","max_height":720,"compat":false,"subtitles":true,"playlist":null}"#).unwrap();
        assert_eq!(old, Options { mode: Mode::Audio, max_height: Some(720), ..Options::default() });
    }

    #[test]
    fn playlist_entry_kind_is_omitted_when_unknown() {
        let bare = PlaylistEntry { url: "u".into(), title: None, thumbnail: None, duration: None, kind: None };
        let json = serde_json::to_value(&bare).unwrap();
        assert!(json.get("kind").is_none());
        let back: PlaylistEntry = serde_json::from_value(json).unwrap();
        assert_eq!(back, bare);
        let photo = PlaylistEntry { kind: Some("photo".into()), ..bare };
        assert_eq!(serde_json::to_value(&photo).unwrap()["kind"], "photo");
    }

    #[test]
    fn playlist_json_without_thumbnails_still_loads() {
        let old = r#"{"type":"playlist","id":"p","title":"t","extractor":"x","entries":[{"url":"u","title":"t"}]}"#;
        let Extracted::Playlist(p) = serde_json::from_str(old).unwrap() else { panic!("not a playlist") };
        assert_eq!((p.thumbnail, p.entries[0].thumbnail.clone(), p.entries[0].duration), (None, None, None));
        // Absent fields stay absent when written back.
        assert_eq!(serde_json::to_string(&p.entries[0]).unwrap(), r#"{"url":"u","title":"t"}"#);
    }
}
