//! Pinterest pins through the public `PinResource` endpoint (no account): uploaded videos
//! (progressive MP4s and an HLS master, also inside story pins), image pins (the original
//! image), and pins that embed another site (handed to that site's extractor).
//!
//! Independent implementation; yt-dlp's `pinterest.py` (Unlicense) was read for the resource
//! call and field names. Verified live on 2026-12-15.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const NAME: &str = "pinterest";

pub fn matches(host: &str) -> bool {
    static HOST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|\.)pinterest\.(?:com|co\.uk|com\.au|com\.mx|co\.kr|co\.at|co\.in|co\.nz|[a-z]{2,4})$").unwrap());
    host == "pin.it" || HOST.is_match(host)
}

pub fn pin_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    Regex::new(r"^/pin/(?:[\w-]+--)?(\d+)").unwrap().captures(u.path()).map(|c| c[1].to_string())
}

fn video_formats(list: &Value) -> (Vec<Format>, Option<u64>) {
    let mut formats: Vec<Format> = Vec::new();
    let mut duration = None;
    for (fid, f) in list.as_object().into_iter().flatten() {
        let Some(u) = f["url"].as_str() else { continue };
        if formats.iter().any(|x| x.url == u) {
            continue;
        }
        duration = duration.or(f["duration"].as_f64().map(|ms| (ms / 1000.0).round() as u64));
        if fid.to_ascii_lowercase().contains("hls") || u.contains(".m3u8") {
            formats.push(hls_format(u));
        } else {
            let mut x = file_format(fid, u, "mp4");
            x.height = f["height"].as_u64().map(|h| h as u32);
            formats.push(x);
        }
    }
    (formats, duration)
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let mut url = url.to_string();
    if pin_id(&url).is_none() {
        // pin.it/<code> short links redirect to the pin.
        url = http.open(&url, &[], Some((0, Some(0))))?.final_url;
    }
    let id = pin_id(&url).ok_or("Unsupported Pinterest link: expected a pin (…/pin/<id>/)")?;
    let data = json!({"options": {"field_set_key": "unauth_react_main_pin", "id": id}}).to_string();
    let api = format!("https://www.pinterest.com/resource/PinResource/get/?data={}", url::form_urlencoded::byte_serialize(data.as_bytes()).collect::<String>());
    let r = http.get_json(&api, &[("X-Pinterest-PWS-Handler", "www/[username].js")]).map_err(|e| format!("Pinterest pin not found or private ({e})"))?;
    let d = r.pointer("/resource_response/data").filter(|d| d.is_object()).ok_or("Pinterest pin not found or private")?;
    // A pin of another site's video (YouTube, Vimeo …) goes to that extractor.
    if let Some(src) = d.pointer("/embed/src").and_then(Value::as_str) {
        if !d["domain"].as_str().unwrap_or("").eq_ignore_ascii_case("uploaded by user") {
            return super::extract(http, src, opts);
        }
    }
    let list = d.pointer("/videos/video_list").filter(|v| v.is_object()).or_else(|| {
        d.pointer("/story_pin_data/pages")?.as_array()?.iter().flat_map(|p| p["blocks"].as_array().into_iter().flatten()).find_map(|b| b.pointer("/video/video_list").filter(|v| v.is_object()))
    });
    let (mut formats, duration) = list.map(video_formats).unwrap_or_default();
    if formats.is_empty() {
        if let Some(img) = d.pointer("/images/orig/url").and_then(Value::as_str) {
            let ext = ytdlp_utils::determine_ext(img, "jpg");
            formats.push(file_format("image", img, &ext));
        }
    }
    if formats.is_empty() {
        return Err("This Pinterest pin has no video or image".into());
    }
    let title = ["title", "grid_title", "seo_title"].iter().find_map(|k| d[*k].as_str().map(str::trim).filter(|t| !t.is_empty())).map(str::to_string);
    Ok(Extracted::Media(Media {
        title: title.unwrap_or_else(|| format!("Pinterest pin {id}")),
        id: id.clone(),
        uploader: d.pointer("/closeup_attribution/full_name").or(d.pointer("/pinner/full_name")).and_then(Value::as_str).map(str::to_string),
        duration,
        extractor: NAME.into(),
        webpage_url: format!("https://www.pinterest.com/pin/{id}/"),
        thumbnail: d.pointer("/images/orig/url").and_then(Value::as_str).map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn ids_and_hosts() {
        assert_eq!(super::pin_id("https://www.pinterest.com/pin/664281013778109217/").as_deref(), Some("664281013778109217"));
        assert_eq!(super::pin_id("https://www.pinterest.ca/pin/some-title--441282463481903715/").as_deref(), Some("441282463481903715"));
        assert!(super::matches("www.pinterest.co.uk") && super::matches("in.pinterest.com") && super::matches("pin.it"));
        assert!(!super::matches("notpinterest.example"));
    }

    #[test]
    fn per_rendition_heights() {
        let list = json!({
            "V_EXP3": {"url": "https://v1.pinimg.com/videos/mc/expMp4/a_t1.mp4", "height": 960, "duration": 14900},
            "V_EXP7": {"url": "https://v1.pinimg.com/videos/mc/720p/a.mp4", "height": 1138, "duration": 14900}
        });
        let (formats, duration) = super::video_formats(&list);
        assert_eq!(duration, Some(15));
        assert_eq!(formats.iter().find(|f| f.id == "V_EXP3").and_then(|f| f.height), Some(960));
        assert_eq!(formats.iter().find(|f| f.id == "V_EXP7").and_then(|f| f.height), Some(1138));
    }
}
