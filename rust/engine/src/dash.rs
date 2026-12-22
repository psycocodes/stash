//! DASH manifests. `base_url_formats` reads the single-file representations Instagram and Facebook
//! inline. `formats` and `media_playlist` read a whole static MPD: representations built from
//! `SegmentTemplate` (`$Number$`, `$Time$`, `SegmentTimeline`) or `SegmentList` become
//! `Protocol::Dash` formats whose segments download like an HLS media playlist; single files stay
//! HTTPS. Live (`type="dynamic"`) and multi-period manifests are refused, and DRM-protected
//! representations are skipped.

use crate::hls::{MAX_SEGMENTS, MediaPlaylist, Segment, charge_url_bytes, resolve};
use crate::http::TEXT_LIMIT;
use crate::model::{Format, Protocol, Subtitle};
use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

const MAX_XML_DEPTH: usize = 64;
const MAX_XML_ELEMENTS: usize = 300_000;
const MAX_INLINE_REPRESENTATIONS: usize = 4_096;
const MAX_TEMPLATE_BYTES: usize = 64 * 1024;
const MAX_FIELD_WIDTH: usize = 32;

fn check_size(text: &str) -> Result<(), String> {
    if text.len() as u64 > TEXT_LIMIT {
        return Err(format!("DASH manifest exceeds the {TEXT_LIMIT}-byte manifest limit"));
    }
    Ok(())
}

fn check_segment_count(added: u64, existing: usize) -> Result<(), String> {
    if added > (MAX_SEGMENTS - existing) as u64 {
        return Err(format!("DASH representation exceeds the {MAX_SEGMENTS}-segment limit"));
    }
    Ok(())
}

fn attr(tag: &str, key: &str) -> Option<String> {
    static ATTRS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\s([\w:-]+)="([^"]*)""#).unwrap());
    ATTRS.captures_iter(tag).find(|c| &c[1] == key).map(|c| ytdlp_utils::unescape_html(&c[2]))
}

/// Formats for every BaseURL representation in `mpd` (relative URLs resolved against `base`).
pub fn base_url_formats(mpd: &str, base: &str) -> Vec<Format> {
    try_base_url_formats(mpd, base).unwrap_or_default()
}

pub fn try_base_url_formats(mpd: &str, base: &str) -> Result<Vec<Format>, String> {
    check_size(mpd)?;
    static SET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<AdaptationSet\b([^>]*)>(.*?)</AdaptationSet>").unwrap());
    static REP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<Representation\b([^>]*?)(?:/>|>(.*?)</Representation>)").unwrap());
    static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<BaseURL[^>]*>(.*?)</BaseURL>").unwrap());
    let mut out = Vec::new();
    let mut count = 0;
    let mut url_bytes = 0;
    for set in SET.captures_iter(mpd) {
        let (set_attrs, body) = (&set[1], &set[2]);
        for rep in REP.captures_iter(body) {
            count += 1;
            if count > MAX_INLINE_REPRESENTATIONS {
                return Err(format!("Inline DASH manifest exceeds the {MAX_INLINE_REPRESENTATIONS}-representation limit"));
            }
            let (a, inner) = (&rep[1], rep.get(2).map_or("", |m| m.as_str()));
            let Some(u) = URL.captures(inner) else { continue };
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
            charge_url_bytes(&mut url_bytes, url.len(), "Inline DASH manifest")?;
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
                animated_gif: false,
                headers: vec![],
            });
        }
    }
    Ok(out)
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

/// The root element of a bounded, well-nested manifest.
fn parse(xml: &str) -> Result<Node, String> {
    const INVALID_XML: &str = "The DASH manifest is not valid XML";
    check_size(xml)?;
    static ATTRS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([\w:.-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
    let mut stack = vec![Node::default()];
    let mut rest = xml;
    let mut elements = 0;
    while let Some(lt) = rest.find('<') {
        if !rest[..lt].trim().is_empty() {
            stack.last_mut().ok_or(INVALID_XML)?.text.push_str(&ytdlp_utils::unescape_html(&rest[..lt]));
        }
        rest = &rest[lt..];
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = &r[r.find("-->").ok_or(INVALID_XML)? + 3..];
            continue;
        }
        if let Some(r) = rest.strip_prefix("<![CDATA[") {
            let e = r.find("]]>").ok_or(INVALID_XML)?;
            stack.last_mut().ok_or(INVALID_XML)?.text.push_str(&r[..e]);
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
        }).ok_or(INVALID_XML)?.0;
        let tag = &rest[1..gt];
        rest = &rest[gt + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if tag.starts_with('/') {
            let done = stack.pop().ok_or(INVALID_XML)?;
            stack.last_mut().ok_or(INVALID_XML)?.kids.push(done);
            continue;
        }
        // The stack includes an artificial root at index 0. A self-closing tag still counts.
        if stack.len() > MAX_XML_DEPTH {
            return Err(format!("DASH manifest exceeds the {MAX_XML_DEPTH}-level XML nesting limit"));
        }
        elements += 1;
        if elements > MAX_XML_ELEMENTS {
            return Err(format!("DASH manifest exceeds the {MAX_XML_ELEMENTS}-element XML limit"));
        }
        let closed = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let name = tag.split(|c: char| c.is_whitespace()).next().unwrap_or("");
        let node = Node {
            name: name.rsplit(':').next().unwrap_or(name).to_string(),
            attrs: ATTRS
                .captures_iter(&tag[name.len()..])
                .map(|c| (c[1].rsplit(':').next().unwrap_or(&c[1]).to_string(), ytdlp_utils::unescape_html(c.get(2).or(c.get(3)).map_or("", |m| m.as_str()))))
                .collect(),
            ..Node::default()
        };
        if closed {
            stack.last_mut().ok_or(INVALID_XML)?.kids.push(node);
        } else {
            stack.push(node);
        }
    }
    if stack.len() != 1 {
        return Err(INVALID_XML.into());
    }
    stack.pop().and_then(|root| root.kids.into_iter().next()).ok_or_else(|| INVALID_XML.into())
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
        let set_protected = set.kid("ContentProtection").is_some();
        for rep in set.all("Representation") {
            if set_protected || rep.kid("ContentProtection").is_some() {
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
fn fill(template: &str, rep: &Node, number: u64, time: u64) -> Result<String, String> {
    static FIELDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$(RepresentationID|Bandwidth|Number|Time|)(?:%0?([0-9]+)d)?\$").unwrap());
    let size_error = || format!("DASH segment template exceeds the {MAX_TEMPLATE_BYTES}-byte URL limit");
    if template.len() > MAX_TEMPLATE_BYTES {
        return Err(size_error());
    }
    let mut out = String::with_capacity(template.len());
    let mut end = 0;
    for c in FIELDS.captures_iter(template) {
        let field = c.get(0).unwrap();
        let w = match c.get(2) {
            None => 0,
            Some(width) => width.as_str().parse::<usize>().ok().filter(|w| *w <= MAX_FIELD_WIDTH)
                .ok_or_else(|| format!("DASH segment template exceeds the {MAX_FIELD_WIDTH}-digit field width limit"))?,
        };
        let value = match &c[1] {
            "RepresentationID" => Cow::Borrowed(rep.attr("id").unwrap_or("")),
            "Bandwidth" => Cow::Owned(format!("{:0w$}", rep.attr("bandwidth").and_then(|b| b.parse::<u64>().ok()).unwrap_or(0))),
            "Number" => Cow::Owned(format!("{number:0w$}")),
            "Time" => Cow::Owned(format!("{time:0w$}")),
            _ => Cow::Borrowed("$"),
        };
        let literal = &template[end..field.start()];
        if out.len() + literal.len() + value.len() > MAX_TEMPLATE_BYTES {
            return Err(size_error());
        }
        out.push_str(literal);
        out.push_str(&value);
        end = field.end();
    }
    let tail = &template[end..];
    if out.len() + tail.len() > MAX_TEMPLATE_BYTES {
        return Err(size_error());
    }
    out.push_str(tail);
    Ok(out)
}

/// Formats for a static MPD fetched from `url`.
pub fn formats(mpd: &str, url: &str) -> Result<Vec<Format>, String> {
    let root = parse(mpd)?;
    let (period, reps) = representations(&root)?;
    let mut out = vec![];
    let mut url_bytes = 0;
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
        charge_url_bytes(&mut url_bytes, file.as_deref().unwrap_or(url).len(), "DASH manifest")?;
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
            animated_gif: false,
            headers: vec![],
        });
    }
    if out.is_empty() {
        return Err("The DASH manifest has no audio or video this app can download".into());
    }
    Ok(out)
}

/// Single-file text tracks of a static MPD fetched from `url`: AdaptationSets of `contentType="text"` or a
/// `text/*` or TTML `mimeType` whose Representation has a `BaseURL`. WebVTT is `vtt`, TTML is `ttml` (saved as
/// is; there is no converter). One track per language, WebVTT before TTML, forced ones last.
/// Not saved: segmented text (SegmentTemplate or SegmentList, including `wvtt`/`stpp` in MP4 segments), which
/// would need an MP4 box parser, and DRM-protected tracks.
pub fn subtitles(mpd: &str, url: &str) -> Vec<Subtitle> {
    let Ok(root) = parse(mpd) else { return vec![] };
    let Some(period) = root.all("Period").next() else { return vec![] };
    let mut found: Vec<(bool, Subtitle)> = vec![];
    for set in period.all("AdaptationSet") {
        for rep in set.all("Representation") {
            let chain = [&root, period, set, rep];
            let get = |k: &str| rep.attr(k).or(set.attr(k)).unwrap_or("");
            let (mime, content) = (get("mimeType"), get("contentType"));
            let text = content == "text" || mime.starts_with("text/") || mime.contains("ttml");
            let segmented = nearest(&chain, "SegmentTemplate").is_some() || nearest(&chain, "SegmentList").is_some();
            if !text || segmented || rep.kid("BaseURL").is_none() || set.kid("ContentProtection").or(rep.kid("ContentProtection")).is_some() {
                continue;
            }
            let file = chain.iter().filter_map(|n| n.kid("BaseURL")).fold(url.to_string(), |b, u| resolve(&b, u.text.trim()));
            let path = file.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
            let ext = if mime == "text/vtt" || path.ends_with(".vtt") {
                "vtt"
            } else if mime.contains("ttml") || [".ttml", ".xml", ".dfxp"].iter().any(|e| path.ends_with(e)) {
                "ttml"
            } else {
                continue;
            };
            let lang = Some(get("lang")).filter(|l| !l.is_empty()).unwrap_or("und").to_string();
            let name = set.kid("Label").map(|l| l.text.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| lang.clone());
            let forced = set.all("Role").any(|r| matches!(r.attr("value"), Some("forced-subtitle" | "forced_subtitle")));
            found.push((forced, Subtitle { lang, name, url: file, ext: ext.into(), auto: false }));
        }
    }
    found.sort_by_key(|(forced, s)| (*forced, s.ext != "vtt"));
    let mut seen = std::collections::HashSet::new();
    found.into_iter().map(|(_, s)| s).filter(|s| seen.insert(s.lang.clone())).collect()
}

/// The segments of representation `id` in a static MPD fetched from `url`, as an HLS-style media playlist.
pub fn media_playlist(mpd: &str, url: &str, id: &str) -> Result<MediaPlaylist, String> {
    let root = parse(mpd)?;
    let (period, reps) = representations(&root)?;
    let (set, rep) = reps.into_iter().find(|(_, r)| r.attr("id") == Some(id)).ok_or("The DASH representation is gone from the manifest")?;
    let chain = [&root, period, set, rep];
    let base = chain.iter().filter_map(|n| n.kid("BaseURL")).fold(url.to_string(), |b, u| resolve(&b, u.text.trim()));
    let total = period.attr("duration").or(root.attr("mediaPresentationDuration")).and_then(iso_seconds);
    let mut url_bytes = 0;
    let mut seg = |u: &str, range: Option<(u64, u64)>, seq: u64, duration: f64| {
        let url = resolve(&base, u);
        charge_url_bytes(&mut url_bytes, url.len(), "DASH representation")?;
        Ok::<_, String>(Segment { url, range, key: None, seq, duration })
    };
    // "a-b" byte ranges as (offset, length).
    let range = |r: Option<&str>| -> Result<Option<(u64, u64)>, String> {
        let Some((a, b)) = r.and_then(|r| r.split_once('-')) else { return Ok(None) };
        let (Ok(start), Ok(end)) = (a.parse::<u64>(), b.parse::<u64>()) else { return Ok(None) };
        let length = end.checked_add(1).and_then(|exclusive| exclusive.checked_sub(start))
            .filter(|&length| length != 0).ok_or("DASH segment byte range exceeds supported offsets")?;
        Ok(Some((start, length)))
    };
    let mut pl = MediaPlaylist { live: false, ..Default::default() };
    if let Some(list) = nearest(&chain, "SegmentList") {
        check_segment_count(list.all("SegmentURL").count() as u64, 0)?;
        if let Some(init) = list.kid("Initialization") {
            pl.init = Some(seg(init.attr("sourceURL").unwrap_or(""), range(init.attr("range"))?, 0, 0.0)?);
        }
        let n = |k: &str| list.attr(k).and_then(|v| v.parse::<f64>().ok()).filter(|n| *n > 0.0);
        let duration = n("duration").map_or(0.0, |d| d / n("timescale").unwrap_or(1.0)); // 0: not said
        for (i, s) in list.all("SegmentURL").enumerate() {
            pl.segments.push(seg(s.attr("media").unwrap_or(""), range(s.attr("mediaRange"))?, i as u64, duration)?);
        }
    } else {
        // Template attributes are inherited from Period to AdaptationSet to Representation.
        let templates: Vec<&Node> = chain.iter().filter_map(|n| n.kid("SegmentTemplate")).collect();
        let t = |k: &str| templates.iter().rev().find_map(|n| n.attr(k));
        let media = t("media").ok_or("The DASH representation has no segment template")?;
        let scale = t("timescale").and_then(|v| v.parse::<u64>().ok()).unwrap_or(1).max(1);
        let mut number = t("startNumber").and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
        if let Some(init) = t("initialization") {
            pl.init = Some(seg(&fill(init, rep, number, 0)?, None, 0, 0.0)?);
        }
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
                            .or(total.map(|secs| first.saturating_add((secs * scale as f64).round() as u64)))
                            .ok_or("A DASH timeline repeats to an unknown end")?;
                        end.saturating_sub(time).div_ceil(d).max(1) - 1
                    }
                    r => r.max(0) as u64,
                };
                check_segment_count(repeats + 1, pl.segments.len())?;
                for _ in 0..=repeats {
                    pl.segments.push(seg(&fill(media, rep, number, time)?, None, pl.segments.len() as u64, d as f64 / scale as f64)?);
                    time = time.checked_add(d).ok_or("DASH timeline exceeds supported timestamps")?;
                    number = number.checked_add(1).ok_or("DASH template exceeds supported segment numbers")?;
                }
            }
        } else {
            let d = t("duration").and_then(|v| v.parse::<f64>().ok()).filter(|&d| d > 0.0).ok_or("The DASH template has no segment duration")?;
            let count = (total.ok_or("The DASH manifest has no duration")? * scale as f64 / d).ceil() as u64;
            check_segment_count(count, 0)?;
            for i in 0..count {
                pl.segments.push(seg(&fill(media, rep, number, (i as f64 * d) as u64)?, None, i, d / scale as f64)?);
                number = number.checked_add(1).ok_or("DASH template exceeds supported segment numbers")?;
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
    const URL: &str = "https://cdn.test/manifest.mpd";

    #[test]
    fn refuses_oversized_and_deep_dash_xml() {
        use super::{MAX_XML_DEPTH, MAX_XML_ELEMENTS, TEXT_LIMIT, formats, try_base_url_formats};

        let too_long = " ".repeat(TEXT_LIMIT as usize + 1);
        assert!(formats(&too_long, URL).unwrap_err().contains("byte manifest limit"));
        assert!(try_base_url_formats(&too_long, URL).unwrap_err().contains("byte manifest limit"));
        let open = "<x>".repeat(MAX_XML_DEPTH - 1);
        let close = "</x>".repeat(MAX_XML_DEPTH - 1);
        assert!(super::parse(&format!("<MPD>{open}{close}</MPD>")).is_ok());
        let nested = format!("<MPD>{open}<x/>{close}</MPD>");
        assert!(formats(&nested, URL).unwrap_err().contains("nesting limit"));
        let broad = format!("<MPD>{}</MPD>", "<x/>".repeat(MAX_XML_ELEMENTS));
        assert!(formats(&broad, URL).unwrap_err().contains("element XML limit"));
    }

    #[test]
    fn refuses_excessive_dash_segment_counts() {
        use super::{MAX_SEGMENTS, media_playlist};

        let check = |segments: &str| {
            let mpd = format!("<MPD mediaPresentationDuration=\"PT200001S\"><Period><AdaptationSet><Representation id=\"v\">{segments}</Representation></AdaptationSet></Period></MPD>");
            let err = media_playlist(&mpd, URL, "v").unwrap_err();
            assert!(err.contains("200000-segment limit"), "{err}");
        };
        check(r#"<SegmentTemplate duration="1" media="$Number$.m4s"/>"#);
        for repeat in ["200000", "-1"] {
            check(&format!(r#"<SegmentTemplate media="$Number$.m4s"><SegmentTimeline><S d="1" r="{repeat}"/></SegmentTimeline></SegmentTemplate>"#));
        }
        check(&format!("<SegmentList>{}</SegmentList>", "<SegmentURL/>".repeat(MAX_SEGMENTS + 1)));
    }

    #[test]
    fn refuses_dash_template_width_and_output_amplification() {
        let playlist = |media: &str, duration: u32, id: &str| {
            let mpd = format!(r#"<MPD mediaPresentationDuration="PT{duration}S"><Period><AdaptationSet><Representation id="{id}"><SegmentTemplate duration="1" media="{media}"/></Representation></AdaptationSet></Period></MPD>"#);
            super::media_playlist(&mpd, URL, id).unwrap_err()
        };
        assert!(playlist("$Number%099999999999999999999d$.m4s", 1, "v").contains("field width limit"));
        let long_id = "a".repeat(1024);
        assert!(playlist(&"$RepresentationID$".repeat(65), 1, &long_id).contains("byte URL limit"));
        let path = "a".repeat(32 * 1024);
        assert!(playlist(&path, 1024, "v").contains("expanded URL limit"));
    }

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
        assert_eq!(pl.segments.iter().map(|s| s.duration).collect::<Vec<_>>(), [2.0, 2.0, 3.0, 3.0]);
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
    fn single_file_text_tracks_become_subtitles() {
        let mpd = r#"<MPD type="static"><Period><BaseURL>https://c/d/</BaseURL>
            <AdaptationSet mimeType="video/mp4"><Representation id="v"><BaseURL>v.mp4</BaseURL></Representation></AdaptationSet>
            <AdaptationSet mimeType="application/ttml+xml" lang="en"><Role value="subtitle"/><Representation id="t1"><BaseURL>en.xml</BaseURL></Representation></AdaptationSet>
            <AdaptationSet contentType="text" lang="en"><Label>English</Label><Representation id="t2" mimeType="text/vtt"><BaseURL>en.vtt?x=1</BaseURL></Representation></AdaptationSet>
            <AdaptationSet contentType="text" lang="fr"><Role value="forced-subtitle"/><Representation id="t3" mimeType="text/vtt"><BaseURL>fr-forced.vtt</BaseURL></Representation></AdaptationSet>
            <AdaptationSet contentType="text" lang="fr"><Representation id="t4" mimeType="text/vtt"><BaseURL>fr.vtt</BaseURL></Representation></AdaptationSet>
            <AdaptationSet contentType="text" lang="de"><Representation id="t5" mimeType="application/mp4" codecs="stpp"><SegmentTemplate media="de_$Number$.m4s" duration="2"/></Representation></AdaptationSet>
            <AdaptationSet contentType="text" lang="es"><Representation id="t6" mimeType="text/vtt"><SegmentTemplate media="es_$Number$.vtt" duration="2"/></Representation></AdaptationSet>
            <AdaptationSet contentType="text" lang="it"><ContentProtection/><Representation id="t7" mimeType="text/vtt"><BaseURL>it.vtt</BaseURL></Representation></AdaptationSet>
            </Period></MPD>"#;
        let got: Vec<(String, String, String, String)> = super::subtitles(mpd, "https://c/m.mpd").into_iter().map(|s| (s.lang, s.name, s.ext, s.url)).collect();
        let row = |a: &str, b: &str, c: &str, d: &str| (a.to_string(), b.to_string(), c.to_string(), d.to_string());
        // One per language (the WebVTT English beats the TTML one); the forced French one comes after the full one.
        assert_eq!(got, [row("en", "English", "vtt", "https://c/d/en.vtt?x=1"), row("fr", "fr", "vtt", "https://c/d/fr.vtt")]);
    }

    #[test]
    fn ttml_without_a_vtt_twin_is_kept_as_ttml() {
        let mpd = r#"<MPD><Period><AdaptationSet mimeType="application/ttml+xml" lang="de"><Representation id="8"><BaseURL>German_track.xml</BaseURL></Representation></AdaptationSet></Period></MPD>"#;
        let s = super::subtitles(mpd, "https://c/x/m.mpd");
        assert_eq!((s.len(), s[0].ext.as_str(), s[0].url.as_str()), (1, "ttml", "https://c/x/German_track.xml"));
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
