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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
}

impl Default for Options {
    fn default() -> Self {
        Self { mode: Mode::Video, max_height: None, compat: false, subtitles: true, playlist: None }
    }
}

impl Options {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(h) = self.max_height {
            if !(144..=4320).contains(&h) {
                return Err(format!("max height {h} is outside 144–4320"));
            }
        }
        Ok(())
    }
}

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
