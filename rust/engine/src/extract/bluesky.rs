//! Bluesky posts with video, through the public AppView API (no login): the post's own video, a
//! video attached next to a quote, or the video of the quoted post. The original upload is
//! offered as a direct blob download from the author's PDS next to the HLS stream, with captions.
//!
//! Independent implementation; yt-dlp's `bluesky.py` (Unlicense) was read for the API shape, the
//! blob URL and where captions live. Verified live on 2026-12-15. A post with its own video and a
//! quoted video yields its own video only. Posts restricted to signed-in users are not supported.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Protocol, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "bluesky";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www."), "bsky.app" | "main.bsky.dev")
}

/// `(handle or DID, post id)` from a bsky.app post link or an `at://` post URI.
pub fn post_ref(url: &str) -> Option<(String, String)> {
    static POST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:https?://(?:www\.)?(?:bsky\.app|main\.bsky\.dev)/profile/([\w.:%-]+)/post/(\w+)|at://([\w.:%-]+)/app\.bsky\.feed\.post/(\w+))").unwrap());
    let c = POST.captures(url.trim())?;
    let who = c.get(1).or(c.get(3))?.as_str().replace("%3A", ":").replace("%3a", ":");
    Some((who, c.get(2).or(c.get(4))?.as_str().to_string()))
}

/// The author's PDS, where original uploads and caption files are served as blobs.
fn pds(http: &Http, did: &str) -> String {
    let doc = match did.strip_prefix("did:web:") {
        Some(host) => format!("https://{host}/.well-known/did.json"),
        None => format!("https://plc.directory/{did}"),
    };
    http.get_json(&doc, &[])
        .ok()
        .and_then(|d| {
            d["service"].as_array()?.iter().find(|s| s["type"] == "AtprotoPersonalDataServer")?["serviceEndpoint"].as_str().map(str::to_string)
        })
        .filter(|u| u.starts_with("https://"))
        .unwrap_or_else(|| "https://bsky.social".into())
}

/// One video: the post (or quoted post) holding it, its embed view, and its record embed.
struct Found<'a> {
    post: &'a Value,
    view: &'a Value,
    record: &'a Value,
}

fn find(post: &Value) -> Option<Found<'_>> {
    let embed = &post["embed"];
    if embed["playlist"].is_string() {
        return Some(Found { post, view: embed, record: &post["record"]["embed"] });
    }
    if embed.pointer("/media/playlist").is_some_and(Value::is_string) {
        return Some(Found { post, view: &embed["media"], record: &post["record"]["embed"]["media"] });
    }
    // A quote: the quoted post is at embed.record (or embed.record.record next to media).
    let quoted = [&embed["record"]["record"], &embed["record"]].into_iter().find(|q| q["embeds"].is_array())?;
    let view = &quoted["embeds"][0];
    let view = if view["playlist"].is_string() { view } else { &view["media"] };
    view["playlist"].is_string().then(|| Found { post: quoted, view, record: &quoted["value"]["embed"] })
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let (who, rkey) = post_ref(url).ok_or("Unsupported Bluesky link: expected bsky.app/profile/<user>/post/<id>")?;
    let uri = format!("at://{who}/app.bsky.feed.post/{rkey}");
    let api = format!(
        "https://public.api.bsky.app/xrpc/app.bsky.feed.getPostThread?depth=0&parentHeight=0&uri={}",
        url::form_urlencoded::byte_serialize(uri.as_bytes()).collect::<String>()
    );
    let d = http.get_json(&api, &[])?;
    if let Some(msg) = d["message"].as_str() {
        return Err(format!("Bluesky says: {msg}"));
    }
    let post = &d["thread"]["post"];
    let Some(Found { post: holder, view, record }) = find(post) else {
        // A link card to another site (a YouTube video, for example).
        let external = post.pointer("/embed/external/uri").or(post.pointer("/embed/media/external/uri")).and_then(Value::as_str);
        if let Some(e) = external.filter(|e| super::site_for(e).is_some_and(|s| s != super::generic::NAME && s != NAME)) {
            return super::extract(http, e, opts);
        }
        return Err("This Bluesky post has no video".into());
    };
    let playlist = view["playlist"].as_str().unwrap_or_default();
    let mut formats = vec![hls_format(playlist)];
    let mut subtitles = Vec::new();
    let did = holder.pointer("/author/did").and_then(Value::as_str);
    let cid = view["cid"].as_str().or(record.pointer("/video/ref/$link").and_then(Value::as_str));
    if let (Some(did), Some(cid)) = (did, cid) {
        let endpoint = pds(http, did);
        let blob = |cid: &str| format!("{endpoint}/xrpc/com.atproto.sync.getBlob?did={did}&cid={cid}");
        let mime = record.pointer("/video/mimeType").and_then(Value::as_str).unwrap_or("video/mp4");
        formats.push(Format {
            id: "blob".into(),
            url: blob(cid),
            protocol: Protocol::Https,
            ext: ytdlp_utils::mimetype2ext(mime),
            vcodec: Some("unknown".into()),
            acodec: Some("unknown".into()),
            height: view.pointer("/aspectRatio/height").and_then(Value::as_u64).map(|h| h as u32),
            fps: None,
            bitrate: None,
            filesize: record.pointer("/video/size").and_then(Value::as_u64),
            language: None,
            preferred: true,
            animated_gif: false,
            headers: vec![],
        });
        for c in record["captions"].as_array().into_iter().flatten() {
            let Some(ccid) = c.pointer("/file/ref/$link").and_then(Value::as_str) else { continue };
            let lang = c["lang"].as_str().unwrap_or("und").to_string();
            subtitles.push(Subtitle { name: lang.clone(), lang, url: blob(ccid), ext: "vtt".into(), auto: false });
        }
    }
    let handle = holder.pointer("/author/handle").and_then(Value::as_str).unwrap_or(&who).to_string();
    let text = holder.pointer("/record/text").or(holder.pointer("/value/text")).and_then(Value::as_str).unwrap_or("");
    let text = text.replace('\n', " ");
    let id = holder["uri"].as_str().and_then(|u| u.rsplit('/').next()).unwrap_or(&rkey).to_string();
    let title = if text.is_empty() {
        format!("Bluesky video #{id}")
    } else if text.chars().count() > 72 {
        // yt-dlp's truncate_string(left=72): 69 characters and an ellipsis.
        format!("{}...", text.chars().take(69).collect::<String>())
    } else {
        text
    };
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: holder.pointer("/author/displayName").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string).or(Some(handle)),
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: view["thumbnail"].as_str().map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs() {
        assert_eq!(post_ref("https://bsky.app/profile/bsky.app/post/3l6oveex3ii2l"), Some(("bsky.app".into(), "3l6oveex3ii2l".into())));
        assert_eq!(post_ref("https://main.bsky.dev/profile/souris.moe/post/3l4qhp7bcs52c"), Some(("souris.moe".into(), "3l4qhp7bcs52c".into())));
        assert_eq!(
            post_ref("at://did:plc:ia76kvnndjutgedggx2ibrem/app.bsky.feed.post/3l6zrz6zyl2dr"),
            Some(("did:plc:ia76kvnndjutgedggx2ibrem".into(), "3l6zrz6zyl2dr".into()))
        );
    }

    #[test]
    fn finds_quoted_video() {
        let post: Value = serde_json::from_str(
            r#"{"embed":{"$type":"app.bsky.embed.record#view","record":{"uri":"at://did:plc:x/app.bsky.feed.post/3l3vgf77uco2g",
                "author":{"did":"did:plc:x"},"value":{"embed":{"video":{"ref":{"$link":"bafy"}}}},
                "embeds":[{"$type":"app.bsky.embed.video#view","cid":"bafy","playlist":"https://video.bsky.app/p.m3u8"}]}}}"#,
        )
        .unwrap();
        let f = find(&post).unwrap();
        assert_eq!(f.view["playlist"], "https://video.bsky.app/p.m3u8");
        assert_eq!(f.record["video"]["ref"]["$link"], "bafy");
    }
}
