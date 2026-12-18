//! CHZZK video-on-demand replays and uploads (`chzzk.naver.com/video/<no>`). Metadata comes from
//! the public video API; the HLS master comes from NAVER's neonplayer playback endpoint, keyed by
//! the video's `inKey`. Replays without that playback (older `liveRewindPlaybackJson` replays) use
//! the HLS path stored there. Live channels and clips are not supported.
//!
//! Independent implementation; yt-dlp's `chzzk.py` (Unlicense) was read for the endpoints. Verified
//! live on 2026-12-15: `/video/1980` (an upload) and `/video/2458` (a replay) answered the API with
//! `vodStatus: ABR_HLS`, and the neonplayer JSON led to an HLS master with four renditions. Only
//! JSON and manifests were read. The `/video/6325166` replay returned 404, so the fallback path is
//! not verified.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;

pub const NAME: &str = "chzzk";

const REFERER: (&str, &str) = ("Referer", "https://chzzk.naver.com/");

pub fn matches(host: &str) -> bool {
    matches!(host, "chzzk.naver.com" | "www.chzzk.naver.com")
}

/// The numeric video number of a `/video/<no>` page.
fn video_no(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["video", no] if !no.is_empty() && no.bytes().all(|b| b.is_ascii_digit()) => Some(no.to_string()),
        _ => None,
    }
}

/// The HLS master in a neonplayer manifest: the first adaptation set-level `otherAttributes.m3u`.
/// Representation-level entries are variant playlists and are not the master.
fn hls_master(manifest: &Value) -> Option<&str> {
    manifest["period"]
        .as_array()?
        .iter()
        .flat_map(|p| p["adaptationSet"].as_array().into_iter().flatten())
        .find_map(|a| a["otherAttributes"]["m3u"].as_str())
}

fn with_referer(mut f: Format) -> Format {
    f.headers.push((REFERER.0.into(), REFERER.1.into()));
    f
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let no = video_no(url).ok_or("Unsupported CHZZK link: VOD replays (chzzk.naver.com/video/<no>) are supported; clips and live channels are not")?;
    let meta = http.get_json(
        &format!("https://api.chzzk.naver.com/service/v3/videos/{no}"),
        &[REFERER, ("Origin", "https://chzzk.naver.com")],
    )?;
    let c = &meta["content"];
    if c.is_null() {
        return Err("CHZZK says: this video is not available".into());
    }
    let formats = if c["vodStatus"] == "ABR_HLS" {
        let key = c["inKey"].as_str().unwrap_or_default();
        let playback = url::Url::parse_with_params(
            &format!("https://apis.naver.com/neonplayer/vodplay/v1/playback/{}", c["videoId"].as_str().unwrap_or_default()),
            &[("key", key), ("env", "real"), ("lc", "en_US"), ("cpl", "en_US")],
        )
        .map_err(|_| "CHZZK gave no playback id for this video")?;
        let manifest = http.get_json(playback.as_str(), &[REFERER])?;
        let master = hls_master(&manifest).ok_or("CHZZK gave no HLS master for this video")?;
        vec![with_referer(hls_format(master))]
    } else {
        // UNVERIFIED: older replays keep their HLS path in liveRewindPlaybackJson.
        let play: Value = serde_json::from_str(c["liveRewindPlaybackJson"].as_str().unwrap_or("null")).unwrap_or(Value::Null);
        play["media"][0]["path"].as_str().map(|p| vec![with_referer(hls_format(p))]).unwrap_or_default()
    };
    if formats.is_empty() {
        return Err("CHZZK gave no playable formats (the video may be private or expired)".into());
    }
    Ok(Extracted::Media(Media {
        id: no,
        title: c["videoTitle"].as_str().unwrap_or("CHZZK video").to_string(),
        uploader: c["channel"]["channelName"].as_str().map(str::to_string),
        duration: c["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: c["thumbnailImageUrl"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{hls_master, video_no};
    use serde_json::json;

    #[test]
    fn video_numbers() {
        assert_eq!(video_no("https://chzzk.naver.com/video/1980").as_deref(), Some("1980"));
        assert_eq!(video_no("https://chzzk.naver.com/video/1980/extra"), None);
        assert_eq!(video_no("https://chzzk.naver.com/clips/abc"), None);
        assert_eq!(video_no("https://chzzk.naver.com/live/c68b8ef525fb3d2fa146344d84991753"), None);
    }

    #[test]
    fn master_is_adaptation_level_only() {
        let m = json!({"period": [{"adaptationSet": [
            {"representation": [{"baseURL": [{"value": "x"}]}]},
            {"otherAttributes": {"m3u": "https://h/master.m3u8"}, "representation": [{"otherAttributes": {"m3u": "https://h/variant.m3u8"}}]}
        ]}]});
        assert_eq!(hls_master(&m), Some("https://h/master.m3u8"));
        assert_eq!(hls_master(&json!({})), None);
    }
}
