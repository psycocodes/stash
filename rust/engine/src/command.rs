//! Deterministic natural-language command parser.
//!
//! Text such as "download this playlist as music" or "save video at 720p <link>" becomes a
//! validated [`Command`]. Words the parser does not understand are ignored; it never invents
//! options. An LLM front end (v2) must produce the same typed [`Command`].

use crate::links::{extract_links, without_links};
use crate::model::{Mode, Options};
use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Command {
    pub urls: Vec<String>,
    pub options: Options,
    /// Human-readable list of what was understood, for confirmation in the UI.
    pub understood: Vec<String>,
}

/// Whether `text` holds one of `words` as a word of its own.
fn has(text: &str, words: &[&str]) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    words.iter().any(|w| text.match_indices(w).any(|(i, _)| !part(text[..i].chars().next_back()) && !part(text[i + w.len()..].chars().next())))
}

fn height_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(144|240|360|480|720|1080|1440|2160|4320)\s*p\b").unwrap())
}

/// Parse `text` on top of `base` (the remembered preferences).
pub fn parse(text: &str, base: &Options) -> Result<Command, String> {
    let urls = extract_links(text);
    // Only interpret the words outside links, so a URL path cannot toggle options.
    let t = without_links(text).to_lowercase();
    let mut o = base.clone();
    let mut understood = Vec::new();

    if has(&t, &["music", "audio", "song", "songs", "mp3", "m4a", "opus", "podcast", "sound only"]) {
        o.mode = Mode::Audio;
        understood.push("audio only".into());
    } else if has(&t, &["video", "videos", "movie", "clip"]) {
        o.mode = Mode::Video;
        understood.push("video".into());
    }

    if let Some(c) = height_re().captures(&t) {
        o.max_height = Some(c[1].parse().unwrap());
    } else if has(&t, &["8k"]) {
        o.max_height = Some(4320);
    } else if has(&t, &["4k", "uhd"]) {
        o.max_height = Some(2160);
    } else if has(&t, &["2k", "qhd"]) {
        o.max_height = Some(1440);
    } else if has(&t, &["full hd", "fhd"]) {
        o.max_height = Some(1080);
    } else if has(&t, &["hd"]) {
        o.max_height = Some(720);
    } else if has(&t, &["best", "highest", "max quality", "original"]) {
        o.max_height = None;
        understood.push("best quality".into());
    }
    if let Some(h) = o.max_height {
        if o.max_height != base.max_height {
            understood.push(format!("up to {h}p"));
        }
    }

    if has(&t, &["compatible", "compatibility", "mp4", "h264", "h.264", "aac"]) {
        o.compat = true;
        understood.push("compatibility format".into());
    }

    if has(&t, &["no subtitles", "no subs", "no captions", "without subtitles", "without captions"]) {
        o.subtitles = false;
        understood.push("no subtitles".into());
    } else if has(&t, &["subtitles", "subs", "captions", "cc"]) {
        o.subtitles = true;
        understood.push("with subtitles".into());
    }

    if has(&t, &["only this", "just this", "single", "this video only", "not the playlist"]) {
        o.playlist = Some(false);
        understood.push("single item".into());
    } else if has(&t, &["playlist", "album", "all videos", "whole list", "entire list", "everything"]) {
        o.playlist = Some(true);
        understood.push("whole playlist".into());
    }

    o.validate()?;
    Ok(Command { urls, options: o, understood })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_as_music() {
        let c = parse("download playlist as music https://youtube.com/playlist?list=PL1", &Options::default()).unwrap();
        assert_eq!(c.options.mode, Mode::Audio);
        assert_eq!(c.options.playlist, Some(true));
        assert_eq!(c.urls, vec!["https://youtube.com/playlist?list=PL1"]);
    }

    #[test]
    fn video_at_720p() {
        let c = parse("save video at 720p https://youtu.be/x", &Options::default()).unwrap();
        assert_eq!(c.options.mode, Mode::Video);
        assert_eq!(c.options.max_height, Some(720));
    }

    #[test]
    fn url_words_do_not_toggle_options() {
        let c = parse("https://example.com/music/video/playlist", &Options::default()).unwrap();
        assert_eq!(c.options, Options::default());
        let c = parse("https://www.youtube.com/playlist?list=PL1 http://youtube.com/playlist?list=PL1 ftp://x/audio", &Options::default()).unwrap();
        assert_eq!((c.urls.len(), c.options), (1, Options::default()));
    }

    #[test]
    fn keeps_remembered_preferences() {
        let base = Options { mode: Mode::Audio, compat: true, ..Options::default() };
        let c = parse("https://youtu.be/x", &base).unwrap();
        assert_eq!(c.options, base);
    }

    #[test]
    fn a_word_counts_only_on_its_own() {
        assert!(has("as music, please", &["music"]) && has("h.264", &["x", "h.264"]) && has("(cc)", &["cc"]));
        assert!(!has("musical", &["music"]) && !has("my_music", &["music"]) && !has("éhd", &["hd"]) && !has("accept", &["cc"]));
        assert!(has("musical music", &["music"]), "a later match counts");
    }

    #[test]
    fn no_subtitles_and_4k() {
        let c = parse("4k no subtitles", &Options::default()).unwrap();
        assert_eq!(c.options.max_height, Some(2160));
        assert!(!c.options.subtitles);
    }
}
