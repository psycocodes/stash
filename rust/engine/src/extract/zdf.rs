//! ZDF Mediathek videos (`zdf.de/…/<slug>.html`, `zdf.de/play/…`, `zdfheute.de/…`): the video is found by
//! its canonical slug in ZDF's public GraphQL API, then each stream list (PTMD) is read: progressive MP4
//! and WebM files and HLS masters. Sign-language (DGS) variants, livestreams, and channel or section pages
//! are not supported. Captions are taken in their WebVTT form; the EBU-TT-D copies are skipped.
//!
//! Independent implementation; yt-dlp's `zdf.py` (Unlicense) was read for the token, GraphQL and PTMD calls.
//! Verified live on 2026-12-15 with yt-dlp's test item `heute-journal-vom-19-12-2021-100`: the token, the
//! full GraphQL query and the PTMD manifest all answer 200. No media body was downloaded.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::{json, Value};
use std::collections::HashSet;

pub const NAME: &str = "zdf";

/// Same query yt-dlp sends; the live check above returned the video with it.
const QUERY: &str = r#"
query VideoByCanonical($canonical: String!) {
  videoByCanonical(canonical: $canonical) {
    canonical title leadParagraph editorialDate
    teaser { description image { list } }
    episodeInfo { episodeNumber seasonNumber }
    smartCollection { canonical title }
    currentMedia { nodes {
      ptmdTemplate id
      ... on VodMedia { duration aspectRatio vodMediaType label }
      ... on LiveMedia { liveMediaType label }
    } }
  }
}"#;

pub fn matches(host: &str) -> bool {
    matches!(host, "zdf.de" | "www.zdf.de" | "zdfheute.de" | "www.zdfheute.de")
}

/// The canonical slug: the last path segment without `.html`, e.g. `heute-journal-vom-19-12-2021-100`.
fn canonical(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let last = u.path_segments()?.filter(|s| !s.is_empty()).last()?;
    let slug = last.strip_suffix(".html").unwrap_or(last);
    // The slug goes into a GraphQL variable; keep it to plain name characters.
    (!slug.is_empty() && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).then(|| slug.to_string())
}

fn api_auth(http: &Http) -> Result<String, String> {
    let t = http.get_json("https://zdf-prod-futura.zdf.de/mediathekV2/token", &[])?;
    let token = t["token"].as_str().ok_or("ZDF gave no API token")?;
    Ok(format!("{} {token}", t["type"].as_str().unwrap_or("Bearer")))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let slug = canonical(url).ok_or("Unsupported ZDF link: expected a video page (zdf.de/…/<slug>.html)")?;
    let auth = api_auth(http)?;
    let gql = http
        .post_json(
            "https://api.zdf.de/graphql",
            &[("Api-Auth", auth.as_str()), ("Apollo-Require-Preflight", "true")],
            &json!({ "operationName": "VideoByCanonical", "variables": { "canonical": slug }, "query": QUERY }),
        )
        .map_err(|e| format!("ZDF says: {e}"))?;
    let video = gql
        .pointer("/data/videoByCanonical")
        .filter(|v| !v.is_null())
        .ok_or("This is not a ZDF video page (channel and section pages are not supported)")?;
    let nodes = video.pointer("/currentMedia/nodes").and_then(Value::as_array).cloned().unwrap_or_default();
    if nodes.iter().any(|n| n.get("liveMediaType").is_some()) {
        return Err("ZDF livestreams are not supported yet".into());
    }

    let mut formats = Vec::new();
    let mut seen = HashSet::new();
    let mut basename = None;
    let mut duration = None;
    let mut subtitles = Vec::new();
    for node in nodes.iter().filter(|n| n["vodMediaType"].as_str() != Some("DGS")) {
        // The template comes from the API response: only a path on ZDF's API host is followed
        // (`/tmd/…` for ZDF's own items, `/content/documents/….json?profile=tmd` for items mirrored from ARD).
        let Some(template) = node["ptmdTemplate"].as_str().filter(|t| t.starts_with('/') && !t.starts_with("//")) else { continue };
        let ptmd_url = format!("https://api.zdf.de{}", template.replace("{playerId}", "android_native_6"));
        let ptmd = http.get_json(&ptmd_url, &[("Api-Auth", auth.as_str())]).map_err(|e| format!("ZDF says: {e}"))?;
        basename = basename.or_else(|| ptmd["basename"].as_str().map(str::to_string));
        duration = duration.or(ptmd.pointer("/attributes/duration/value").and_then(Value::as_u64).map(|ms| ms / 1000));
        duration = duration.or(node["duration"].as_u64());
        for c in ptmd["captions"].as_array().into_iter().flatten().filter(|c| c["format"].as_str() == Some("webvtt")) {
            let Some(uri) = c["uri"].as_str().filter(|u| u.starts_with("https://")) else { continue };
            if subtitles.iter().all(|s: &Subtitle| s.url != uri) {
                let lang = c["language"].as_str().unwrap_or("deu").to_string();
                subtitles.push(Subtitle { name: lang.clone(), lang, url: uri.into(), ext: "vtt".into(), auto: false });
            }
        }

        for stream in ptmd["priorityList"].as_array().into_iter().flatten().flat_map(|p| p["formitaeten"].as_array().into_iter().flatten()) {
            let kind = stream["type"].as_str().unwrap_or("stream");
            for quality in stream["qualities"].as_array().into_iter().flatten() {
                let q = quality["quality"].as_str().unwrap_or("default");
                for track in quality.pointer("/audio/tracks").and_then(Value::as_array).into_iter().flatten() {
                    let Some(uri) = track["uri"].as_str().filter(|u| u.starts_with("https://")) else { continue };
                    if !seen.insert(uri.to_string()) {
                        continue;
                    }
                    let class = track["class"].as_str().unwrap_or("main");
                    let mut f = match ytdlp_utils::determine_ext(uri, "mp4").as_str() {
                        "m3u8" => hls_format(uri),
                        ext @ ("mp4" | "webm") => {
                            let mut f = file_format(&format!("http-{kind}"), uri, ext);
                            f.height = quality["highestVerticalResolution"].as_u64().map(|h| h as u32);
                            f
                        }
                        _ => continue,
                    };
                    f.id = format!("{kind}-{q}-{class}-{}", formats.len());
                    f.language = track["language"].as_str().map(str::to_string);
                    // Audio description ("ad") is listed but not preferred.
                    f.preferred = class != "ad";
                    formats.push(f);
                }
            }
        }
    }
    if formats.is_empty() {
        return Err("ZDF has no playable streams for this video".into());
    }

    let thumbnail = video.pointer("/teaser/image/list").and_then(Value::as_object).and_then(|o| o.values().find_map(Value::as_str)).map(str::to_string);
    Ok(Extracted::Media(Media {
        id: basename.unwrap_or_else(|| slug.clone()),
        title: video["title"].as_str().ok_or("ZDF gave no title")?.to_string(),
        uploader: None,
        duration,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail,
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::canonical;

    #[test]
    fn slugs() {
        assert_eq!(canonical("https://www.zdf.de/video/magazine/heute-journal-104/heute-journal-vom-19-12-2021-100").as_deref(), Some("heute-journal-vom-19-12-2021-100"));
        assert_eq!(canonical("https://www.zdf.de/dokumentation/dokumentation-sonstige/terra-x-history-ein-tag-im-juli-ahrtalflut-2021-100.html").as_deref(), Some("terra-x-history-ein-tag-im-juli-ahrtalflut-2021-100"));
        assert_eq!(canonical("https://www.zdfheute.de/video/heute-journal/heute-journal-vom-19-dezember-2025-100.html").as_deref(), Some("heute-journal-vom-19-dezember-2025-100"));
        assert_eq!(canonical("https://www.zdf.de/a/b%20c.html"), None);
    }
}
