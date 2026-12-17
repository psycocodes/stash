//! Wikimedia Commons (`commons.wikimedia.org/wiki/File:<name>`, `commons.m.wikimedia.org`)
//! via the MediaWiki `videoinfo` API (`commons.wikimedia.org/w/api.php`).
//!
//! Returns the original upload (`source`), transcoded derivatives (when offered), and any
//! `timedtext` subtitles (WebVTT/SRT). Follows Wikimedia's Robot Policy by sending an explicit
//! application `User-Agent` instead of a spoofed browser UA.
//!
//! Independent implementation; yt-dlp's `wikimedia.py` (Unlicense) was read for the API query
//! parameters, `User-Agent` policy and `videoinfo` fields.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::Value;
use ytdlp_utils::{clean_html, determine_ext, mimetype2ext, parse_codecs};

pub const NAME: &str = "wikimedia";

/// Wikimedia's Robot Policy blocks fake browser UAs with HTTP 403 on some paths and asks for an
/// identifying application User-Agent.
pub(crate) const USER_AGENT: &str = concat!("download-engine/", env!("CARGO_PKG_VERSION"), " (media downloader)");

pub fn matches(host: &str) -> bool {
    matches!(host, "commons.wikimedia.org" | "commons.m.wikimedia.org")
}

/// Percent-decode `%XX` byte sequences without altering `+` (MediaWiki titles keep literal `+`).
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(b) = u8::from_str_radix(hex, 16)
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// File title (without `File:` prefix, percent-decoded) from `commons.wikimedia.org/wiki/File:<id>`.
pub fn file_name(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let raw = u.path().strip_prefix("/wiki/File:")?;
    let name = raw.split('/').next().unwrap_or("").trim();
    (!name.is_empty()).then(|| percent_decode(name))
}

fn parse_type(mime_and_codecs: &str) -> (Option<String>, Option<String>, Option<String>) {
    if mime_and_codecs.is_empty() {
        return (None, None, None);
    }
    let (mime, rest) = mime_and_codecs.split_once(';').map_or((mime_and_codecs, ""), |(a, b)| (a.trim(), b));
    let ext = Some(mimetype2ext(mime));
    let codecs_str = rest
        .split(';')
        .find_map(|p| {
            let p = p.trim();
            p.strip_prefix("codecs=").map(|v| v.trim().trim_matches('"'))
        })
        .unwrap_or("");
    if codecs_str.is_empty() {
        return (ext, None, None);
    }
    let parsed = parse_codecs(codecs_str);
    let get = |k: &str| {
        parsed
            .iter()
            .find(|(key, _)| *key == k)
            .and_then(|(_, val)| val.as_deref())
            .filter(|&v| v != "none")
            .map(str::to_string)
    };
    (ext, get("vcodec"), get("acodec"))
}

fn parse_videoinfo(display_id: &str, url: &str, data: &Value) -> Result<Media, String> {
    let pages = data["query"]["pages"]
        .as_object()
        .ok_or("Wikimedia Commons returned no page data")?;
    let (page_key, page) = pages.iter().next().ok_or("Wikimedia Commons returned no matching file")?;
    if page.get("missing").is_some() || page_key == "-1" {
        return Err(format!("Wikimedia Commons has no file named {display_id}"));
    }
    let vi = page["videoinfo"]
        .as_array()
        .and_then(|a| a.first())
        .ok_or_else(|| format!("Wikimedia Commons has no media info for {display_id}"))?;

    let ua_header = vec![("User-Agent".to_string(), USER_AGENT.to_string())];
    let mut formats = Vec::new();
    let media_type = vi["mediatype"].as_str().unwrap_or("");
    let source_mime = vi["mime"].as_str().unwrap_or("");

    if let Some(src) = vi["url"].as_str().filter(|u| u.starts_with("http")) {
        let mut ext = determine_ext(src, "");
        if ext.is_empty() && !source_mime.is_empty() {
            ext = mimetype2ext(source_mime);
        }
        if ext.is_empty() {
            ext = "bin".into();
        }
        let mut f = file_format("source", src, &ext);
        if media_type == "AUDIO" || source_mime.starts_with("audio/") {
            f.vcodec = None;
            f.acodec = Some(ext.clone());
        } else if media_type == "VIDEO" || source_mime.starts_with("video/") {
            f.height = vi["height"].as_u64().map(|h| h as u32).filter(|&h| h > 0);
        }
        f.filesize = vi["size"].as_u64();
        f.headers = ua_header.clone();
        formats.push(f);
    }

    for (idx, d) in vi["derivatives"].as_array().into_iter().flatten().enumerate() {
        let Some(src) = d["src"].as_str().filter(|u| u.starts_with("http")) else {
            continue;
        };
        let (mime_ext, vcodec, acodec) = parse_type(d["type"].as_str().unwrap_or(""));
        let ext = mime_ext.filter(|e| !e.is_empty()).unwrap_or_else(|| determine_ext(src, "webm"));
        let height = d["height"].as_u64().map(|h| h as u32).filter(|&h| h > 0);
        let id = height.map_or_else(|| format!("deriv-{idx}"), |h| format!("{h}p-{ext}"));
        let mut f = file_format(&id, src, &ext);
        f.height = height;
        f.bitrate = d["bandwidth"].as_u64();
        f.preferred = false;
        if vcodec.is_some() || acodec.is_some() {
            f.vcodec = vcodec;
            f.acodec = acodec;
        } else if d["type"].as_str().is_some_and(|t| t.starts_with("audio/")) {
            f.vcodec = None;
        }
        f.headers = ua_header.clone();
        formats.push(f);
    }

    if formats.is_empty() {
        return Err(format!("Wikimedia Commons gave no downloadable URL for {display_id}"));
    }

    let subtitles = vi["timedtext"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let sub_url = s["src"].as_str().filter(|u| u.starts_with("http"))?;
            let lang = s["srclang"].as_str().filter(|l| !l.is_empty()).unwrap_or("und").to_string();
            let raw_name = s["label"].as_str().unwrap_or(&lang);
            let name = raw_name.replace(['\u{202a}', '\u{202c}'], "").trim().to_string();
            let ext = s["type"]
                .as_str()
                .map(mimetype2ext)
                .filter(|e| !e.is_empty())
                .unwrap_or_else(|| "vtt".into());
            Some(Subtitle {
                lang: lang.clone(),
                name: if name.is_empty() { lang } else { name },
                url: sub_url.to_string(),
                ext,
                auto: false,
            })
        })
        .collect();

    let id = page["pageid"]
        .as_u64()
        .map(|n| n.to_string())
        .unwrap_or_else(|| display_id.to_string());
    let title = vi
        .pointer("/extmetadata/ObjectName/value")
        .and_then(Value::as_str)
        .map(clean_html)
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| display_id.replace('_', " "));
    let uploader = vi["user"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let duration = vi["duration"].as_f64().filter(|&d| d > 0.0).map(|d| d.round() as u64);
    let webpage_url = vi["descriptionurl"].as_str().filter(|u| u.starts_with("http")).unwrap_or(url).to_string();

    Ok(Media {
        id,
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail: None,
        formats,
        subtitles,
        filename: None, live: false,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let display_id = file_name(url).ok_or("Unsupported Wikimedia Commons link: expected commons.wikimedia.org/wiki/File:<name>")?;
    let mut api = url::Url::parse("https://commons.wikimedia.org/w/api.php").unwrap();
    api.query_pairs_mut()
        .append_pair("action", "query")
        .append_pair("format", "json")
        .append_pair("titles", &format!("File:{display_id}"))
        .append_pair("prop", "videoinfo")
        .append_pair("viprop", "timestamp|user|url|size|mime|mediatype|derivatives|timedtext|extmetadata");
    let data = http
        .get_json(api.as_str(), &[("User-Agent", USER_AGENT)])
        .map_err(|e| format!("Wikimedia Commons API error: {e}"))?;
    Ok(Extracted::Media(parse_videoinfo(&display_id, url, &data)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_parsing() {
        assert_eq!(
            file_name("https://commons.wikimedia.org/wiki/File:Die_Temperaturkurve_der_Erde_(ZDF,_Terra_X)_720p_HD_50FPS.webm").as_deref(),
            Some("Die_Temperaturkurve_der_Erde_(ZDF,_Terra_X)_720p_HD_50FPS.webm")
        );
        assert_eq!(
            file_name("https://commons.wikimedia.org/wiki/File:Two-toed_sloth_rail_walking_%E4%BA%8C%E8%B6%BE%E6%A8%B9%E7%8D%BA%E7%88%AC%E8%A1%8C_(HD).webm").as_deref(),
            Some("Two-toed_sloth_rail_walking_二趾樹獺爬行_(HD).webm")
        );
        assert_eq!(file_name("https://commons.wikimedia.org/wiki/Main_Page"), None);
    }

    #[test]
    fn parses_videoinfo_fixture() {
        let json: Value = serde_json::from_str(
            r#"{
                "query": {
                    "pages": {
                        "83227919": {
                            "pageid": 83227919,
                            "title": "File:Test.webm",
                            "videoinfo": [{
                                "user": "ZDF Terra X Redaktion",
                                "size": 48727669,
                                "width": 1920,
                                "height": 1080,
                                "duration": 45.327,
                                "mediatype": "VIDEO",
                                "mime": "video/webm",
                                "url": "https://upload.wikimedia.org/wikipedia/commons/d/d7/Test.webm",
                                "descriptionurl": "https://commons.wikimedia.org/wiki/File:Test.webm",
                                "extmetadata": {
                                    "ObjectName": {"value": "Die Temperaturkurve der Erde"}
                                },
                                "derivatives": [
                                    {"src": "https://upload.wikimedia.org/t/480p.webm", "type": "video/webm; codecs=\"vp9, opus\"", "width": 854, "height": 480, "bandwidth": 500000},
                                    {"src": "https://upload.wikimedia.org/t/360p.mov", "type": "video/quicktime; codecs=\"mp4v\"", "width": 640, "height": 360}
                                ],
                                "timedtext": [
                                    {"src": "https://commons.wikimedia.org/w/api.php?action=timedtext&lang=de", "type": "text/vtt", "srclang": "de", "label": "Deutsch \u202a(de)\u202c"}
                                ]
                            }]
                        }
                    }
                }
            }"#,
        )
        .unwrap();
        let m = parse_videoinfo("Test.webm", "https://commons.wikimedia.org/wiki/File:Test.webm", &json).unwrap();
        assert_eq!(m.id, "83227919");
        assert_eq!(m.title, "Die Temperaturkurve der Erde");
        assert_eq!(m.uploader.as_deref(), Some("ZDF Terra X Redaktion"));
        assert_eq!(m.duration, Some(45));
        assert_eq!(m.formats.len(), 3);
        assert_eq!(m.formats[0].id, "source");
        assert_eq!(m.formats[0].height, Some(1080));
        assert_eq!(m.formats[0].filesize, Some(48727669));
        assert_eq!(m.formats[1].vcodec.as_deref(), Some("vp9"));
        assert_eq!(m.formats[1].acodec.as_deref(), Some("opus"));
        assert_eq!(m.formats[2].ext, "mov");
        assert_eq!(m.formats[2].acodec, None);
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].lang, "de");
        assert_eq!(m.subtitles[0].name, "Deutsch (de)");
        assert_eq!(m.subtitles[0].ext, "vtt");
    }

    #[test]
    fn missing_file_errors() {
        let json: Value = serde_json::from_str(r#"{"query":{"pages":{"-1":{"missing":""}}}}"#).unwrap();
        let err = parse_videoinfo("Nope.webm", "https://commons.wikimedia.org/wiki/File:Nope.webm", &json).unwrap_err();
        assert!(err.contains("no file named"));
    }
}
