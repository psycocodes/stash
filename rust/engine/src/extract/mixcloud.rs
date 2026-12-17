//! Mixcloud shows (`mixcloud.com/<user>/<show>/`): metadata from Mixcloud's public GraphQL
//! endpoint, then the stream URLs, which the API returns base64-encoded and XOR-ed with a fixed
//! key. The progressive M4A is listed first; the HLS rendition is the fallback. Restricted and
//! exclusive shows fail with Mixcloud's reason.
//!
//! Independent implementation; yt-dlp's `mixcloud.py` (Unlicense) was read for the GraphQL
//! query, the cipher and the restriction reasons. Verified live on 2026-12-15: metadata and both
//! stream URLs for the test show, and the progressive file answers 200 audio/mpeg (no audio
//! body was downloaded).

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "mixcloud";

/// The API's fixed XOR key for stream URLs. It hides URLs from casual scrapers; it is not DRM.
const KEY: &[u8] = b"IFYOUWANTTHEARTISTSTOGETPAIDDONOTDOWNLOADFROMMIXCLOUD";
/// Mixcloud's own pages that look like `/<user>/<section>/`.
const SECTIONS: [&str; 5] = ["stream", "uploads", "favorites", "listens", "playlists"];

pub fn matches(host: &str) -> bool {
    matches!(host, "mixcloud.com" | "www.mixcloud.com" | "beta.mixcloud.com" | "m.mixcloud.com")
}

/// `(user, show)` from `/<user>/<show>/`. Only plain names pass, because they go into the GraphQL text.
fn show_of(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    let mut parts = u.path_segments()?.filter(|s| !s.is_empty());
    let (user, show) = (parts.next()?, parts.next()?);
    let plain = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    (plain(user) && plain(show) && !SECTIONS.contains(&user)).then(|| (user.to_string(), show.to_string()))
}

/// Standard base64; the API's values are well formed, so anything odd just fails.
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for c in s.bytes().filter(|&c| c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        while bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Stream URL: base64, then XOR with the repeating key. Only `https://` results are accepted.
fn decrypt(b64: &str) -> Option<String> {
    let bytes = base64_decode(b64)?;
    let plain: Vec<u8> = bytes.iter().zip(KEY.iter().cycle()).map(|(b, k)| b ^ k).collect();
    String::from_utf8(plain).ok().filter(|u| u.starts_with("https://"))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (user, show) = show_of(url).ok_or("Unsupported Mixcloud link: expected a show page (mixcloud.com/<user>/<show>/)")?;
    let query = format!(
        r#"{{ cloudcastLookup(lookup: {{username: "{user}", slug: "{show}"}}) {{ name audioLength owner {{ displayName }} picture(width: 1024, height: 1024) {{ url }} isExclusive restrictedReason streamInfo {{ url hlsUrl }} }} }}"#
    );
    let api = url::Url::parse_with_params("https://app.mixcloud.com/graphql", &[("query", query.as_str())]).map_err(|e| e.to_string())?;
    let r = http.get_json(api.as_str(), &[("Accept", "application/json")])?;
    let c = &r["data"]["cloudcastLookup"];
    if c.is_null() {
        return Err("Mixcloud has no show at this link".into());
    }
    match c["restrictedReason"].as_str() {
        Some("tracklist") => return Err("This Mixcloud show is not available in your country (licensing)".into()),
        Some("repeat_play") => return Err("This Mixcloud show has reached its play limit".into()),
        Some(_) => return Err("This Mixcloud show is restricted".into()),
        None => {}
    }
    let info = &c["streamInfo"];
    let mut formats = Vec::new();
    if let Some(u) = info["url"].as_str().and_then(decrypt) {
        formats.push(file_format("http", &u, &ytdlp_utils::determine_ext(&u, "m4a")));
    }
    if let Some(u) = info["hlsUrl"].as_str().and_then(decrypt) {
        let mut f = hls_format(&u);
        f.vcodec = None; // the rendition is audio only
        formats.push(f);
    }
    if formats.is_empty() {
        return Err(if c["isExclusive"] == true { "This Mixcloud show needs a login (exclusive)".into() } else { "Mixcloud gave no playable stream for this show".into() });
    }
    Ok(Extracted::Media(Media {
        id: format!("{user}_{show}"),
        title: c["name"].as_str().unwrap_or(show.as_str()).to_string(),
        uploader: c.pointer("/owner/displayName").and_then(Value::as_str).map(str::to_string),
        duration: c["audioLength"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: c.pointer("/picture/url").and_then(Value::as_str).map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{base64_decode, decrypt, show_of};

    #[test]
    fn links() {
        let show = |u: &str| show_of(u).map(|(a, b)| format!("{a}/{b}"));
        assert_eq!(show("https://www.mixcloud.com/dholbach/cryptkeeper/").as_deref(), Some("dholbach/cryptkeeper"));
        assert_eq!(show("http://www.mixcloud.com/gillespeterson/caribou-7-inch-vinyl-mix-chat/").as_deref(), Some("gillespeterson/caribou-7-inch-vinyl-mix-chat"));
        assert_eq!(show("https://www.mixcloud.com/dholbach/"), None);
        assert_eq!(show("https://www.mixcloud.com/stream/abc/"), None);
        assert_eq!(show("https://www.mixcloud.com/a%20b/c/"), None);
    }

    #[test]
    fn stream_urls() {
        assert_eq!(base64_decode("aGk=").as_deref(), Some(&b"hi"[..]));
        let hls = "ITItPyZtbmE1OyxrLDssKj87JjBhJCo5fzIsJzE9K2A8KDx4eGMpbidpNmApe3hobi52ZiBkcmkqYHp4fmxiZSF2YWV5YGxjZXYjfHo9dShrLSEqKixqImQ7dA==";
        assert_eq!(decrypt(hls).as_deref(), Some("https://aod.mixcloud.com/secure/hls/6/f/c/d/d610-b93d-40e5-9086-d731038019d9.m4a/index.m3u8"));
        assert_eq!(decrypt("not base64!"), None);
    }
}
