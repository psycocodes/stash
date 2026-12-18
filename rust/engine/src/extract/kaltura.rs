//! Kaltura players, embedded by universities and media sites: the iframe embed
//! (`cdnapisec.kaltura.com/p/<pid>/sp/<pid>00/embedIframeJs/...?entry_id=<eid>`), the HTML5 player
//! frame (`.../html5/html5lib/<v>/mwEmbedFrame.php/p/<pid>/.../entry_id/<eid>`), the kWidget page
//! (`kaltura.com/index.php/kwidget/.../wid/_<pid>/.../entry_id/<eid>`, `extwidget/preview/...`) and
//! the `kaltura:<pid>:<eid>` shorthand. One public multirequest gives the entry, its flavors and its
//! caption assets. Ready progressive MP4 flavors come from the playManifest URL; the HLS master is the
//! fallback when no flavor is ready. No session key is needed beyond the widget session. Playlists,
//! entries that need a sign-in and Widevine (`wvm`) flavors fail with a message.
//!
//! Independent implementation; yt-dlp's `kaltura.py` (Unlicense) was read for the endpoints, the
//! request body and the flavor and caption fields. Verified live on 2026-12-15 with the Indiana
//! University embed `entry_id=1_h0iut5cm` (partner 1751071, found on celt.indiana.edu): the
//! multirequest answered with the entry, three ready flavors (the original is `1_kqoigab5`, 640x480)
//! and an English DFXP caption; a flavor's playManifest URL redirected to a signed CDN file, the HLS manifest answered
//! 200, and the caption served TTML without a login. Partner 1770401 entry `0_58u8kme7` also answered
//! (six flavors, no captions). Entry `1_uv8illei` (partner 1930181) answered ENTRY_ID_NOT_FOUND on its
//! flavors. UNVERIFIED: downloading a non-MP4 flavor (m4v, 3gp), the HLS fallback when no flavor is
//! ready, the `wvm` refusal, and playlist links.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

pub const NAME: &str = "kaltura";

const MULTIREQUEST: &str = "https://cdnapisec.kaltura.com/api_v3/service/multirequest";
const ACCEPT_JSON: &[(&str, &str)] = &[("Accept", "application/json")];

// `wid=1_xxxx` in a query is a player id, not a partner id, so `wid` only counts as `wid/_<partner>`.
static PARTNER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|[/?&;])(?:p|partner_id)[/=](\d+)|(?:^|[/?&;])wid[/=]_(\d+)").unwrap());
static ENTRY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|[/?&;])entry_?[Ii]d[/=](\d_\w+)").unwrap());
static ENTRY_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d_\w+$").unwrap());
static PAGE_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:https?:)?//(?:(?:www|cdnapi(?:sec)?)\.)?kaltura\.com/[^\s"'<>]*"#).unwrap());
// Kaltura's embed code puts `"flashvars": {}` between `wid` and `entry_id`, so the gaps may cross braces;
// they stop at the `;` that ends the statement.
static KWIDGET_EMBED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"kWidget\.(?:thumb)?[Ee]mbed\(\s*\{[^;]*?wid['"]?\s*:\s*['"]_?(\d+)['"][^;]*?entry_?[Ii]d['"]?\s*:\s*['"](\d_\w+)['"]"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "kaltura.com" | "www.kaltura.com" | "cdnapi.kaltura.com" | "cdnapisec.kaltura.com")
}

/// Partner and entry id from a Kaltura link: the path or query carries `p/`, `partner_id/` or `wid/_`
/// for the partner and `entry_id` (or `entryId`) for the entry.
fn ids(link: &str) -> Option<(String, String)> {
    let partner = PARTNER.captures(link)?;
    let pid = partner.get(1).or_else(|| partner.get(2))?.as_str().to_string();
    let eid = ENTRY.captures(link)?[1].to_string();
    Some((pid, eid))
}

/// yt-dlp's `kaltura:<partner>:<entry>[:player]` shorthand, as the player link it stands for.
/// The player type is ignored: both player forms resolve through the same API calls.
pub fn shorthand_url(url: &str) -> Option<String> {
    let mut parts = url.strip_prefix("kaltura:")?.split(':');
    let (pid, eid) = (parts.next()?, parts.next()?);
    let ok = !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()) && ENTRY_ID.is_match(eid);
    ok.then(|| format!("https://cdnapisec.kaltura.com/index.php/kwidget/wid/_{pid}/entry_id/{eid}"))
}

/// The Kaltura entry a page embeds, as a link `extract` accepts: an iframe or script URL on kaltura.com
/// (HTML `&amp;` is unescaped first), or a `kWidget.embed({wid, entryId})` call.
/// Kaltura players embedded in a page, for the generic extractor.
pub fn find_embeds(html: &str) -> Vec<String> {
    embed_url(html).into_iter().collect()
}

pub fn embed_url(html: &str) -> Option<String> {
    let html = html.replace("&amp;", "&");
    let by_link = PAGE_LINK.find_iter(&html).find_map(|m| ids(m.as_str()));
    let (pid, eid) = by_link.or_else(|| KWIDGET_EMBED.captures(&html).map(|c| (c[1].to_string(), c[2].to_string())))?;
    Some(format!("https://cdnapisec.kaltura.com/index.php/kwidget/wid/_{pid}/entry_id/{eid}"))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (pid, eid) = ids(url).ok_or("Unsupported Kaltura link: expected a player or embed link with an entry id (entry_id/<id>)")?;
    let body = json!({
        "1": { "service": "session", "action": "startWidgetSession", "widgetId": format!("_{pid}") },
        "2": {
            "service": "baseEntry", "action": "list", "ks": "{1:result:ks}",
            "filter": { "redirectFromEntryId": eid }, "pager": { "pageSize": 1 },
            "responseProfile": { "type": 1, "fields": "id,name,duration,thumbnailUrl,partnerId" }
        },
        "3": { "service": "flavorAsset", "action": "getByEntryId", "ks": "{1:result:ks}", "entryId": eid },
        "4": { "service": "caption_captionasset", "action": "list", "ks": "{1:result:ks}", "filter": { "entryIdEqual": eid } },
        "apiVersion": "3.3.0",
        "format": 1,
        "ignoreNull": 1
    });
    let answer = http
        .post_json(MULTIREQUEST, ACCEPT_JSON, &body)
        .map_err(|e| format!("Kaltura did not answer for this entry: {e}"))?;
    let res = answer.as_array().ok_or("Kaltura gave an unexpected answer for this entry")?;
    media(&pid, &eid, url, res).map(Extracted::Media)
}

/// Builds the media from the multirequest answer: `[session, entry list, flavors, captions]`.
fn media(pid: &str, eid: &str, url: &str, res: &[Value]) -> Result<Media, String> {
    if let Some(e) = res.iter().take(3).find(|r| r["objectType"] == "KalturaAPIException") {
        return Err(format!(
            "Kaltura refused this entry ({}); it may be private, deleted or restricted to signed-in viewers",
            e["code"].as_str().unwrap_or("unknown code")
        ));
    }
    let entry = res.get(1).and_then(|r| r["objects"].get(0)).ok_or("This Kaltura entry was not found")?;
    let manifest = format!("https://cdnapisec.kaltura.com/p/{pid}/sp/{pid}00/playManifest/entryId/{eid}");
    let flavors = res.get(2).and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let mut formats: Vec<_> = flavors
        .iter()
        .filter(|f| f["status"].as_u64() == Some(2)) // 2 = ready
        .filter_map(|f| {
            let fid = f["id"].as_str()?;
            let ext = f["fileExt"].as_str().filter(|e| !e.is_empty()).unwrap_or("mp4").to_ascii_lowercase();
            // "chun" is the original, which is not served; "wvm" is Widevine DRM.
            if matches!(ext.as_str(), "chun" | "wvm") {
                return None;
            }
            let mut format = file_format(fid, &format!("{manifest}/flavorId/{fid}/format/url/protocol/https/a.mp4"), &ext);
            format.height = f["height"].as_u64().filter(|h| *h > 0).map(|h| h as u32);
            format.bitrate = f["bitrate"].as_u64().filter(|k| *k > 0).map(|kbps| kbps * 1000);
            // `size` is rounded kilobytes; ranged parts need the exact size, which the first response gives.
            format.filesize = None;
            Some(format)
        })
        .collect();
    if formats.is_empty() {
        formats.push(hls_format(&format!("{manifest}/format/applehttp/protocol/https/a.m3u8")));
    }
    let subtitles: Vec<Subtitle> = res
        .get(3)
        .and_then(|c| c["objects"].as_array())
        .into_iter()
        .flatten()
        .filter(|c| c["status"].as_u64() == Some(2)) // 2 = ready
        .filter_map(|c| {
            let cid = c["id"].as_str()?;
            let lang = c["languageCode"].as_str().or(c["language"].as_str()).unwrap_or("und");
            // The engine saves subtitles as sidecar files, so the extension is the file's type. DFXP is TTML
            // (jwplayer.rs maps it the same way). `format` is a number in the API's docs but a string live.
            let ext = match c["fileExt"].as_str().map(str::to_ascii_lowercase).as_deref() {
                Some("dfxp" | "xml") => "ttml".to_string(),
                Some(e) if !e.is_empty() => e.to_string(),
                _ => String::from(match c["format"].as_u64().or_else(|| c["format"].as_str()?.parse().ok()) {
                    Some(1) => "srt",
                    Some(3) => "vtt",
                    _ => "ttml",
                }),
            };
            Some(Subtitle {
                lang: lang.into(),
                name: c["label"].as_str().unwrap_or(lang).into(),
                url: format!("https://cdnapisec.kaltura.com/api_v3/service/caption_captionasset/action/serve/captionAssetId/{cid}"),
                ext,
                // Auto-generated captions are not told apart from uploaded ones here (unverified).
                auto: false,
            })
        })
        .collect();
    Ok(Media {
        id: eid.into(),
        title: entry["name"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(eid).into(),
        uploader: None,
        duration: entry["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: entry["thumbnailUrl"].as_str().map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;

    const PAIR: (&str, &str) = ("1751071", "1_h0iut5cm");

    #[test]
    fn ids_from_each_link_shape() {
        let links = [
            "https://cdnapisec.kaltura.com/p/1751071/sp/175107100/embedIframeJs/uiconf_id/26683571/partner_id/1751071?iframeembed=true&playerId=kaltura_player&entry_id=1_h0iut5cm",
            "https://cdnapisec.kaltura.com/html5/html5lib/v2.30.2/mwEmbedFrame.php/p/1751071/uiconf_id/26683571/entry_id/1_h0iut5cm",
            "https://www.kaltura.com/index.php/kwidget/cache_st/1300318621/wid/_1751071/uiconf_id/3873291/entry_id/1_h0iut5cm",
            "https://cdnapisec.kaltura.com/index.php/extwidget/preview/partner_id/1751071/uiconf_id/26683571/entry_id/1_h0iut5cm/embed/dynamic",
        ];
        for link in links {
            assert_eq!(ids(link), Some((PAIR.0.into(), PAIR.1.into())), "{link}");
        }
        assert_eq!(ids("https://www.kaltura.com/media/1_h0iut5cm"), None);
        assert_eq!(ids("https://cdnapisec.kaltura.com/p/1751071/sp/175107100/embedIframeJs/uiconf_id/1"), None);
    }

    #[test]
    fn hosts_and_shorthand() {
        assert!(matches("cdnapisec.kaltura.com"));
        assert!(matches("www.kaltura.com"));
        assert!(!matches("kaltura.example.edu"));
        let canonical = "https://cdnapisec.kaltura.com/index.php/kwidget/wid/_1751071/entry_id/1_h0iut5cm";
        assert_eq!(shorthand_url("kaltura:1751071:1_h0iut5cm").as_deref(), Some(canonical));
        assert_eq!(shorthand_url("kaltura:1751071:1_h0iut5cm:html5").as_deref(), Some(canonical));
        assert_eq!(shorthand_url("kaltura:17x51:1_h0iut5cm"), None);
        assert_eq!(shorthand_url("kaltura:1751071:../../x"), None);
        assert_eq!(shorthand_url("https://www.kaltura.com/index.php/kwidget/wid/_1751071"), None);
    }

    #[test]
    fn embed_pages() {
        // The iframe is copied from celt.indiana.edu, fetched on 2026-12-15 (HTML-escaped ampersands).
        let iframe = r#"<iframe id="kaltura_player" src="https://cdnapisec.kaltura.com/p/1751071/sp/175107100/embedIframeJs/uiconf_id/26683571/partner_id/1751071?iframeembed=true&amp;playerId=kaltura_player&amp;entry_id=1_h0iut5cm&amp;flashvars[streamerType]=auto"></iframe>"#;
        assert_eq!(
            embed_url(iframe).as_deref(),
            Some("https://cdnapisec.kaltura.com/index.php/kwidget/wid/_1751071/entry_id/1_h0iut5cm")
        );
        let widget = r#"<script>kWidget.embed({"wid": "_1930181", "uiconf_id": 1, "entryId": "1_uv8illei"});</script>"#;
        assert_eq!(
            embed_url(widget).as_deref(),
            Some("https://cdnapisec.kaltura.com/index.php/kwidget/wid/_1930181/entry_id/1_uv8illei")
        );
        // Kaltura's standard dynamic embed code: a `flashvars: {}` object sits between wid and entry_id.
        let dynamic = r#"<script>
            kWidget.embed({
                'targetId': 'kaltura_player',
                'wid': '_811441',
                'uiconf_id': 27551951,
                'flashvars': {},
                'cache_st': 1,
                'entry_id': '1_abc'
            });
        </script>"#;
        assert_eq!(
            embed_url(dynamic).as_deref(),
            Some("https://cdnapisec.kaltura.com/index.php/kwidget/wid/_811441/entry_id/1_abc")
        );
        assert_eq!(embed_url("<p>no player here</p>"), None);
    }

    #[test]
    fn media_from_recorded_answer() {
        // Trimmed from the live multirequest for 1_h0iut5cm on 2026-12-15.
        let res = vec![
            json!({ "objectType": "KalturaStartWidgetSessionResponse" }),
            json!({ "totalCount": 1, "objects": [{ "id": "1_h0iut5cm", "name": "Introductory French.mp4", "partnerId": 1751071,
                "thumbnailUrl": "https://cfvod.kaltura.com/p/1751071/sp/175107100/thumbnail/entry_id/1_h0iut5cm/version/100001",
                "duration": 1306, "objectType": "KalturaMediaEntry" }] }),
            json!([
                { "id": "1_kqoigab5", "fileExt": "mp4", "status": 2, "width": 640, "height": 480, "bitrate": 1175, "size": 187392 },
                { "id": "1_034sz4kd", "fileExt": "mp4", "status": 4, "width": 0, "height": 0, "bitrate": 0, "size": 0 },
                { "id": "1_sm0dp7w3", "fileExt": "MP4", "status": 2, "width": 480, "height": 360, "bitrate": 232, "size": 36966 }
            ]),
            json!({ "totalCount": 1, "objects": [{ "id": "0_qhslkvla", "languageCode": "en", "language": "English", "label": "English",
                "status": 2, "format": "2", "fileExt": "DFXP" }] }),
        ];
        let m = media(PAIR.0, PAIR.1, "https://example.test/x", &res).unwrap();
        assert_eq!(m.title, "Introductory French.mp4");
        assert_eq!(m.duration, Some(1306));
        assert_eq!(m.formats.len(), 2, "the pending flavor is skipped");
        assert_eq!(m.formats[0].url, "https://cdnapisec.kaltura.com/p/1751071/sp/175107100/playManifest/entryId/1_h0iut5cm/flavorId/1_kqoigab5/format/url/protocol/https/a.mp4");
        assert_eq!(m.formats[0].filesize, None);
        assert_eq!(m.formats[0].bitrate, Some(1_175_000));
        assert_eq!(m.formats[1].ext, "mp4");
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].lang, "en");
        assert_eq!(m.subtitles[0].ext, "ttml", "DFXP is stored as ttml");
        assert_eq!(m.subtitles[0].name, "English");
        assert!(m.subtitles[0].url.ends_with("/captionAssetId/0_qhslkvla"));
    }

    #[test]
    fn falls_back_to_hls_and_reports_refusals() {
        let not_ready = vec![
            json!({}),
            json!({ "objects": [{ "name": "Lecture" }] }),
            json!([{ "id": "1_a", "fileExt": "mp4", "status": 1 }]),
            json!({ "objects": [] }),
        ];
        let m = media(PAIR.0, PAIR.1, "https://example.test/x", &not_ready).unwrap();
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert!(m.formats[0].url.ends_with("/format/applehttp/protocol/https/a.m3u8"));

        let refused = vec![
            json!({}),
            json!({ "objects": [{ "name": "Private" }] }),
            json!({ "objectType": "KalturaAPIException", "code": "ENTRY_ID_NOT_FOUND", "message": "Entry id not found" }),
        ];
        let err = media(PAIR.0, PAIR.1, "https://example.test/x", &refused).unwrap_err();
        assert!(err.contains("ENTRY_ID_NOT_FOUND"), "{err}");
        let empty = vec![json!({}), json!({ "totalCount": 0, "objects": [] })];
        assert_eq!(media(PAIR.0, PAIR.1, "https://example.test/x", &empty).unwrap_err(), "This Kaltura entry was not found");
    }
}
