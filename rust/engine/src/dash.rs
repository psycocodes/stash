//! DASH manifests. `base_url_formats` reads the single-file representations Instagram and Facebook
//! inline. `formats` and `media_playlist` read a whole static MPD: representations built from
//! `SegmentTemplate` (`$Number$`, `$Time$`, `SegmentTimeline`) or `SegmentList` become
//! `Protocol::Dash` formats whose segments download like an HLS media playlist; single files stay
//! HTTPS. Live (`type="dynamic"`) and multi-period manifests are refused, and DRM-protected
//! representations are skipped.

use crate::hls::{resolve, MediaPlaylist, Segment};
use crate::model::{Format, Protocol};
use regex::Regex;

fn attr(tag: &str, key: &str) -> Option<String> {
    Regex::new(&format!(r#"\s{key}="([^"]*)""#)).unwrap().captures(tag).map(|c| ytdlp_utils::unescape_html(&c[1]))
}

/// Formats for every BaseURL representation in `mpd` (relative URLs resolved against `base`).
pub fn base_url_formats(mpd: &str, base: &str) -> Vec<Format> {
    let set_re = Regex::new(r"(?s)<AdaptationSet\b([^>]*)>(.*?)</AdaptationSet>").unwrap();
    let rep_re = Regex::new(r"(?s)<Representation\b([^>]*?)(?:/>|>(.*?)</Representation>)").unwrap();
    let url_re = Regex::new(r"(?s)<BaseURL[^>]*>(.*?)</BaseURL>").unwrap();
    let mut out = Vec::new();
    for set in set_re.captures_iter(mpd) {
        let (set_attrs, body) = (&set[1], &set[2]);
        for rep in rep_re.captures_iter(body) {
            let (a, inner) = (&rep[1], rep.get(2).map_or("", |m| m.as_str()));
            let Some(u) = url_re.captures(inner) else { continue };
            let url = crate::hls::resolve(base, ytdlp_utils::unescape_html(u[1].trim()).as_str());
            let get = |k: &str| attr(a, k).or_else(|| attr(set_attrs, k));
            let mime = get("mimeType").unwrap_or_default();
            let content = get("contentType").unwrap_or_default();
            let codecs = get("codecs");
            let audio = mime.starts_with("audio") || content == "audio";
            let video = mime.starts_with("video") || content == "video";
            if !audio && !video {
                continue;
            }
            let num = |k: &str| get(k).and_then(|v| v.parse::<u64>().ok());
            out.push(Format {
                id: format!("dash-{}", get("id").unwrap_or_else(|| out.len().to_string())),
                url,
                protocol: Protocol::Https,
                ext: if audio { "m4a".into() } else if mime.contains("webm") { "webm".into() } else { "mp4".into() },
                vcodec: video.then(|| codecs.clone().unwrap_or_else(|| "unknown".into())),
                acodec: audio.then(|| codecs.clone().unwrap_or_else(|| "unknown".into())),
                height: num("height").map(|h| h as u32),
                fps: get("frameRate").and_then(|f| f.split('/').next().and_then(|n| n.parse().ok())),
                bitrate: num("bandwidth"),
                filesize: num("FBContentLength"),
                language: None,
                preferred: true,
                headers: vec![],
            });
        }
    }
    out
}

/// An XML element: local name (namespace prefix dropped), attributes, child elements and text.
#[derive(Default, Debug)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    kids: Vec<Node>,
    text: String,
}

impl Node {
    fn attr(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }
    fn kid(&self, n: &str) -> Option<&Node> {
        self.kids.iter().find(|c| c.name == n)
    }
    fn all<'a>(&'a self, n: &'a str) -> impl Iterator<Item = &'a Node> {
        self.kids.iter().filter(move |c| c.name == n)
    }
}

/// The root element of `xml`, or None when it is not well nested.
fn parse(xml: &str) -> Option<Node> {
    let attr_re = Regex::new(r#"([\w:.-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap();
    let mut stack = vec![Node::default()];
    let mut rest = xml;
    while let Some(lt) = rest.find('<') {
        if !rest[..lt].trim().is_empty() {
            stack.last_mut()?.text.push_str(&ytdlp_utils::unescape_html(&rest[..lt]));
        }
        rest = &rest[lt..];
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = &r[r.find("-->")? + 3..];
            continue;
        }
        if let Some(r) = rest.strip_prefix("<![CDATA[") {
            let e = r.find("]]>")?;
            stack.last_mut()?.text.push_str(&r[..e]);
            rest = &r[e + 3..];
            continue;
        }
        // The tag ends at the first '>' outside a quoted attribute value.
        let mut quote = None;
        let gt = rest.char_indices().find(|&(_, c)| match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                }
                false
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                false
            }
            None => c == '>',
        })?.0;
        let tag = &rest[1..gt];
        rest = &rest[gt + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if tag.starts_with('/') {
            let done = stack.pop()?;
            stack.last_mut()?.kids.push(done);
            continue;
        }
        let closed = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let name = tag.split(|c: char| c.is_whitespace()).next().unwrap_or("");
        let node = Node {
            name: name.rsplit(':').next().unwrap_or(name).to_string(),
            attrs: attr_re
                .captures_iter(&tag[name.len()..])
                .map(|c| (c[1].rsplit(':').next().unwrap_or(&c[1]).to_string(), ytdlp_utils::unescape_html(c.get(2).or(c.get(3)).map_or("", |m| m.as_str()))))
                .collect(),
            ..Node::default()
        };
        if closed {
            stack.last_mut()?.kids.push(node);
        } else {
            stack.push(node);
        }
    }
    (stack.len() == 1).then(|| stack.pop()?.kids.into_iter().next())?
}

/// Seconds in an ISO 8601 duration such as `PT1H2M3.5S` or `P1DT2H`.
fn iso_seconds(d: &str) -> Option<f64> {
    let (mut total, mut num, mut time) = (0.0, String::new(), false);
    for c in d.trim().strip_prefix('P')?.chars() {
        match c {
            'T' => time = true,
            '0'..='9' | '.' => num.push(c),
            u => {
                let n: f64 = num.parse().ok()?;
                num.clear();
                total += n * match (u, time) {
                    ('D', _) => 86400.0,
                    ('H', true) => 3600.0,
                    ('M', true) => 60.0,
                    ('S', true) => 1.0,
                    ('W', false) => 604800.0,
                    _ => return None, // years and months have no fixed length
                };
            }
        }
    }
    Some(total)
}

/// A period and its (adaptation set, representation) pairs.
type Reps<'a> = (&'a Node, Vec<(&'a Node, &'a Node)>);

/// The manifest's single period and its usable (adaptation set, representation) pairs.
fn representations(root: &Node) -> Result<Reps<'_>, String> {
    if root.name != "MPD" {
        return Err("This is not a DASH manifest".into());
    }
    if root.attr("type") == Some("dynamic") {
        return Err("Live DASH streams are not supported".into());
    }
    let periods: Vec<&Node> = root.all("Period").collect();
    let [period] = periods[..] else {
        return Err(format!("DASH manifests with {} periods are not supported", periods.len()));
    };
    let mut out = vec![];
    let mut protected = false;
    for set in period.all("AdaptationSet") {
        for rep in set.all("Representation") {
            if set.kid("ContentProtection").is_some() || rep.kid("ContentProtection").is_some() {
                protected = true;
            } else {
                out.push((set, rep));
            }
        }
    }
    if out.is_empty() && protected {
        return Err("This DASH stream is DRM-protected, which is not supported".into());
    }
    Ok((period, out))
}

/// The most specific `name` element along MPD, Period, AdaptationSet, Representation.
fn nearest<'a>(chain: &[&'a Node], name: &str) -> Option<&'a Node> {
    chain.iter().rev().find_map(|n| n.kid(name))
}

/// `$RepresentationID$`, `$Bandwidth$`, `$Number$`, `$Time$` (each with an optional `%0<w>d` width) and `$$`.
fn fill(template: &str, rep: &Node, number: u64, time: u64) -> String {
    let re = Regex::new(r"\$(RepresentationID|Bandwidth|Number|Time|)(?:%0?(\d+)d)?\$").unwrap();
    re.replace_all(template, |c: &regex::Captures| {
        let w = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        match &c[1] {
            "RepresentationID" => rep.attr("id").unwrap_or("").to_string(),
            "Bandwidth" => format!("{:0w$}", rep.attr("bandwidth").and_then(|b| b.parse::<u64>().ok()).unwrap_or(0)),
            "Number" => format!("{number:0w$}"),
            "Time" => format!("{time:0w$}"),
            _ => "$".into(),
        }
    })
    .into_owned()
}

/// Formats for a static MPD fetched from `url`.
pub fn formats(mpd: &str, url: &str) -> Result<Vec<Format>, String> {
    let root = parse(mpd).ok_or("The DASH manifest is not valid XML")?;
    let (period, reps) = representations(&root)?;
    let mut out = vec![];
    for (set, rep) in reps {
        let chain = [&root, period, set, rep];
        let get = |k: &str| rep.attr(k).or(set.attr(k)).unwrap_or("");
        let (mime, content) = (get("mimeType"), get("contentType"));
        let audio = mime.starts_with("audio") || content == "audio";
        let video = mime.starts_with("video") || content == "video";
        let segmented = nearest(&chain, "SegmentTemplate").is_some() || nearest(&chain, "SegmentList").is_some();
        if !(audio || video) || !(segmented || rep.kid("BaseURL").is_some()) {
            continue;
        }
        let codecs = Some(get("codecs")).filter(|c| !c.is_empty()).unwrap_or("unknown").to_string();
        let num = |k: &str| get(k).parse::<u64>().ok();
        let id = rep.attr("id").unwrap_or("");
        let file = (!segmented).then(|| chain.iter().filter_map(|n| n.kid("BaseURL")).fold(url.to_string(), |b, u| resolve(&b, u.text.trim())));
        out.push(Format {
            id: format!("dash-{id}"),
            protocol: if segmented { Protocol::Dash } else { Protocol::Https },
            url: file.unwrap_or_else(|| url.to_string()),
            ext: if audio { "m4a".into() } else if mime.contains("webm") { "webm".into() } else { "mp4".into() },
            vcodec: video.then(|| codecs.clone()),
            acodec: audio.then(|| codecs.clone()),
            height: num("height").map(|h| h as u32),
            fps: get("frameRate").split('/').next().and_then(|n| n.parse().ok()),
            bitrate: num("bandwidth"),
            filesize: None,
            language: Some(get("lang").to_string()).filter(|l| !l.is_empty()),
            preferred: true,
            headers: vec![],
        });
    }
    if out.is_empty() {
        return Err("The DASH manifest has no audio or video this app can download".into());
    }
    Ok(out)
}

/// The segments of representation `id` in a static MPD fetched from `url`, as an HLS-style media playlist.
pub fn media_playlist(mpd: &str, url: &str, id: &str) -> Result<MediaPlaylist, String> {
    let root = parse(mpd).ok_or("The DASH manifest is not valid XML")?;
    let (period, reps) = representations(&root)?;
    let (set, rep) = reps.into_iter().find(|(_, r)| r.attr("id") == Some(id)).ok_or("The DASH representation is gone from the manifest")?;
    let chain = [&root, period, set, rep];
    let base = chain.iter().filter_map(|n| n.kid("BaseURL")).fold(url.to_string(), |b, u| resolve(&b, u.text.trim()));
    let total = period.attr("duration").or(root.attr("mediaPresentationDuration")).and_then(iso_seconds);
    let seg = |u: String, range: Option<(u64, u64)>, seq: u64| Segment { url: resolve(&base, &u), range, key: None, seq };
    // "a-b" byte ranges as (offset, length).
    let range = |r: Option<&str>| r.and_then(|r| r.split_once('-')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse::<u64>().ok()? + 1 - a.parse::<u64>().ok()?)));
    let mut pl = MediaPlaylist { live: false, ..Default::default() };
    if let Some(list) = nearest(&chain, "SegmentList") {
        pl.init = list.kid("Initialization").map(|i| seg(i.attr("sourceURL").unwrap_or("").to_string(), range(i.attr("range")), 0));
        pl.segments = list.all("SegmentURL").enumerate().map(|(i, s)| seg(s.attr("media").unwrap_or("").to_string(), range(s.attr("mediaRange")), i as u64)).collect();
    } else {
        // Template attributes are inherited from Period to AdaptationSet to Representation.
        let templates: Vec<&Node> = chain.iter().filter_map(|n| n.kid("SegmentTemplate")).collect();
        let t = |k: &str| templates.iter().rev().find_map(|n| n.attr(k));
        let media = t("media").ok_or("The DASH representation has no segment template")?;
        let scale = t("timescale").and_then(|v| v.parse::<u64>().ok()).unwrap_or(1).max(1);
        let mut number = t("startNumber").and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
        pl.init = t("initialization").map(|i| seg(fill(i, rep, number, 0), None, 0));
        if let Some(timeline) = templates.iter().rev().find_map(|n| n.kid("SegmentTimeline")) {
            let ss: Vec<&Node> = timeline.all("S").collect();
            let first = ss.first().and_then(|s| s.attr("t")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
            let mut time = first;
            for (k, s) in ss.iter().enumerate() {
                let n = |a: &str| s.attr(a).and_then(|v| v.parse::<i64>().ok());
                time = n("t").map_or(time, |v| v as u64);
                let d = n("d").filter(|&d| d > 0).ok_or("A DASH timeline entry has no duration")? as u64;
                let repeats = match n("r").unwrap_or(0) {
                    // Repeat until the next entry's start, or the end of the period.
                    -1 => {
                        let end = ss.get(k + 1).and_then(|x| x.attr("t")).and_then(|v| v.parse::<u64>().ok())
                            .or(total.map(|secs| first + (secs * scale as f64).round() as u64))
                            .ok_or("A DASH timeline repeats to an unknown end")?;
                        end.saturating_sub(time).div_ceil(d).max(1) - 1
                    }
                    r => r.max(0) as u64,
                };
                for _ in 0..=repeats {
                    pl.segments.push(seg(fill(media, rep, number, time), None, pl.segments.len() as u64));
                    (time, number) = (time + d, number + 1);
                }
            }
        } else {
            let d = t("duration").and_then(|v| v.parse::<f64>().ok()).filter(|&d| d > 0.0).ok_or("The DASH template has no segment duration")?;
            let count = (total.ok_or("The DASH manifest has no duration")? * scale as f64 / d).ceil() as u64;
            for i in 0..count {
                pl.segments.push(seg(fill(media, rep, number, (i as f64 * d) as u64), None, i));
                number += 1;
            }
        }
    }
    if pl.segments.is_empty() {
        return Err("The DASH representation has no segments".into());
    }
    Ok(pl)
}

#[cfg(test)]
mod tests {
    #[test]
    fn base_urls() {
        let mpd = r#"<MPD><Period><AdaptationSet id="0" maxHeight="1280"><Representation id="1v" mimeType="video/mp4" codecs="avc1.64001F" width="720" height="1280" frameRate="30" bandwidth="3140618" FBContentLength="1949801"><BaseURL>https://cdn/v.mp4?a=1&amp;b=2</BaseURL><SegmentBase indexRange="0-1"/></Representation></AdaptationSet>
            <AdaptationSet contentType="audio"><Representation id="2a" mimeType="audio/mp4" codecs="mp4a.40.5" bandwidth="64000"><BaseURL>a.mp4</BaseURL></Representation><Representation id="3" mimeType="audio/mp4"><SegmentTemplate media="x"/></Representation></AdaptationSet></Period></MPD>"#;
        let f = super::base_url_formats(mpd, "https://cdn/dir/m.mpd");
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].url.as_str(), f[0].height, f[0].fps, f[0].filesize), ("https://cdn/v.mp4?a=1&b=2", Some(1280), Some(30), Some(1949801)));
        assert_eq!((f[0].vcodec.as_deref(), f[0].acodec.as_deref()), (Some("avc1.64001F"), None));
        assert_eq!((f[1].url.as_str(), f[1].ext.as_str(), f[1].acodec.as_deref(), f[1].vcodec.as_deref()), ("https://cdn/dir/a.mp4", "m4a", Some("mp4a.40.5"), None));
    }

    use crate::model::Protocol;

    fn urls(pl: &crate::hls::MediaPlaylist) -> Vec<&str> {
        pl.segments.iter().map(|s| s.url.as_str()).collect()
    }

    #[test]
    fn duration_template_inherits_base_urls_and_numbers_from_one() {
        // 10 s at 4 s per segment: 3 segments. BaseURLs nest MPD > Period > AdaptationSet.
        let mpd = r#"<?xml version="1.0"?><MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT10S"><BaseURL>https://cdn/root/</BaseURL>
            <Period><BaseURL>p/</BaseURL><AdaptationSet mimeType="video/mp4" lang="en"><BaseURL>v/</BaseURL>
            <SegmentTemplate timescale="1000" duration="4000" media="$RepresentationID$/$Number%05d$_$Bandwidth$.m4s" initialization="$RepresentationID$/init.mp4"/>
            <Representation id="hi" bandwidth="800" height="720" codecs="avc1.64001f" frameRate="30000/1001"/>
            </AdaptationSet></Period></MPD>"#;
        let f = super::formats(mpd, "https://cdn/m.mpd").unwrap();
        assert_eq!((f[0].id.as_str(), f[0].protocol, f[0].url.as_str(), f[0].height, f[0].fps), ("dash-hi", Protocol::Dash, "https://cdn/m.mpd", Some(720), Some(30000)));
        let pl = super::media_playlist(mpd, "https://cdn/m.mpd", "hi").unwrap();
        assert_eq!(pl.init.as_ref().unwrap().url, "https://cdn/root/p/v/hi/init.mp4");
        assert_eq!(urls(&pl), ["https://cdn/root/p/v/hi/00001_800.m4s", "https://cdn/root/p/v/hi/00002_800.m4s", "https://cdn/root/p/v/hi/00003_800.m4s"]);
    }

    #[test]
    fn timeline_repeats_including_to_the_period_end() {
        // r="1": two 2 s segments from t=100; then r="-1" runs to the end of the 10 s period (100 + 10000 units).
        let mpd = r#"<MPD type="static"><Period duration="PT10S"><AdaptationSet contentType="audio">
            <SegmentTemplate timescale="1000" startNumber="7" media="a_$Time$_$Number$.m4s"><SegmentTimeline><S t="100" d="2000" r="1"/><S d="3000" r="-1"/></SegmentTimeline></SegmentTemplate>
            <Representation id="a" mimeType="audio/mp4" bandwidth="1"/></AdaptationSet></Period></MPD>"#;
        let pl = super::media_playlist(mpd, "https://cdn/x/m.mpd", "a").unwrap();
        assert_eq!(urls(&pl), ["https://cdn/x/a_100_7.m4s", "https://cdn/x/a_2100_8.m4s", "https://cdn/x/a_4100_9.m4s", "https://cdn/x/a_7100_10.m4s"]);
        assert!(pl.init.is_none());
    }

    #[test]
    fn representation_template_overrides_the_adaptation_set() {
        let mpd = r#"<MPD><Period duration="PT4S"><AdaptationSet mimeType="video/mp4"><SegmentTemplate timescale="1" duration="2" media="set_$Number$.m4s"/>
            <Representation id="r"><SegmentTemplate media="rep_$Number$.m4s"/></Representation></AdaptationSet></Period></MPD>"#;
        assert_eq!(urls(&super::media_playlist(mpd, "https://c/m.mpd", "r").unwrap()), ["https://c/rep_1.m4s", "https://c/rep_2.m4s"]);
    }

    #[test]
    fn segment_list_with_byte_ranges() {
        let mpd = r#"<MPD><Period><AdaptationSet mimeType="audio/mp4"><Representation id="1"><BaseURL>a.mp4</BaseURL>
            <SegmentList><Initialization range="0-99"/><SegmentURL mediaRange="100-199"/><SegmentURL mediaRange="200-349"/></SegmentList></Representation></AdaptationSet></Period></MPD>"#;
        let pl = super::media_playlist(mpd, "https://c/m.mpd", "1").unwrap();
        assert_eq!(pl.init.map(|i| (i.url, i.range)), Some(("https://c/a.mp4".to_string(), Some((0, 100)))));
        assert_eq!(pl.segments.iter().map(|s| s.range).collect::<Vec<_>>(), [Some((100, 100)), Some((200, 150))]);
    }

    #[test]
    fn single_files_stay_https_and_unsupported_manifests_are_refused() {
        let file = r#"<MPD><Period><AdaptationSet mimeType="video/mp4"><Representation id="v" height="1080"><BaseURL>v.mp4</BaseURL><SegmentBase indexRange="0-9"/></Representation></AdaptationSet>
            <AdaptationSet mimeType="application/ttml+xml"><Representation id="t"><BaseURL>t.xml</BaseURL></Representation></AdaptationSet></Period></MPD>"#;
        let f = super::formats(file, "https://c/d/m.mpd").unwrap();
        assert_eq!((f.len(), f[0].protocol, f[0].url.as_str()), (1, Protocol::Https, "https://c/d/v.mp4"));
        let err = |m: &str| super::formats(m, "https://c/m.mpd").unwrap_err();
        assert!(err(r#"<MPD type="dynamic"><Period/></MPD>"#).contains("Live"));
        assert!(err("<MPD><Period/><Period/></MPD>").contains("2 periods"));
        assert!(err(r#"<MPD><Period><AdaptationSet mimeType="video/mp4"><ContentProtection schemeIdUri="x"/><Representation id="1"><BaseURL>v.mp4</BaseURL></Representation></AdaptationSet></Period></MPD>"#).contains("DRM"));
        assert!(err("<MPD><Period>").contains("XML"));
    }

    #[test]
    fn iso_durations() {
        assert_eq!(super::iso_seconds("PT0H10M54.00S"), Some(654.0));
        assert_eq!(super::iso_seconds("P1DT1S"), Some(86401.0));
        assert_eq!(super::iso_seconds("P1Y"), None);
    }
}
