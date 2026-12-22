//! Format selection. Picks source streams only; it never asks for transcoding.

use crate::model::{Format, Media, Mode, Options, Protocol, Subtitle};
use serde::{Deserialize, Serialize};

/// What the platform can merge without re-encoding.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Caps {
    /// ffmpeg is available (desktop): any container pair can be merged with `-c copy`.
    pub ffmpeg: bool,
    /// Android `MediaMuxer` (API 29+): H.264/H.265 + AAC into MP4, VP9 + Opus into WebM.
    pub media_muxer: bool,
    /// `MediaMuxer` accepts AV1 in MP4 (API 34+). Unverified on devices; off unless set.
    pub av1_mux: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    /// One stream that already holds everything needed (muxed video, audio-only, or a file).
    pub single: Option<Format>,
    pub video: Option<Format>,
    /// Paired with video for merging, or alone when the finaliser must extract audio.
    pub audio: Option<Format>,
    pub subtitles: Vec<Subtitle>,
    /// Extension of the final media file.
    pub ext: String,
}

impl Plan {
    /// What the chosen files weigh, when the site gives all their sizes. An HLS or DASH stream has none: a
    /// size there would be the manifest's.
    pub fn size(&self) -> Option<u64> {
        [&self.single, &self.video, &self.audio].into_iter().flatten().try_fold(0_u64, |sum, f| {
            (f.protocol == Protocol::Https).then_some(())?;
            sum.checked_add(f.filesize?)
        })
    }
}

fn family(codec: &str) -> &'static str {
    let c = codec.to_ascii_lowercase();
    if c.starts_with("avc") || c.starts_with("h264") {
        "h264"
    } else if c.starts_with("hev") || c.starts_with("hvc") {
        "h265"
    } else if c.starts_with("vp9") || c.starts_with("vp09") {
        "vp9"
    } else if c.starts_with("av01") {
        "av1"
    } else if c.starts_with("mp4a") || c == "aac" {
        "aac"
    } else if c.starts_with("opus") {
        "opus"
    } else if c == "unknown" {
        "unknown"
    } else {
        "other"
    }
}

/// Preference among codecs at the same resolution: better compression first, as served.
fn vrank(f: &Format) -> u8 {
    match f.vcodec.as_deref().map(family) {
        Some("av1") => 4,
        Some("vp9") => 3,
        Some("h265") => 2,
        Some("h264") => 1,
        _ => 0,
    }
}

fn mergeable(v: &Format, a: &Format, caps: &Caps) -> bool {
    if v.protocol != Protocol::Https || a.protocol != Protocol::Https {
        return caps.ffmpeg || caps.media_muxer;
    }
    let (vf, af) = (family(v.vcodec.as_deref().unwrap_or("")), family(a.acodec.as_deref().unwrap_or("")));
    if caps.ffmpeg {
        return v.ext == "webm" && a.ext == "webm" || v.ext == "mp4" && a.ext == "m4a" || vf == "unknown";
    }
    if caps.media_muxer {
        return match (v.ext.as_str(), a.ext.as_str()) {
            ("mp4", "m4a") => matches!(vf, "h264" | "h265") && af == "aac" || vf == "av1" && caps.av1_mux && af == "aac",
            ("webm", "webm") => vf == "vp9" && af == "opus",
            _ => false,
        };
    }
    false
}

fn video_ok(f: &Format, o: &Options) -> bool {
    o.max_height.is_none_or(|m| f.height.is_none_or(|h| h <= m)) && (!o.compat || f.vcodec.as_deref().map(family) == Some("h264"))
}

fn audio_ok(f: &Format, o: &Options) -> bool {
    !o.compat || f.acodec.as_deref().map(family) == Some("aac")
}

fn vkey(f: &Format) -> (u32, u32, u8, u8, u64) {
    (f.height.unwrap_or(0), f.fps.unwrap_or(0), (f.protocol == Protocol::Https) as u8, vrank(f), f.bitrate.unwrap_or(0))
}

fn akey(f: &Format) -> (bool, u8, u64) {
    (f.preferred, (f.protocol == Protocol::Https) as u8, f.bitrate.unwrap_or(0))
}

fn pick_subtitles(subs: &[Subtitle]) -> Vec<Subtitle> {
    // All author-provided tracks; site auto-captions only when no English author track exists.
    let mut out: Vec<Subtitle> = subs.iter().filter(|s| !s.auto).cloned().collect();
    if !out.iter().any(|s| s.lang.starts_with("en"))
        && let Some(a) = subs.iter().find(|s| s.auto && s.lang.starts_with("en"))
    {
        out.push(a.clone());
    }
    out
}

pub fn choose(media: &Media, o: &Options, caps: &Caps) -> Result<Plan, String> {
    // A cap below every rendition (a portrait 1080x1920 clip asked for at 720p) means the closest:
    // the smallest one, as yt-dlp's `-S res:720` would pick, rather than a failure.
    let lowest = media.formats.iter().filter(|f| f.has_video()).map(|f| f.height).min().flatten();
    let relaxed;
    let o = match (o.max_height, lowest) {
        (Some(m), Some(low)) if low > m => {
            relaxed = Options { max_height: Some(low), ..o.clone() };
            &relaxed
        }
        _ => o,
    };
    let subtitles = if o.subtitles && o.mode == Mode::Video { pick_subtitles(&media.subtitles) } else { vec![] };
    let fs = &media.formats;
    // Not audio/video at all (a PDF, an image): keep the file.
    if fs.iter().all(|f| !f.has_video() && !f.has_audio()) {
        let f = fs.first().ok_or("The page offered no downloadable files")?;
        if o.mode == Mode::Audio {
            return Err("No audio stream found".into());
        }
        return Ok(Plan { single: Some(f.clone()), video: None, audio: None, subtitles, ext: f.ext.clone() });
    }
    let audio_only: Vec<&Format> = fs.iter().filter(|f| f.has_audio() && !f.has_video()).collect();
    let muxed: Vec<&Format> = fs.iter().filter(|f| f.has_audio() && f.has_video()).collect();
    let video_only: Vec<&Format> = fs.iter().filter(|f| f.has_video() && !f.has_audio()).collect();

    // Audio-only media (a music track) in video mode: the audio is the whole item.
    if o.mode == Mode::Audio || muxed.is_empty() && video_only.is_empty() {
        if let Some(a) = audio_only.iter().filter(|f| audio_ok(f, o)).max_by_key(|f| akey(f)) {
            let ext = match a.acodec.as_deref().map(family) {
                Some("opus") if caps.ffmpeg || caps.media_muxer => "opus".to_string(),
                _ => a.ext.clone(),
            };
            return Ok(Plan { single: Some((*a).clone()), video: None, audio: None, subtitles, ext });
        }
        let muxed_audio = muxed.iter().filter(|f| audio_ok(f, o)).min_by_key(|f| f.height.unwrap_or(0));
        let Some(m) = muxed_audio else {
            return Err(if o.compat && (!audio_only.is_empty() || !muxed.is_empty()) {
                "No AAC audio stream for the compatibility preset; try without it".into()
            } else {
                "No audio stream found".into()
            });
        };
        if !caps.ffmpeg && !caps.media_muxer {
            return Err("Audio-only download needs ffmpeg to extract audio from the video; install ffmpeg and run without --no-ffmpeg".into());
        }
        // The finaliser checks the actual codec, which may be unknown until download (HLS, for example).
        let ext = match m.acodec.as_deref().map(family) {
            Some("aac") => "m4a",
            Some("opus") => "ogg",
            _ => "mka",
        };
        return Ok(Plan { single: None, video: None, audio: Some((*m).clone()), subtitles, ext: ext.into() });
    }

    let best_muxed = muxed.iter().filter(|f| video_ok(f, o) && audio_ok(f, o)).max_by_key(|f| vkey(f));
    let mut pairs: Vec<(&Format, &Format)> = Vec::new();
    for v in video_only.iter().filter(|f| video_ok(f, o)) {
        if let Some(a) = audio_only.iter().filter(|a| audio_ok(a, o) && mergeable(v, a, caps)).max_by_key(|a| akey(a)) {
            pairs.push((v, a));
        }
    }
    let best_pair = pairs.into_iter().max_by_key(|(v, _)| vkey(v));
    match (best_pair, best_muxed) {
        (Some((v, a)), m) if m.is_none_or(|m| v.height.unwrap_or(0) > m.height.unwrap_or(0)) => {
            let ext = if v.ext == "webm" && a.ext == "webm" { "webm" } else { "mp4" };
            Ok(Plan { single: None, video: Some(v.clone()), audio: Some(a.clone()), subtitles, ext: ext.into() })
        }
        (Some((v, a)), None) => {
            let ext = if v.ext == "webm" && a.ext == "webm" { "webm" } else { "mp4" };
            Ok(Plan { single: None, video: Some(v.clone()), audio: Some(a.clone()), subtitles, ext: ext.into() })
        }
        (_, Some(m)) => Ok(Plan { single: Some((*m).clone()), video: None, audio: None, subtitles, ext: m.ext.clone() }),
        (None, None) => {
            if let Some(v) = video_only.iter().filter(|f| video_ok(f, o)).max_by_key(|f| vkey(f)) {
                if audio_only.is_empty() {
                    // Silent video (an X GIF, for example). The platform finaliser converts an animated GIF.
                    let ext = if v.animated_gif { "gif" } else { v.ext.as_str() };
                    return Ok(Plan { single: Some((*v).clone()), video: None, audio: None, subtitles, ext: ext.into() });
                }
                return Err("No video and audio pair this device can merge without re-encoding".into());
            }
            Err(match o.max_height {
                Some(h) => format!("No video stream at or below {h}p"),
                None => "No compatible video stream found".into(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: &str, ext: &str, v: Option<&str>, a: Option<&str>, h: Option<u32>, br: u64) -> Format {
        Format {
            id: id.into(),
            url: format!("https://x/{id}"),
            protocol: Protocol::Https,
            ext: ext.into(),
            vcodec: v.map(Into::into),
            acodec: a.map(Into::into),
            height: h,
            fps: Some(30),
            bitrate: Some(br),
            filesize: None,
            language: None,
            preferred: true,
            animated_gif: false,
            headers: vec![],
        }
    }

    fn yt() -> Media {
        Media {
            id: "id".into(),
            title: "t".into(),
            uploader: None,
            duration: None,
            extractor: "youtube".into(),
            webpage_url: String::new(),
            thumbnail: None,
            formats: vec![
                f("18", "mp4", Some("avc1.42001E"), Some("mp4a.40.2"), Some(360), 500_000),
                f("137", "mp4", Some("avc1.640028"), None, Some(1080), 4_000_000),
                f("248", "webm", Some("vp9"), None, Some(1080), 3_000_000),
                f("399", "mp4", Some("av01.0.08M.08"), None, Some(1080), 2_000_000),
                f("136", "mp4", Some("avc1.4d401f"), None, Some(720), 2_000_000),
                f("140", "m4a", None, Some("mp4a.40.2"), None, 130_000),
                f("251", "webm", None, Some("opus"), None, 140_000),
            ],
            subtitles: vec![
                Subtitle { lang: "en".into(), name: "English (auto)".into(), url: String::new(), ext: "vtt".into(), auto: true },
                Subtitle { lang: "de".into(), name: "Deutsch".into(), url: String::new(), ext: "vtt".into(), auto: false },
            ],
            filename: None, live: false,
        }
    }

    #[test]
    fn audio_only_media_in_video_mode() {
        let mut m = yt();
        m.formats = vec![f("mp3-128", "mp3", None, Some("mp3"), None, 128_000)];
        let p = choose(&m, &Options::default(), &Caps::default()).unwrap();
        assert_eq!((p.single.unwrap().id.as_str(), p.ext.as_str()), ("mp3-128", "mp3"));
    }

    #[test]
    fn android_prefers_vp9_webm_pair() {
        let p = choose(&yt(), &Options::default(), &Caps { media_muxer: true, ..Caps::default() }).unwrap();
        assert_eq!((p.video.unwrap().id, p.audio.unwrap().id, p.ext.as_str()), ("248".into(), "251".into(), "webm"));
        assert_eq!(p.subtitles.len(), 2); // German author track + English auto captions
    }

    #[test]
    fn compat_720() {
        let o = Options { compat: true, max_height: Some(720), ..Options::default() };
        let p = choose(&yt(), &o, &Caps { media_muxer: true, ..Caps::default() }).unwrap();
        assert_eq!((p.video.unwrap().id, p.audio.unwrap().id, p.ext.as_str()), ("136".into(), "140".into(), "mp4"));
    }

    #[test]
    fn an_animated_gif_is_asked_of_every_finaliser() {
        let mut gif = f("gif", "mp4", Some("avc1"), None, Some(320), 0);
        gif.animated_gif = true;
        let mut m = yt();
        m.formats = vec![gif];
        let android = choose(&m, &Options::default(), &Caps { media_muxer: true, ..Caps::default() }).unwrap();
        assert_eq!((android.ext.as_str(), android.single.unwrap().ext.as_str()), ("gif", "mp4"));
        assert_eq!(choose(&m, &Options::default(), &Caps::default()).unwrap().ext, "gif", "without ffmpeg the finaliser says it kept the MP4");
    }

    #[test]
    fn desktop_ffmpeg_takes_av1() {
        let p = choose(&yt(), &Options::default(), &Caps { ffmpeg: true, ..Caps::default() }).unwrap();
        assert_eq!(p.video.unwrap().id, "399");
    }

    #[test]
    fn hls_master_of_unknown_height_keeps_the_cap() {
        // The master's variant is picked at download time (lowest bandwidth if all exceed the cap).
        let mut m = yt();
        m.formats = vec![f("1920", "mp4", Some("avc1"), Some("mp4a"), Some(1920), 4_000_000), f("1280", "mp4", Some("avc1"), Some("mp4a"), Some(1280), 2_000_000), f("hls", "mp4", Some("avc1"), Some("mp4a"), None, 0)];
        let p = choose(&m, &Options { max_height: Some(720), ..Options::default() }, &Caps::default()).unwrap();
        assert_eq!(p.single.unwrap().id, "hls");
    }

    #[test]
    fn cap_below_every_rendition_takes_the_smallest() {
        let mut m = yt();
        m.formats = vec![f("1920", "mp4", Some("avc1"), Some("mp4a"), Some(1920), 4_000_000), f("1280", "mp4", Some("avc1"), Some("mp4a"), Some(1280), 2_000_000)];
        let p = choose(&m, &Options { max_height: Some(720), ..Options::default() }, &Caps::default()).unwrap();
        assert_eq!(p.single.unwrap().id, "1280");
    }

    #[test]
    fn no_merger_falls_back_to_muxed() {
        let p = choose(&yt(), &Options::default(), &Caps::default()).unwrap();
        assert_eq!(p.single.unwrap().id, "18");
    }

    #[test]
    fn audio_mode() {
        let o = Options { mode: Mode::Audio, ..Options::default() };
        let p = choose(&yt(), &o, &Caps { media_muxer: true, ..Caps::default() }).unwrap();
        assert_eq!((p.single.unwrap().id, p.ext.as_str()), ("251".into(), "opus"));
        let o = Options { mode: Mode::Audio, compat: true, ..Options::default() };
        assert_eq!(choose(&yt(), &o, &Caps::default()).unwrap().ext, "m4a");
    }

    #[test]
    fn audio_mode_extracts_from_the_smallest_eligible_muxed_file() {
        let mut m = yt();
        m.formats = vec![
            f("high", "mp4", Some("avc1"), Some("aac"), Some(720), 100_000),
            f("low", "webm", Some("vp9"), Some("opus"), Some(360), 50_000),
        ];
        let mut o = Options { mode: Mode::Audio, ..Options::default() };
        assert!(choose(&m, &o, &Caps::default()).unwrap_err().contains("needs ffmpeg"));
        let caps = Caps { ffmpeg: true, ..Caps::default() };
        let p = choose(&m, &o, &caps).unwrap();
        assert!(p.single.is_none() && p.video.is_none() && p.subtitles.is_empty());
        assert_eq!((p.audio.unwrap().id.as_str(), p.ext.as_str()), ("low", "ogg"));

        o.compat = true;
        let p = choose(&m, &o, &Caps { media_muxer: true, ..Caps::default() }).unwrap();
        assert_eq!((p.audio.unwrap().id.as_str(), p.ext.as_str()), ("high", "m4a"));
    }
}
