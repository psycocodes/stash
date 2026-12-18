//! NRK TV programmes (`tv.nrk.no/program/<id>`, `tv.nrk.no/serie/<show>/…/<id>`) and nrk.no video clips
//! (`nrk.no/video/<slug>_<digits>`): the playback manifest and metadata from NRK's public playback API
//! (`psapi.nrk.no`). HLS masters are listed and the downloader picks the variant; the plain MP3 asset is listed
//! for audio programmes. Encrypted assets are skipped. Items NRK keeps for Norway fail with its geo message.
//! Radio and livestreams are not supported.
//!
//! Independent implementation; yt-dlp's `nrk.py` (Unlicense) was read for the psapi endpoints, the Accept
//! header and the `adap` query handling. Verified live on 2026-12-15 with yt-dlp's test programme
//! `MDDP12000117` (an open, world-playable item) and with the nrk.no clip `150533`: manifest, metadata and
//! the HLS master answer 200 without a query string. No media body was downloaded.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::Value;
use ytdlp_utils::{determine_ext, parse_duration};

pub const NAME: &str = "nrk";

/// psapi answers 400 without this media type.
const HEADERS: &[(&str, &str)] = &[("Accept", "application/vnd.nrk.psapi+json; version=9; player=tv-player; device=player-core")];

pub fn matches(host: &str) -> bool {
    matches!(host, "tv.nrk.no" | "nrk.no" | "www.nrk.no")
}

/// `(kind, id)` for the psapi path: a programme (`program`, the id is four letters and eight digits such as
/// `MDDP12000117`) or an nrk.no clip (`clip`, `/video/<slug>_<digits>`).
fn media_id(url: &str) -> Option<(&'static str, String)> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if matches!(u.host_str(), Some("nrk.no" | "www.nrk.no")) {
        // `/video/<slug>_<digits>` or the older `/video/PS*<digits>`
        let last = segs.last()?;
        let digits = last.strip_prefix("PS*").or_else(|| Some(last.rsplit_once('_')?.1))?;
        return (segs.first() == Some(&"video") && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| ("clip", digits.to_string()));
    }
    segs.iter().find(|s| {
        let b = s.as_bytes();
        b.len() == 12 && b[..4].iter().all(u8::is_ascii_alphabetic) && b[4..].iter().all(u8::is_ascii_digit)
    }).map(|s| ("program", s.to_ascii_uppercase()))
}

/// `adap` narrows the variants psapi lists; the downloader wants the full set.
fn without_adap(u: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(u) else { return u.to_string() };
    let keep: Vec<(String, String)> = parsed.query_pairs().filter(|(k, _)| k != "adap").map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    parsed.set_query(None);
    if !keep.is_empty() {
        parsed.query_pairs_mut().extend_pairs(keep);
    }
    parsed.to_string()
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (kind, id) = match media_id(url) {
        m @ Some(_) => m,
        // `/serie/<show>/sesong/<n>/episode/<n>` redirects to a URL that carries the programme id.
        None if url.contains("tv.nrk.no/serie/") => media_id(&http.get(url, &[])?.final_url),
        None => None,
    }
    .ok_or("Unsupported NRK link: expected a TV programme or nrk.no video page")?;
    let manifest = http
        .get_json(&format!("https://psapi.nrk.no/playback/manifest/{kind}/{id}?preferredCdn=akamai"), HEADERS)
        .map_err(|e| format!("NRK says: {e}"))?;
    if manifest["playability"].as_str() != Some("playable") {
        let np = &manifest["nonPlayable"];
        let kind = np["messageType"].as_str().unwrap_or("");
        if kind.contains("IsGeoBlocked") || np.pointer("/usageRights/isGeoBlocked").and_then(Value::as_bool) == Some(true) {
            return Err("This NRK programme is only available in Norway".into());
        }
        let msg = np["endUserMessage"].as_str().filter(|s| !s.is_empty()).unwrap_or("this programme cannot be played");
        return Err(format!("NRK says: {msg}"));
    }
    let playable = &manifest["playable"];

    let mut formats = Vec::new();
    for a in playable["assets"].as_array().into_iter().flatten() {
        if a["encrypted"].as_bool() == Some(true) {
            continue;
        }
        let Some(u) = a["url"].as_str().filter(|u| u.starts_with("https://")) else { continue };
        let fmt = a["format"].as_str().unwrap_or("").to_ascii_lowercase();
        if fmt == "hls" || determine_ext(u, "") == "m3u8" {
            formats.push(hls_format(&without_adap(u)));
        } else if fmt == "mp3" {
            formats.push(file_format("mp3", u, "mp3"));
        }
    }
    if formats.is_empty() {
        return Err("NRK has no playable streams for this programme".into());
    }

    let meta = http
        .get_json(&format!("https://psapi.nrk.no/playback/metadata/{kind}/{id}"), HEADERS)
        .map_err(|e| format!("NRK says: {e}"))?;
    let preplay = &meta["preplay"];
    let title = preplay["titles"]["title"].as_str().ok_or("NRK gave no title")?;
    let subtitles = playable["subtitles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let url = s["webVtt"].as_str().filter(|u| u.starts_with("https://"))?;
            let lang = s["language"].as_str().unwrap_or("nb");
            let name = match s["type"].as_str() {
                Some(t) if !t.is_empty() => format!("{lang}-{t}"),
                _ => lang.to_string(),
            };
            Some(Subtitle { lang: lang.into(), name, url: url.into(), ext: "vtt".into(), auto: false })
        })
        .collect();

    Ok(Extracted::Media(Media {
        id,
        title: title.to_string(),
        uploader: None,
        duration: playable["duration"].as_str().and_then(parse_duration).map(|s| s as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: preplay.pointer("/poster/images/0/url").and_then(Value::as_str).map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{media_id, without_adap};

    #[test]
    fn ids_and_adap() {
        assert_eq!(media_id("https://tv.nrk.no/program/MDDP12000117"), Some(("program", "MDDP12000117".into())));
        assert_eq!(media_id("https://tv.nrk.no/serie/20-spoersmaal-tv/MUHH48000314/23-05-2014"), Some(("program", "MUHH48000314".into())));
        assert_eq!(media_id("https://tv.nrk.no/serie/anno/KMTE50001317/sesong-3/episode-13"), Some(("program", "KMTE50001317".into())));
        assert_eq!(media_id("https://tv.nrk.no/serie/hellums-kro/sesong/1/episode/2"), None);
        assert_eq!(media_id("https://tv.nrk.no/program/mdfp15000514"), Some(("program", "MDFP15000514".into())));
        assert_eq!(media_id("https://www.nrk.no/video/dompap-og-andre-fugler-i-piip-show_150533"), Some(("clip", "150533".into())));
        assert_eq!(media_id("http://www.nrk.no/video/PS*150533"), Some(("clip", "150533".into())));
        assert_eq!(media_id("https://www.nrk.no/video/humor/kommentatorboksen-reiser-til-sjos_d1fda11f-a4ad-437a-a374-0398bc84e999"), None);
        assert_eq!(without_adap("https://x.example/cmaf.m3u8?adap=large_h265&s=0"), "https://x.example/cmaf.m3u8?s=0");
        assert_eq!(without_adap("https://x.example/cmaf.m3u8?adap=large_h265"), "https://x.example/cmaf.m3u8");
    }
}
