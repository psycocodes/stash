//! Cloudflare Stream videos by id: the public HLS manifest at `<domain>/<id>/manifest/video.m3u8`.
//! Accepts `watch|iframe|customer-<x>.cloudflarestream.com/<id>[/iframe]`, the player script URL
//! `embed.cloudflarestream.com/embed/<x>.js?video=<id>` and the `videodelivery.net` /
//! `bytehighway.net` aliases. The id is 32 hex digits or a signed-URL token (a JWT whose `sub`
//! claim is the video id); the token is passed on to the manifest URL as is.
//! The title is the id: the manifest carries no metadata. The DASH manifest is not used.
//!
//! Independent implementation; yt-dlp's `cloudflarestream.py` (Unlicense) was read for the host
//! list, the id forms and the manifest path. Verified live on 2026-12-16 (see `SITES`).

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "cloudflarestream";

const ID: &str = r"[\da-f]{32}|eyJ[\w-]+\.[\w-]+\.[\w-]+";

/// `<id>` as the first path segment (watch/iframe/customer hosts).
static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"^/({ID})(?:/|$)")).unwrap());
/// `/embed/<x>.js?...video=<id>` (the player script).
static SCRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/embed/[^/?#]+\.js$").unwrap());
static VIDEO_PARAM: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"^(?:{ID})$")).unwrap());
/// `<script src=".../embed/<x>.js?video=<id>">` and `<iframe src="https://<sub>.<domain>/<32 hex>">`.
static EMBED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?i)<script[^>]+\bsrc=["'](?:https?:)?//(?:(?:embed\.|(?:watch|iframe|customer-\w+)\.)?)(cloudflarestream\.com|videodelivery\.net|bytehighway\.net)/embed/[^/?#"']+\.js\?(?:[^#"']*&(?:amp;)?)?video=({ID})|<iframe[^>]+\bsrc=["']https?://(?:watch\.|iframe\.|customer-\w+\.)?(cloudflarestream\.com|videodelivery\.net|bytehighway\.net)/([\da-f]{{32}})"#
    ))
    .unwrap()
});

pub fn matches(host: &str) -> bool {
    ["cloudflarestream.com", "videodelivery.net", "bytehighway.net"].iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

/// Canonical `https://<domain>/<id>` URLs for the Cloudflare Stream players on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in EMBED.captures_iter(html) {
        let (domain, id) = match (c.get(1), c.get(2)) {
            (Some(d), Some(i)) => (d.as_str(), i.as_str()),
            _ => (&c[3], &c[4]),
        };
        let url = format!("https://{}/{id}", manifest_domain(domain));
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// Only `bytehighway.net` keeps its own domain; every other alias serves from `cloudflarestream.com`.
fn manifest_domain(domain: &str) -> &'static str {
    if domain == "bytehighway.net" { "bytehighway.net" } else { "cloudflarestream.com" }
}

/// The video token and the domain its manifest lives on.
fn video_ref(url: &str) -> Option<(String, &'static str)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?;
    if !matches(host) {
        return None;
    }
    let id = if SCRIPT.is_match(u.path()) {
        u.query_pairs().find(|(k, v)| k == "video" && VIDEO_PARAM.is_match(v))?.1.into_owned()
    } else {
        PATH.captures(u.path())?[1].to_string()
    };
    let domain = if host == "bytehighway.net" || host.ends_with(".bytehighway.net") { "bytehighway.net" } else { "cloudflarestream.com" };
    Some((id, domain))
}

/// A signed-URL token's `sub` claim is the video id.
fn token_subject(token: &str) -> Option<String> {
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for c in token.split('.').nth(1)?.bytes().filter(|&c| c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    serde_json::from_slice::<serde_json::Value>(&out).ok()?["sub"].as_str().map(str::to_string)
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (token, domain) = video_ref(url).ok_or_else(|| {
        format!("Unsupported Cloudflare Stream link: {url}. Use watch.cloudflarestream.com/<id> or the player script URL with ?video=<id>")
    })?;
    let id = if token.contains('.') { token_subject(&token).ok_or("This Cloudflare Stream token is not a valid signed URL token")? } else { token.clone() };
    let base = format!("https://{domain}/{token}/");
    let manifest = format!("{base}manifest/video.m3u8");
    let page = http.get(&manifest, &[])?;
    if page.status >= 400 || !page.body.starts_with("#EXTM3U") {
        return Err(format!("Cloudflare Stream has no public video {id} (private, deleted or not ready; HTTP {})", page.status));
    }
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: id,
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: Some(format!("{base}thumbnails/thumbnail.jpg")),
        formats: vec![hls_format(&manifest)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, matches, token_subject, video_ref};

    const ID: &str = "31c9291ab41fac05471db4e73aa11717";

    #[test]
    fn links() {
        let script = format!("https://embed.cloudflarestream.com/embed/we4g.fla9.latest.js?video={ID}");
        assert_eq!(video_ref(&script), Some((ID.into(), "cloudflarestream.com")));
        assert_eq!(video_ref(&format!("https://watch.cloudflarestream.com/{ID}")), Some((ID.into(), "cloudflarestream.com")));
        assert_eq!(video_ref(&format!("https://customer-aw5py76sw8wyqzmh.cloudflarestream.com/{ID}/iframe")), Some((ID.into(), "cloudflarestream.com")));
        assert_eq!(video_ref(&format!("https://cloudflarestream.com/{ID}/manifest/video.mpd")), Some((ID.into(), "cloudflarestream.com")));
        assert_eq!(video_ref(&format!("https://embed.videodelivery.net/embed/r4xu.fla9.latest.js?video={ID}")), Some((ID.into(), "cloudflarestream.com")));
        assert_eq!(video_ref(&format!("https://bytehighway.net/{ID}")), Some((ID.into(), "bytehighway.net")));
        assert_eq!(video_ref("https://www.cloudflarestream.com/pricing"), None);
        assert_eq!(video_ref(&format!("https://example.com/{ID}")), None);
        assert!(matches("watch.cloudflarestream.com") && !matches("notcloudflarestream.com"));
    }

    #[test]
    fn signed_token_subject() {
        // header.{"sub":"88d4108a3642073eabaaf87da182d263"}.signature
        let t = "eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiI4OGQ0MTA4YTM2NDIwNzNlYWJhYWY4N2RhMTgyZDI2MyJ9.sig";
        assert_eq!(token_subject(t).as_deref(), Some("88d4108a3642073eabaaf87da182d263"));
        assert_eq!(video_ref(&format!("https://watch.cloudflarestream.com/{t}")).map(|r| r.0), Some(t.into()));
    }

    #[test]
    fn embeds() {
        let html = format!(
            r#"<script data-cfasync="false" defer type="text/javascript" src="https://embed.cloudflarestream.com/embed/we4g.fla9.latest.js?video={ID}"></script>
            <iframe src="https://customer-abc123.cloudflarestream.com/2463f6d3e06fa29710a337f5f5389fd8/iframe?poster=x"></iframe>
            <script src="//embed.cloudflarestream.com/embed/we4g.fla9.latest.js?video={ID}"></script>"#
        );
        assert_eq!(find_embeds(&html), vec![format!("https://cloudflarestream.com/{ID}"), "https://cloudflarestream.com/2463f6d3e06fa29710a337f5f5389fd8".to_string()]);
    }
}
