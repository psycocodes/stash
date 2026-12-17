//! PBS (`pbs.org`, `video.pbs.org`, `player.pbs.org`, `pbskids.org`, and PBS member stations):
//! videos, multi-part tabbed playlists, and PBS Kids episodes.
//!
//! US-only service: this extractor is built from yt-dlp's `pbs.py` logic and verified with
//! offline fixtures only (needs VPN check from a US network). No geo-bypass headers are sent;
//! region-locked videos fail with PBS's own error message.
//!
//! Independent implementation; yt-dlp's `pbs.py` (Unlicense) was read for the station host list,
//! media ID patterns, `PBS.videoData` / `window.videoBridge` extraction, `?format=json` redirect
//! resolution, and `window._PBS_KIDS_DEEPLINK`, omitting `geo_verification_headers`.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{clean_html, determine_ext, js_to_json, unescape_html};

pub const NAME: &str = "pbs";

const STATION_HOSTS: &[&str] = &[
    "pbs.org",
    "www.pbs.org",
    "video.pbs.org",
    "player.pbs.org",
    "pbskids.org",
    "www.pbskids.org",
    "video.aptv.org",
    "video.gpb.org",
    "video.mpbonline.org",
    "video.wnpt.org",
    "video.wfsu.org",
    "video.wsre.org",
    "video.wtcitv.org",
    "video.pba.org",
    "video.alaskapublic.org",
    "video.azpbs.org",
    "portal.knme.org",
    "video.vegaspbs.org",
    "watch.aetn.org",
    "video.ket.org",
    "video.wkno.org",
    "video.lpb.org",
    "videos.oeta.tv",
    "video.optv.org",
    "watch.wsiu.org",
    "video.keet.org",
    "pbs.kixe.org",
    "video.kpbs.org",
    "video.kqed.org",
    "vids.kvie.org",
    "pbssocal.org",
    "www.pbssocal.org",
    "video.pbssocal.org",
    "video.valleypbs.org",
    "video.cptv.org",
    "watch.knpb.org",
    "video.soptv.org",
    "video.rmpbs.org",
    "video.kenw.org",
    "video.kued.org",
    "video.wyomingpbs.org",
    "video.cpt12.org",
    "video.kbyueleven.org",
    "thirteen.org",
    "www.thirteen.org",
    "video.thirteen.org",
    "video.wgbh.org",
    "video.wgby.org",
    "watch.njtvonline.org",
    "watch.wliw.org",
    "video.mpt.tv",
    "watch.weta.org",
    "video.whyy.org",
    "video.wlvt.org",
    "video.wvpt.net",
    "video.whut.org",
    "video.wedu.org",
    "video.wgcu.org",
    "video.wpbt2.org",
    "video.wucftv.org",
    "video.wuft.org",
    "watch.wxel.org",
    "video.wlrn.org",
    "video.wusf.usf.edu",
    "video.scetv.org",
    "video.unctv.org",
    "video.pbshawaii.org",
    "video.idahoptv.org",
    "video.ksps.org",
    "watch.opb.org",
    "watch.nwptv.org",
    "video.will.illinois.edu",
    "video.networkknowledge.tv",
    "video.wttw.com",
    "video.iptv.org",
    "video.ninenet.org",
    "video.wfwa.org",
    "video.wfyi.org",
    "video.mptv.org",
    "video.wnin.org",
    "video.wnit.org",
    "video.wpt.org",
    "video.wvut.org",
    "video.weiu.net",
    "video.wqpt.org",
    "video.wycc.org",
    "video.wipb.org",
    "video.indianapublicmedia.org",
    "watch.cetconnect.org",
    "video.thinktv.org",
    "video.wbgu.org",
    "video.wgvu.org",
    "video.netnebraska.org",
    "video.pioneer.org",
    "watch.sdpb.org",
    "video.tpt.org",
    "watch.ksmq.org",
    "watch.kpts.org",
    "watch.ktwu.org",
    "watch.easttennesseepbs.org",
    "video.wcte.tv",
    "video.wljt.org",
    "video.wosu.org",
    "video.woub.org",
    "video.wvpublic.org",
    "video.wkyupbs.org",
    "video.kera.org",
    "video.mpbn.net",
    "video.mountainlake.org",
    "video.nhptv.org",
    "video.vpt.org",
    "video.witf.org",
    "watch.wqed.org",
    "video.wmht.org",
    "video.deltabroadcasting.org",
    "video.dptv.org",
    "video.wcmu.org",
    "video.wkar.org",
    "wnmuvideo.nmu.edu",
    "video.wdse.org",
    "video.wgte.org",
    "video.lptv.org",
    "video.kmos.org",
    "watch.montanapbs.org",
    "video.krwg.org",
    "video.kacvtv.org",
    "video.kcostv.org",
    "video.wcny.org",
    "video.wned.org",
    "watch.wpbstv.org",
    "video.wskg.org",
    "video.wxxi.org",
    "video.wpsu.org",
    "on-demand.wvia.org",
    "video.wtvi.org",
    "video.westernreservepublicmedia.org",
    "video.ideastream.org",
    "video.kcts9.org",
    "video.basinpbs.org",
    "video.houstonpbs.org",
    "video.klrn.org",
    "video.klru.tv",
    "video.wtjx.org",
    "video.ideastations.org",
    "video.kbtc.org",
];

static PLAYER_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:widget/)?partnerplayer/([^/?#]+)").unwrap());
static DIRECT_ID_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:(?:vir|port)alplayer|video)/(\d+)(?:[?/#]|$)").unwrap());
static KIDS_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/video/[\w-]+/(\d+)").unwrap());

static TABBED_RE_1: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div[^>]+class="videotab[^"]*"[^>]+vid="(\d+)""#).unwrap());
static TABBED_RE_2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a[^>]+href=["']#(?:video-|part)\d+["'][^>]+data-cove[Ii]d=["'](\d+)"#).unwrap());

static MEDIA_ID_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"div\s*:\s*'videoembed'\s*,\s*mediaid\s*:\s*'(\d+)'",
        r#"class="coveplayerid">([^<]+)<"#,
        r#"<section[^>]+data-coveid="(\d+)""#,
        r#"\sclass="passportcoveplayer"[^>]*\sdata-media="(\d+)"#,
        r#"<input[^>]+id="pbs_video_id_\d+"[^>]+value="(\d+)""#,
        r"(?s)window\.PBS\.playerConfig\s*=\s*\{.*?id\s*:\s*'(\d+)',",
        r#"<div[^>]+\bdata-cove-id=["'](\d+)"#,
        r#"<iframe[^>]+\bsrc=["'](?:https?:)?//video\.pbs\.org/widget/partnerplayer/(\d+)"#,
        r#"\\"videoTPMediaId\\":\\"(\d+)\\""#,
        r"https?://player\.pbs\.org/[\w-]+player/(\d+)",
    ]
    .into_iter()
    .map(|p| Regex::new(p).unwrap())
    .collect()
});

static PLAYER_DIV_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div\s+id=["']video_(\d+)"#).unwrap());
static PARTNER_IFRAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<iframe[^>]+src=["']([^"']*partnerplayer[^"']*)["']"#).unwrap());
static OG_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<meta[^>]+property=["']og:url["'][^>]+content=["']([^"']+)["']"#).unwrap());
static ERROR_MSG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<p[^>]+class=["']error-message["'][^>]*>(.*?)</p>"#).unwrap());

pub fn matches(host: &str) -> bool {
    STATION_HOSTS.contains(&host)
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Kids { id: String },
    Player { id: String },
    VideoId { id: String },
    Webpage { display_id: String },
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    if matches!(host.as_str(), "pbskids.org" | "www.pbskids.org") {
        let c = KIDS_PATH.captures(u.path())?;
        return Some(Target::Kids { id: c[1].to_string() });
    }
    if matches!(host.as_str(), "video.pbs.org" | "player.pbs.org")
        && let Some(c) = PLAYER_PATH.captures(u.path())
    {
        return Some(Target::Player { id: c[1].to_string() });
    }
    if let Some(c) = DIRECT_ID_PATH.captures(u.path()) {
        return Some(Target::VideoId { id: c[1].to_string() });
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if segs.len() >= 2 && segs.len() <= 6 {
        let last = (*segs.last()?).trim_end_matches(".html");
        if !last.is_empty() {
            return Some(Target::Webpage { display_id: last.to_string() });
        }
    }
    None
}

/// Parse a JS object literal assigned to `prefix` (`PBS.videoData = {...};`) into JSON.
fn extract_js_object(html: &str, markers: &[&str]) -> Option<Value> {
    for marker in markers {
        let Some(pos) = html.find(marker) else {
            continue;
        };
        let after = &html[pos + marker.len()..];
        let Some(eq) = after.find('=') else {
            continue;
        };
        let rest = after[eq + 1..].trim_start();
        let mut depth = 0usize;
        let mut in_str: Option<char> = None;
        let mut esc = false;
        let mut end = None;
        for (i, ch) in rest.char_indices() {
            if let Some(q) = in_str {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == q {
                    in_str = None;
                }
                continue;
            }
            match ch {
                '"' | '\'' => in_str = Some(ch),
                '{' => depth += 1,
                '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        end = Some(i + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(end_idx) = end {
            let slice = &rest[..end_idx];
            if let Ok(v) = serde_json::from_str::<Value>(slice)
                .or_else(|_| js_to_json(slice, &[], false).and_then(|j| serde_json::from_str::<Value>(&j).map_err(|e| e.to_string())))
            {
                return Some(v);
            }
        }
    }
    None
}

fn pbs_error_message(code: u64, fallback: &str) -> &str {
    match code {
        101 => "We're sorry, but this video is not yet available.",
        403 => "We're sorry, but this video is not available in your region due to rights restrictions.",
        404 => "We are experiencing technical difficulties that are preventing us from playing the video at this time.",
        410 => "This video has expired and is no longer available for online streaming.",
        _ => fallback,
    }
}

fn collect_redirect_urls(info: &Value, out: &mut Vec<(Option<String>, String)>) {
    let mut push = |id: Option<String>, url: &str| {
        if url.starts_with("http") && !out.iter().any(|(_, u)| u == url) {
            out.push((id, url.to_string()));
        }
    };
    for key in ["recommended_encoding", "alternate_encoding"] {
        let obj = &info[key];
        if let Some(u) = obj["url"].as_str() {
            let id = obj["eeid"].as_str().map(str::to_string);
            push(id, u);
        }
    }
    if let Some(arr) = info["encodings"].as_array() {
        for e in arr {
            if let Some(u) = e.as_str() {
                push(None, u);
            }
        }
    }
}

fn format_title(info: &Value, fallback: &str) -> String {
    let raw = info["title"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or(fallback);
    let Some(prog) = info.pointer("/program/title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) else {
        return raw.to_string();
    };
    let stripped = raw
        .strip_prefix(prog)
        .map(|s| s.trim_start_matches([' ', '-', ':']))
        .unwrap_or(raw);
    if stripped.is_empty() {
        prog.to_string()
    } else {
        format!("{prog} - {stripped}")
    }
}

fn parse_kids_page(id: &str, url: &str, html: &str) -> Result<Media, String> {
    let meta = extract_js_object(html, &["window._PBS_KIDS_DEEPLINK"]).ok_or("PBS Kids page gave no _PBS_KIDS_DEEPLINK metadata")?;
    let vo = &meta["video_obj"];
    let uri = vo["URI"]
        .as_str()
        .filter(|u| u.starts_with("http"))
        .ok_or("PBS Kids page gave no playable stream URI")?;
    let mut formats = Vec::new();
    if determine_ext(uri, "") == "m3u8" {
        formats.push(hls_format(uri));
    } else {
        let ext = determine_ext(uri, "mp4");
        formats.push(file_format("http", uri, &ext));
    }
    let title = vo["title"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(id)
        .to_string();
    Ok(Media {
        id: id.to_string(),
        title,
        uploader: vo["program_title"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
        duration: vo["duration"].as_u64().filter(|&d| d > 0),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: None,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn parse_article_media_id(html: &str) -> Option<String> {
    MEDIA_ID_REGEXES
        .iter()
        .find_map(|re| re.captures(html).map(|c| c[1].trim().to_string()))
        .filter(|s| !s.is_empty())
}

fn parse_tabbed_playlist(html: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for re in [&*TABBED_RE_1, &*TABBED_RE_2] {
        for c in re.captures_iter(html) {
            let id = c[1].to_string();
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        if !ids.is_empty() {
            return ids;
        }
    }
    ids
}

fn resolve_player_id_from_html(html: &str) -> Option<String> {
    if let Some(c) = PLAYER_DIV_ID.captures(html) {
        return Some(c[1].to_string());
    }
    let v = extract_js_object(html, &["PBS.videoData", "window.videoBridge"])?;
    v["id"]
        .as_u64()
        .map(|n| n.to_string())
        .or_else(|| v["id"].as_str().map(str::to_string))
        .or_else(|| v["contentID"].as_str().map(str::to_string))
        .filter(|s| !s.is_empty())
}

fn parse_redirect_response(idx: usize, redirect_id: Option<&str>, data: &Value) -> Result<Option<Format>, String> {
    if data["status"].as_str() == Some("error") {
        let code = data["http_code"].as_u64().unwrap_or(0);
        let raw_msg = data["message"].as_str().unwrap_or("Stream unavailable");
        let msg = pbs_error_message(code, raw_msg);
        return Err(format!("PBS says: {msg}"));
    }
    let Some(format_url) = data["url"].as_str().filter(|u| u.starts_with("http")) else {
        return Ok(None);
    };
    let ext = determine_ext(format_url, "");
    if ext == "m3u8" {
        Ok(Some(hls_format(format_url)))
    } else {
        let id = redirect_id.map(str::to_string).unwrap_or_else(|| format!("http-{idx}"));
        let f_ext = if ext.is_empty() { "mp4".into() } else { ext };
        Ok(Some(file_format(&id, format_url, &f_ext)))
    }
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let tgt = target(url).ok_or("Unsupported PBS link: expected pbs.org, pbskids.org, or a PBS station video URL")?;
    let video_id = match tgt {
        Target::Kids { id } => {
            let page = http.get(url, &[])?;
            if page.status >= 400 {
                return Err(format!("PBS Kids answered HTTP {} for this page", page.status));
            }
            return Ok(Extracted::Media(parse_kids_page(&id, url, &page.body)?));
        }
        Target::VideoId { id } => id,
        Target::Player { id } => {
            if id.bytes().all(|b| b.is_ascii_digit()) {
                id
            } else {
                let page = http.get(url, &[])?;
                if page.status >= 400 {
                    return Err(format!("PBS player answered HTTP {}", page.status));
                }
                resolve_player_id_from_html(&page.body).ok_or("PBS player page gave no video ID")?
            }
        }
        Target::Webpage { display_id } => {
            let page = http.get(url, &[])?;
            if page.status >= 400 {
                return Err(format!("PBS answered HTTP {} for this page", page.status));
            }
            let tabbed = parse_tabbed_playlist(&page.body);
            if tabbed.len() > 1 && opts.playlist != Some(false) {
                return Ok(Extracted::Playlist(Playlist {
                    id: display_id.clone(),
                    title: display_id,
                    extractor: NAME.into(),
                    entries: tabbed
                        .into_iter()
                        .map(|vid| PlaylistEntry { kind: None,
                            url: format!("https://video.pbs.org/video/{vid}/"),
                            title: None,
                            thumbnail: None,
                            duration: None,
                        })
                        .collect(),
                        thumbnail: None,
                }));
            }
            if let Some(mid) = tabbed.into_iter().next().or_else(|| parse_article_media_id(&page.body)) {
                mid
            } else if let Some(iframe_url) = PARTNER_IFRAME.captures(&page.body).map(|c| unescape_html(&c[1])) {
                let abs = url::Url::parse(&page.final_url).and_then(|b| b.join(&iframe_url)).map_err(|e| e.to_string())?;
                return extract(http, abs.as_str(), opts);
            } else if let Some(og) = OG_URL.captures(&page.body).map(|c| unescape_html(&c[1])).filter(|u| u != url && u != &page.final_url) {
                return extract(http, &og, opts);
            } else {
                return Err("PBS page contained no playable video ID".into());
            }
        }
    };

    let mut info = Value::Null;
    let mut redirects: Vec<(Option<String>, String)> = Vec::new();
    let mut last_error: Option<String> = None;

    for player_kind in ["widget/partnerplayer", "portalplayer"] {
        let player_url = format!("https://player.pbs.org/{player_kind}/{video_id}/");
        let Ok(page) = http.get(&player_url, &[]) else {
            continue;
        };
        if page.status >= 400 {
            continue;
        }
        if let Some(video_info) = extract_js_object(&page.body, &["PBS.videoData", "window.videoBridge"]) {
            collect_redirect_urls(&video_info, &mut redirects);
            if info.is_null() {
                info = video_info;
            }
        } else if let Some(c) = ERROR_MSG.captures(&page.body) {
            let msg = clean_html(&c[1]);
            if !msg.is_empty() {
                last_error = Some(msg);
            }
        }
    }

    if redirects.is_empty() {
        return Err(match last_error {
            Some(msg) => format!("PBS says: {msg}"),
            None => format!("PBS player gave no stream info for video {video_id}"),
        });
    }

    let mut formats: Vec<Format> = Vec::new();
    for (idx, (rid, rurl)) in redirects.iter().enumerate() {
        let mut json_url = url::Url::parse(rurl).map_err(|e| format!("invalid PBS redirect URL: {e}"))?;
        json_url.query_pairs_mut().append_pair("format", "json");
        let data = http.get_json(json_url.as_str(), &[]).map_err(|e| format!("PBS stream lookup failed: {e}"))?;
        if let Some(f) = parse_redirect_response(idx, rid.as_deref(), &data)? {
            formats.push(f);
        }
    }

    if formats.is_empty() {
        return Err(format!("PBS returned no playable stream URLs for {video_id}"));
    }

    let mut subtitles: Vec<Subtitle> = Vec::new();
    if let Some(cc) = info["cc"].as_object() {
        for (name, v) in cc {
            if let Some(sub_url) = v.as_str().filter(|u| u.starts_with("http")) {
                let ext = determine_ext(sub_url, "vtt");
                subtitles.push(Subtitle {
                    lang: "en".into(),
                    name: name.clone(),
                    url: sub_url.to_string(),
                    ext,
                    auto: false,
                });
            }
        }
    }

    Ok(Extracted::Media(Media {
        id: video_id.clone(),
        title: format_title(&info, &video_id),
        uploader: info.pointer("/program/title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
        duration: info["duration"].as_u64().filter(|&d| d > 0),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: info["image_url"].as_str().filter(|u| u.starts_with("http")).map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_targets() {
        assert_eq!(
            target("https://www.pbs.org/video/caregiving/"),
            Some(Target::Webpage { display_id: "caregiving".into() })
        );
        assert_eq!(
            target("http://www.pbs.org/video/2365245528/"),
            Some(Target::VideoId { id: "2365245528".into() })
        );
        assert_eq!(
            target("https://player.pbs.org/partnerplayer/tOz9tM5ljOXQqIIWke53UA==/"),
            Some(Target::Player { id: "tOz9tM5ljOXQqIIWke53UA==".into() })
        );
        assert_eq!(
            target("https://www.thirteen.org/programs/the-woodwrights-shop/carving-away-with-mary-may-tioglz/"),
            Some(Target::Webpage { display_id: "carving-away-with-mary-may-tioglz".into() })
        );
        assert_eq!(
            target("https://pbskids.org/video/molly-of-denali/3030407927"),
            Some(Target::Kids { id: "3030407927".into() })
        );
    }

    #[test]
    fn parses_article_and_tabbed_html() {
        let next_html = r#"<script>self.__next_f.push([1,"{\"videoTPMediaId\":\"3101776876\"}"])</script>"#;
        assert_eq!(parse_article_media_id(next_html).as_deref(), Some("3101776876"));

        let tabbed = r#"<div class="videotab on" vid="2365245528"></div><div class="videotab" vid="2365245529"></div>"#;
        assert_eq!(parse_tabbed_playlist(tabbed), vec!["2365245528", "2365245529"]);
    }

    #[test]
    fn parses_video_data_and_redirects() {
        let player_html = r#"
            <script>
            PBS.videoData = {
                id: '3004803331',
                title: 'Carving Away with Mary May',
                duration: 1606,
                image_url: 'https://image.pbs.org/thumb.jpg',
                program: { title: "The Woodwright's Shop" },
                recommended_encoding: { eeid: 'hls-1', url: 'https://urs.pbs.org/redirect/abc/' },
                encodings: ['https://urs.pbs.org/redirect/def/'],
                cc: { 'VTT': 'https://ga.video.cdn.pbs.org/captions.vtt' }
            };
            </script>
        "#;
        let info = extract_js_object(player_html, &["PBS.videoData"]).unwrap();
        assert_eq!(format_title(&info, "fallback"), "The Woodwright's Shop - Carving Away with Mary May");
        let mut redirects = Vec::new();
        collect_redirect_urls(&info, &mut redirects);
        assert_eq!(redirects.len(), 2);

        let hls_json: Value = serde_json::from_str(r#"{"status":"ok","url":"https://ga.video.cdn.pbs.org/master.m3u8"}"#).unwrap();
        let f = parse_redirect_response(0, Some("hls-1"), &hls_json).unwrap().unwrap();
        assert_eq!(f.protocol, crate::model::Protocol::Hls);

        let geo_err: Value = serde_json::from_str(r#"{"status":"error","http_code":403,"message":"Geo blocked"}"#).unwrap();
        let err = parse_redirect_response(0, None, &geo_err).unwrap_err();
        assert!(err.contains("not available in your region"));
    }

    #[test]
    fn parses_pbs_kids_fixture() {
        let html = r#"<script>window._PBS_KIDS_DEEPLINK = {"video_obj":{"URI":"https://urs.pbs.org/kids/playlist.m3u8","title":"Cooper's Favorite Place","program_title":"Plum Landing","duration":67}};</script>"#;
        let m = parse_kids_page("2365205059", "https://pbskids.org/video/plum-landing/2365205059", html).unwrap();
        assert_eq!(m.title, "Cooper's Favorite Place");
        assert_eq!(m.uploader.as_deref(), Some("Plum Landing"));
        assert_eq!(m.duration, Some(67));
        assert_eq!(m.formats[0].protocol, crate::model::Protocol::Hls);
    }
}
