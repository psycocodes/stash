//! ShemarooMe free (AVOD) titles: movies (`shemaroome.com/movies/<slug>`) and show episodes
//! (`shemaroome.com/shows/<show>/<episode>`), as an HLS master.
//!
//! The page carries the title and catalogue ids as hidden inputs. `POST /users/user_all_lists`
//! answers (no sign-in for free titles) with the HLS URL AES-128-CBC encrypted (zero IV) under a
//! key sent in the same response, plus a `stream_key` that the CDN wants as a request header on
//! every playlist and segment. Premium titles answer `status: false` and fail with that reason.
//!
//! Independent implementation; yt-dlp's `shemaroome.py` (Unlicense) was read for the endpoint and
//! the cipher, without its (unused here) sign-in paths. Verified live on 2026-12-16: see the SITES
//! line in `mod.rs` and the E1 report for what was downloaded.

use super::mediafire::base64_decode;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use regex::Regex;
use std::sync::LazyLock;
use ytdlp_utils::unescape_html;

pub const NAME: &str = "shemaroome";

static OG_IMAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<meta\s+property="og:image"\s+content="(https://[^"]+)""#).expect("valid regex"));
static PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^/(?:movies|shows)/([^/?#]+(?:/[^/?#]+)?)/?$").expect("valid regex"));

pub fn matches(host: &str) -> bool {
    matches!(host, "shemaroome.com" | "www.shemaroome.com")
}

/// `dil-hai-tumhaara`, or `<show>_<episode>` for a show episode.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let c = PATH.captures(u.path())?;
    Some(c[1].replace('/', "_"))
}

/// The value of the hidden input `<input … id="<id>" value="…">`.
fn hidden(html: &str, id: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"id="{}"\s+value="([^"]*)""#, regex::escape(id))).ok()?;
    let v = unescape_html(re.captures(html)?.get(1)?.as_str());
    (!v.trim().is_empty()).then_some(v)
}

/// The HLS URL from the answer's AES-128-CBC blob (zero IV, PKCS#7); only `https://` results count.
fn decrypt_url(blob_b64: &str, key_b64: &str) -> Option<String> {
    use aws_lc_rs::cipher::{DecryptionContext, PaddedBlockDecryptingKey, UnboundCipherKey, AES_128};
    let (mut data, key) = (base64_decode(blob_b64)?, base64_decode(key_b64)?);
    let dk = UnboundCipherKey::new(&AES_128, &key).and_then(PaddedBlockDecryptingKey::cbc_pkcs7).ok()?;
    let n = dk.decrypt(&mut data, DecryptionContext::Iv128([0u8; 16].into())).ok()?.len();
    data.truncate(n);
    let url = String::from_utf8(data).ok()?;
    let url = url.trim();
    url.starts_with("https://").then(|| url.to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported ShemarooMe link: expected shemaroome.com/movies/<title> or /shows/<show>/<episode>")?;
    let page = http.get(url, &[])?;
    if page.status >= 400 {
        return Err(format!("ShemarooMe returned HTTP {} for this link", page.status));
    }
    let field = |k: &str| hidden(&page.body, k).ok_or_else(|| format!("ShemarooMe page has no {k}"));
    let title = field("ma_title")?;
    let body = format!(
        "catalog_id={}&content_id={}&category={}&content_def={}",
        field("catalog_id")?,
        field("content_id")?,
        field("item_category")?,
        field("content_definition")?
    );
    let r = http.post("https://www.shemaroome.com/users/user_all_lists", &[("Content-Type", "application/x-www-form-urlencoded")], &body)?;
    if r.status >= 400 {
        return Err(format!("ShemarooMe returned HTTP {} for the stream request", r.status));
    }
    let d: serde_json::Value = serde_json::from_str(&r.body).map_err(|e| format!("ShemarooMe sent an unreadable stream answer: {e}"))?;
    from_answer(&d, id, title, url, OG_IMAGE.captures(&page.body).map(|c| unescape_html(&c[1])))
}

fn from_answer(d: &serde_json::Value, id: String, title: String, url: &str, thumbnail: Option<String>) -> Result<Extracted, String> {
    if d["status"].as_bool() != Some(true) {
        return Err("This ShemarooMe title is premium (sign-in and subscription needed)".into());
    }
    let m3u8 = decrypt_url(d["new_play_url"].as_str().unwrap_or(""), d["key"].as_str().unwrap_or(""))
        .ok_or("ShemarooMe stream URL could not be decrypted")?;
    let mut f = super::hls_format(&m3u8);
    if let Some(k) = d["stream_key"].as_str().filter(|k| !k.is_empty()) {
        f.headers.push(("stream_key".into(), k.into()));
    }
    let subtitles = d["subtitle"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| if s.starts_with("//") { format!("https:{s}") } else { s.to_string() })
        .filter(|s| s.starts_with("https://"))
        .map(|s| Subtitle { lang: "en".into(), name: "English".into(), ext: ytdlp_utils::determine_ext(&s, "srt"), url: s, auto: false })
        .into_iter()
        .collect();
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail,
        formats: vec![f],
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{decrypt_url, from_answer, hidden, matches, video_id};
    use crate::model::{Extracted, Protocol};
    use serde_json::json;

    // Encrypted with `openssl enc -aes-128-cbc -K <key> -iv 0` from a made-up URL on example.net.
    const BLOB: &str = "8ftQP8VT9NFRnamQhES3OmPXYcPqrKqMi/YUpJEihhnV+iZcUGXYCWdu4R2G4SlU";
    const KEY: &str = "ABEiM0RVZneImaq7zN3u/w==";

    #[test]
    fn hosts_and_ids() {
        assert!(matches("www.shemaroome.com") && matches("shemaroome.com") && !matches("shemaroome.com.evil.example"));
        assert_eq!(video_id("https://www.shemaroome.com/movies/dil-hai-tumhaara").as_deref(), Some("dil-hai-tumhaara"));
        assert_eq!(video_id("https://www.shemaroome.com/shows/jurm-aur-jazbaat/laalach?x=1").as_deref(), Some("jurm-aur-jazbaat_laalach"));
        assert_eq!(video_id("https://www.shemaroome.com/shows"), None);
        assert_eq!(video_id("https://www.shemaroome.com/movies/a/b/c"), None);
    }

    #[test]
    fn hidden_inputs() {
        let html = r#"<input type="hidden" id="ma_title" value="Dil &amp; Jaan"><input id="content_id" value="">"#;
        assert_eq!(hidden(html, "ma_title").as_deref(), Some("Dil & Jaan"));
        assert_eq!(hidden(html, "content_id"), None);
        assert_eq!(hidden(html, "catalog_id"), None);
    }

    #[test]
    fn decrypts_and_builds() {
        assert_eq!(decrypt_url(BLOB, KEY).as_deref(), Some("https://example.net/vod/master.m3u8"));
        assert_eq!(decrypt_url(BLOB, "AAAAAAAAAAAAAAAAAAAAAA=="), None);
        assert_eq!(decrypt_url("!!", KEY), None);
        let d = json!({"status": true, "new_play_url": BLOB, "key": KEY, "stream_key": "tok*sig", "subtitle": "//cdn.example.net/x/a.srt"});
        let Extracted::Media(m) = from_answer(&d, "t".into(), "T".into(), "https://www.shemaroome.com/movies/t", None).unwrap() else { panic!() };
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!(m.formats[0].url, "https://example.net/vod/master.m3u8");
        assert_eq!(m.formats[0].headers, vec![("stream_key".to_string(), "tok*sig".to_string())]);
        assert_eq!((m.subtitles[0].url.as_str(), m.subtitles[0].ext.as_str()), ("https://cdn.example.net/x/a.srt", "srt"));
    }

    #[test]
    fn premium_fails_plainly() {
        let e = from_answer(&json!({"status": false}), "t".into(), "T".into(), "u", None).unwrap_err();
        assert!(e.contains("premium"), "{e}");
    }
}
