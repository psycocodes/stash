//! Loom public videos (`loom.com/share/<id>` and `loom.com/embed/<id>`). Metadata comes from Loom's
//! GraphQL endpoint (`GetVideoSSR`); the playable HLS master comes from
//! `loom.com/api/campaigns/sessions/<id>/raw-url`. Its signed CloudFront query (Policy, Signature,
//! Key-Pair-Id) must also be sent with every playlist and segment request.
//! Password-protected and private videos fail with an error; passwords are not supported.
//!
//! Independent implementation; yt-dlp's `loom.py` (Unlicense) was read for the endpoints, headers and
//! the GraphQL operation. Verified live on 2026-12-15 with yt-dlp's test link `43d05f36…a523`: the
//! GraphQL metadata (title, owner, 27 s, 1280x720), the raw-url response and the HLS master and
//! variant playlists answered 200. A segment answered 403 without the signed query.
//!
//! UNVERIFIED FOR DOWNLOAD: the engine's HLS resolver (`hls::resolve`) drops the master's query
//! string when it joins relative playlist and segment URIs, so segments would 403. Until the
//! resolver keeps the query, downloads of these formats fail.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::json;

pub const NAME: &str = "loom";

/// Minimal selection of the `GetVideoSSR` query: the fields this extractor reads.
const SSR: &str = "query GetVideoSSR($videoId: ID!, $password: String) { getVideo(id: $videoId, password: $password) { __typename \
    ... on RegularUserVideo { id name createdAt description needs_password privacy owner { display_name } video_properties { duration height width } } } }";

pub fn matches(host: &str) -> bool {
    matches!(host, "loom.com" | "www.loom.com")
}

/// The 32-hex video id from `loom.com/share/<id>` or `loom.com/embed/<id>`.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["share" | "embed", id, ..] if id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()) => Some(id.to_string()),
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Loom link: expected loom.com/share/<id> or loom.com/embed/<id>")?;
    let headers: &[(&str, &str)] = &[
        ("Accept", "application/json"),
        ("x-loom-request-source", "loom_web_45a5bd4"),
        ("apollographql-client-name", "web"),
        ("apollographql-client-version", "45a5bd4"),
        ("graphql-operation-name", "GetVideoSSR"),
        ("Origin", "https://www.loom.com"),
    ];
    let gql = http.post_json(
        "https://www.loom.com/graphql",
        headers,
        &json!({"operationName": "GetVideoSSR", "variables": {"videoId": id, "password": null}, "query": SSR}),
    )?;
    let video = &gql["data"]["getVideo"];
    match video["__typename"].as_str() {
        Some("PrivateVideo") => return Err("This Loom video is private".into()),
        Some("VideoPasswordMissingOrIncorrect") => return Err("This Loom video is password-protected; passwords are not supported".into()),
        _ => {}
    }

    // yt-dlp sends a random UUID4 here; the video id's hex is reused in UUID shape (not tested with other values).
    let anon = format!("{}-{}-{}-{}-{}", &id[..8], &id[8..12], &id[12..16], &id[16..20], &id[20..]);
    let raw = http.post_json(
        &format!("https://www.loom.com/api/campaigns/sessions/{id}/raw-url"),
        &[("Accept", "application/json")],
        &json!({"anonID": anon, "deviceID": null, "force_original": false, "password": null}),
    )?;
    let Some(master) = raw["url"].as_str() else {
        return Err("Loom did not return a playable URL; the video may still be processing".into());
    };

    // raw-url answers an HLS master for transcoded videos, the uploaded .webm/.mp4 for others.
    let mut format = if url::Url::parse(master).is_ok_and(|u| u.path().ends_with(".m3u8")) {
        hls_format(master)
    } else {
        file_format("raw", master, &ytdlp_utils::determine_ext(master, "mp4"))
    };
    format.height = video["video_properties"]["height"].as_u64().map(|h| h as u32);
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: video["name"].as_str().unwrap_or(&id).to_string(),
        uploader: video["owner"]["display_name"].as_str().map(str::to_string),
        duration: video["video_properties"]["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: format!("https://www.loom.com/share/{id}"),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::video_id;

    #[test]
    fn links() {
        let id = "43d05f362f734614a2e81b4694a3a523";
        assert_eq!(video_id(&format!("https://www.loom.com/share/{id}")).as_deref(), Some(id));
        assert_eq!(video_id(&format!("https://loom.com/embed/{id}?t=1")).as_deref(), Some(id));
        assert_eq!(video_id("https://www.loom.com/share/folder/997db4db046f43e5912f10dc5f817b5c"), None);
        assert_eq!(video_id("https://www.loom.com/share/43d05f36"), None);
    }
}
