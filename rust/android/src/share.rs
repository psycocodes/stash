//! Read-only metadata for the Android share sheet. Signed stream URLs and request headers stay in Rust.

use crate::ANDROID_CAPS;
use download_engine::extract;
use download_engine::http::Http;
use download_engine::model::{Extracted, Media, Mode, Options, Protocol};
use download_engine::select::{self, Plan};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::OnceLock;

static HTTP: OnceLock<Http> = OnceLock::new();

pub fn probe(url: &str, options: &Options) -> Result<Value, String> {
    let http = HTTP.get_or_init(Http::new);
    let extracted = extract::extract(http, url, options)?;
    match extracted {
        Extracted::Playlist(p) => Ok(json!({
            "kind": "PLAYLIST", "title": p.title, "site": p.extractor, "thumbnail": p.thumbnail, "entries": p.entries,
        })),
        Extracted::Media(m) => {
            let live = extract::is_live(&m);
            describe(&m, options, live)
        }
    }
}

fn describe(m: &Media, options: &Options, live: bool) -> Result<Value, String> {
    let file = !live && (m.filename.is_some() || m.formats.iter().all(|f| !f.has_video() && !f.has_audio()));
    let choices = if file || live {
        vec![choice(m, &Options::default(), live)?]
    } else {
        let known_heights = m.formats.iter().filter(|f| f.has_video()).filter_map(|f| f.height);
        let hls_caps = m.formats.iter().any(|f| f.has_video() && f.height.is_none() && f.protocol == Protocol::Hls)
            .then_some([360, 480, 720, 1080, 1440, 2160]).into_iter().flatten();
        let heights: BTreeSet<_> = known_heights.chain(hls_caps).chain(options.max_height)
            .filter(|h| (144..=4320).contains(h))
            .collect();
        let mut choices = Vec::new();
        for compat in [false, true] {
            for height in std::iter::once(None).chain(heights.iter().copied().map(Some)) {
                let o = Options { mode: Mode::Video, max_height: height, compat, ..Options::default() };
                if let Ok(c) = choice(m, &o, false) {
                    choices.push(c);
                }
            }
            let o = Options { mode: Mode::Audio, compat, ..Options::default() };
            if let Ok(c) = choice(m, &o, false) {
                choices.push(c);
            }
        }
        choices
    };
    if choices.is_empty() {
        return Err("No format this device can download".into());
    }
    Ok(json!({
        "kind": if live { "LIVE" } else if file { "FILE" } else { "VIDEO" },
        "title": m.filename.as_deref().filter(|_| file).unwrap_or(&m.title),
        "site": m.extractor,
        "uploader": m.uploader,
        "thumbnail": m.thumbnail,
        "duration": m.duration,
        "hasSubtitles": !m.subtitles.is_empty(),
        "choices": choices,
    }))
}

fn choice(m: &Media, options: &Options, live: bool) -> Result<Value, String> {
    let p = select::choose(m, options, &ANDROID_CAPS)?;
    let bytes = if live { None } else { size(&p) };
    let height = p.video.as_ref().or(p.single.as_ref()).filter(|f| f.has_video()).and_then(|f| f.height);
    Ok(json!({
        "mode": options.mode, "maxHeight": options.max_height, "compat": options.compat,
        "ext": p.ext, "bytes": bytes, "height": height,
    }))
}

fn size(p: &Plan) -> Option<u64> {
    [&p.single, &p.video, &p.audio].into_iter().flatten().try_fold(0_u64, |sum, f| {
        // A HLS/DASH manifest's length is not the length of the chosen rendition.
        (f.protocol == Protocol::Https).then_some(())?;
        sum.checked_add(f.filesize?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use download_engine::model::Format;

    #[test]
    fn animated_gif_choices_are_labelled_gif() {
        let mut gif = Format {
            id: "mp4-0".into(), url: "https://video.example.test/g.mp4".into(), protocol: Protocol::Https, ext: "mp4".into(),
            vcodec: Some("avc1".into()), acodec: None, height: Some(320), fps: None, bitrate: Some(0), filesize: None,
            language: None, preferred: true, animated_gif: true, headers: vec![],
        };
        gif.url.push_str("?private");
        let media = Media {
            id: "gif".into(), title: "Loop".into(), uploader: None, duration: Some(3), extractor: "x".into(),
            webpage_url: "https://x.com/a/status/1".into(), thumbnail: None, formats: vec![gif], subtitles: vec![], filename: None, live: false,
        };
        let metadata = describe(&media, &Options::default(), false).unwrap();
        let choices = metadata["choices"].as_array().unwrap();
        assert!(!choices.is_empty() && choices.iter().all(|c| c["ext"] == "gif"), "{metadata}");
        assert!(!metadata.to_string().contains("private"));
    }

    #[test]
    fn a_broadcast_on_air_is_kind_live() {
        let format = |protocol, id: &str| Format {
            id: id.into(), url: "https://media.example.test/stream.m3u8?signature=secret".into(), protocol, ext: "ts".into(),
            vcodec: Some("avc1".into()), acodec: Some("mp4a".into()), height: Some(720), fps: None, bitrate: None, filesize: None,
            language: None, preferred: true, animated_gif: false, headers: vec![],
        };
        let mut media = Media {
            id: "live".into(), title: "On air".into(), uploader: None, duration: None, extractor: "youtube".into(),
            webpage_url: "https://www.youtube.com/watch?v=live".into(), thumbnail: None,
            formats: vec![format(Protocol::Hls, "hls")], subtitles: vec![], filename: None, live: true,
        };
        let live = describe(&media, &Options::default(), extract::is_live(&media)).unwrap();
        assert_eq!(live["kind"], "LIVE", "{live}");
        media.live = false;
        media.formats = vec![format(Protocol::Https, "https")];
        let vod = describe(&media, &Options::default(), extract::is_live(&media)).unwrap();
        assert_eq!(vod["kind"], "VIDEO", "{vod}");
    }

    #[test]
    fn metadata_sizes_follow_selection_and_keep_stream_details_private() {
        let format = |id: &str, ext: &str, video: Option<&str>, audio: Option<&str>, height, filesize| Format {
            id: id.into(), url: "https://media.example.test/file?signature=secret".into(),
            protocol: Protocol::Https, ext: ext.into(), vcodec: video.map(Into::into), acodec: audio.map(Into::into),
            height, fps: None, bitrate: None, filesize, language: None, preferred: true, animated_gif: false,
            headers: vec![("Cookie".into(), "private".into())],
        };
        let mut media = Media {
            id: "fixture".into(), title: "Real title".into(), uploader: Some("Creator".into()),
            duration: Some(60), extractor: "youtube".into(), webpage_url: "https://www.youtube.com/watch?v=sample".into(),
            thumbnail: Some("https://example.test/thumbnail.jpg".into()), subtitles: vec![], filename: None, live: false,
            formats: vec![
                format("high", "mp4", Some("avc1"), None, Some(1080), Some(200)),
                format("low", "mp4", Some("avc1"), Some("mp4a"), Some(360), Some(100)),
                format("audio", "m4a", None, Some("mp4a"), None, Some(30)),
            ],
        };
        let metadata = describe(&media, &Options::default(), false).unwrap();
        let choices = metadata["choices"].as_array().unwrap();
        assert_eq!(choices[0]["bytes"], 230);
        assert_eq!(choices[1]["bytes"], 100);
        assert_eq!(choices.iter().find(|c| c["mode"] == "audio").unwrap()["bytes"], 30);
        assert!(!metadata.to_string().contains("secret"));
        assert!(!metadata.to_string().contains("Cookie"));
        media.formats[0].filesize = None;
        assert!(describe(&media, &Options::default(), false).unwrap()["choices"][0]["bytes"].is_null());
        media.formats[0].protocol = Protocol::Hls;
        media.formats[0].filesize = Some(1);
        assert!(describe(&media, &Options::default(), false).unwrap()["choices"][0]["bytes"].is_null());
    }
}
