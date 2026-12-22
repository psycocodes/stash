//! Minimal HLS (m3u8) parsing: master variants and media segment lists.

use crate::http::TEXT_LIMIT;

pub(crate) const MAX_SEGMENTS: usize = 200_000;
const MAX_MASTER_ENTRIES: usize = 4_096;
const MAX_EXPANDED_URL_BYTES: usize = 32 * 1024 * 1024;

pub(crate) fn charge_url_bytes(total: &mut usize, added: usize, manifest: &str) -> Result<(), String> {
    *total += added;
    if *total > MAX_EXPANDED_URL_BYTES {
        return Err(format!("{manifest} exceeds the {MAX_EXPANDED_URL_BYTES}-byte expanded URL limit"));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub url: String,
    pub bandwidth: u64,
    pub height: Option<u32>,
    pub codecs: Option<String>,
    /// Separate audio rendition playlist, when the variant references one with a URI.
    pub audio_url: Option<String>,
}

/// The tallest variant within `max_height` (the smallest one when none fits). At equal height H.264
/// beats HEVC, Dolby Vision, AV1 and VP9, which some players cannot decode; then the higher bandwidth wins.
pub fn pick_variant(vs: &[Variant], max_height: Option<u32>) -> Option<&Variant> {
    const NEWER: [&str; 6] = ["hev1", "hvc1", "dvh1", "dvhe", "av01", "vp09"];
    let plain = |v: &Variant| v.codecs.as_deref().is_none_or(|c| !NEWER.iter().any(|n| c.contains(n)));
    vs.iter()
        .filter(|v| max_height.is_none_or(|m| v.height.is_none_or(|h| h <= m)))
        .max_by_key(|v| (v.height.unwrap_or(0), plain(v), v.bandwidth))
        .or_else(|| vs.iter().min_by_key(|v| v.bandwidth))
}

/// One media segment: a URL, or a byte range `(offset, length)` of it (`#EXT-X-BYTERANGE`),
/// and for AES-128 streams the key URL and IV.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub url: String,
    pub range: Option<(u64, u64)>,
    pub key: Option<(String, [u8; 16])>,
    /// Media sequence number, which identifies the segment across reloads of a live playlist.
    pub seq: u64,
    /// In seconds, as the playlist says.
    pub duration: f64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct MediaPlaylist {
    /// fMP4 initialisation segment (`#EXT-X-MAP`).
    pub init: Option<Segment>,
    pub segments: Vec<Segment>,
    /// Encrypted with something other than AES-128 (SAMPLE-AES, DRM), which is not supported.
    pub encrypted: bool,
    /// A live (or still growing event) playlist: no `#EXT-X-ENDLIST` and not typed VOD.
    pub live: bool,
    /// `#EXT-X-TARGETDURATION` in seconds: how often a live playlist should be reloaded.
    pub target: u64,
}

impl MediaPlaylist {
    /// The whole length in seconds; 0 when the playlist does not say.
    pub fn length(&self) -> f64 {
        self.segments.iter().map(|s| s.duration).sum()
    }

    /// Keep only the segments that hold `start` to `end`, and the one before them: a segment need not begin
    /// with a keyframe, and the durations in a playlist can be rounded. Returns where the first one begins.
    pub fn keep(&mut self, start: f64, end: Option<f64>) -> Result<f64, String> {
        let length = self.length();
        if self.live || length <= 0.0 {
            return Err(if self.live { crate::part::OF_LIVE } else { "This stream does not say how long its pieces are, so a part of it cannot be saved" }.into());
        }
        crate::part::check_start(start, length)?;
        let starts: Vec<f64> = self.segments.iter().scan(0.0, |t, s| Some(std::mem::replace(t, *t + s.duration))).collect();
        let first = starts.partition_point(|&t| t <= start).saturating_sub(2);
        let last = end.map_or(starts.len(), |e| starts.partition_point(|&t| t < e));
        self.segments = self.segments.drain(first..last).collect();
        Ok(starts[first])
    }
}

/// `0x…` hex IV.
fn iv(v: &str) -> Option<[u8; 16]> {
    let h = v.strip_prefix("0x").or(v.strip_prefix("0X"))?;
    u128::from_str_radix(h, 16).ok().map(u128::to_be_bytes)
}

/// `"length[@offset]"`; without an offset the range continues where the previous one of the same URL ended.
fn byterange(v: &str, prev_end: u64) -> Result<(u64, u64), String> {
    let invalid = |_| "Invalid HLS byte range";
    let (len, off) = match v.trim().split_once('@') {
        Some((l, o)) => (l.parse::<u64>().map_err(invalid)?, o.parse().map_err(invalid)?),
        None => (v.trim().parse::<u64>().map_err(invalid)?, prev_end),
    };
    if len == 0 || off.checked_add(len).is_none() {
        return Err("HLS byte range exceeds supported offsets".into());
    }
    Ok((off, len))
}

fn attr(line: &str, key: &str) -> Option<String> {
    // Attribute lists: KEY=value or KEY="quoted, value"
    let mut rest = line.split_once(':')?.1;
    while !rest.is_empty() {
        let (k, v) = rest.split_once('=')?;
        let (val, next) = if let Some(q) = v.strip_prefix('"') {
            let end = q.find('"')?;
            (&q[..end], q[end + 1..].trim_start_matches(','))
        } else {
            match v.find(',') {
                Some(i) => (&v[..i], &v[i + 1..]),
                None => (v, ""),
            }
        };
        if k.trim() == key {
            return Some(val.to_string());
        }
        rest = next;
    }
    None
}

/// Absolute URL of `rel`, without its `#fragment` (Dailymotion's `#cell=…` must not be sent).
pub fn resolve(base: &str, rel: &str) -> String {
    let mut u = match url::Url::parse(base).and_then(|b| b.join(rel)) {
        Ok(u) => u,
        Err(_) => return rel.split('#').next().unwrap_or(rel).to_string(),
    };
    u.set_fragment(None);
    // Signed playlists (CloudFront for Loom, Akamai tokens for Chzzk) need the parent's query on
    // every child URL, which a relative reference drops.
    const TOKENS: [&str; 4] = ["Key-Pair-Id=", "__gda__=", "hdnts=", "hdnea="];
    if u.query().is_none()
        && let Some(q) = url::Url::parse(base).ok().and_then(|b| b.query().filter(|q| TOKENS.iter().any(|t| q.contains(t))).map(str::to_string))
    {
        u.set_query(Some(&q));
    }
    u.to_string()
}

/// Uri lines that are themselves playlists.
fn playlist_line(l: &str) -> bool {
    !l.is_empty() && !l.starts_with('#') && l.split(['?', '#']).next().is_some_and(|p| p.ends_with(".m3u8"))
}

/// A master playlist; also the bare form (Kick clips) that only points at one media playlist.
pub fn is_master(text: &str) -> bool {
    text.contains("#EXT-X-STREAM-INF") || (!text.contains("#EXTINF") && text.lines().map(str::trim).any(playlist_line))
}

/// Validate input size before resolving URLs or allocating playlist entries.
pub(crate) fn check_limits(text: &str) -> Result<(), String> {
    if text.len() as u64 > TEXT_LIMIT {
        return Err(format!("HLS playlist exceeds the {TEXT_LIMIT}-byte manifest limit"));
    }
    let (mut uris, mut renditions) = (0, 0);
    for line in text.lines().map(str::trim) {
        if !line.is_empty() && !line.starts_with('#') {
            uris += 1;
            if uris > MAX_SEGMENTS {
                return Err(format!("HLS playlist exceeds the {MAX_SEGMENTS}-segment limit"));
            }
        } else if line.starts_with("#EXT-X-MEDIA:") {
            renditions += 1;
            if renditions > MAX_MASTER_ENTRIES {
                return Err(format!("HLS playlist exceeds the {MAX_MASTER_ENTRIES}-rendition limit"));
            }
        }
    }
    if uris > MAX_MASTER_ENTRIES && is_master(text) {
        return Err(format!("HLS master playlist exceeds the {MAX_MASTER_ENTRIES}-variant limit"));
    }
    Ok(())
}

/// Compatibility entry point. Use `try_parse_master` to report limit errors.
pub fn parse_master(text: &str, base: &str) -> Vec<Variant> {
    try_parse_master(text, base).unwrap_or_default()
}

pub fn try_parse_master(text: &str, base: &str) -> Result<Vec<Variant>, String> {
    check_limits(text)?;
    let mut audio: Vec<(String, String)> = Vec::new(); // (group, uri)
    let mut url_bytes = 0;
    for l in text.lines() {
        if l.starts_with("#EXT-X-MEDIA:") && attr(l, "TYPE").as_deref() == Some("AUDIO")
            && let (Some(g), Some(u)) = (attr(l, "GROUP-ID"), attr(l, "URI"))
        {
            let default = attr(l, "DEFAULT").as_deref() == Some("YES");
            if default || !audio.iter().any(|(x, _)| *x == g) {
                audio.retain(|(x, _)| *x != g);
                let url = resolve(base, &u);
                charge_url_bytes(&mut url_bytes, url.len(), "HLS master playlist")?;
                audio.push((g, url));
            }
        }
    }
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for l in text.lines().map(str::trim) {
        if l.starts_with("#EXT-X-STREAM-INF:") {
            pending = Some(l.to_string());
        } else if !l.is_empty() && !l.starts_with('#') {
            if pending.is_none() && playlist_line(l) {
                pending = Some(String::new()); // bare pointer: a variant without attributes
            }
            if let Some(inf) = pending.take() {
                if out.len() == MAX_MASTER_ENTRIES {
                    return Err(format!("HLS master playlist exceeds the {MAX_MASTER_ENTRIES}-variant limit"));
                }
                let height = attr(&inf, "RESOLUTION").and_then(|r| r.split_once('x').and_then(|(_, h)| h.parse().ok()));
                let url = resolve(base, l);
                let audio_url = attr(&inf, "AUDIO").and_then(|g| audio.iter().find(|(x, _)| *x == g).map(|(_, u)| u));
                charge_url_bytes(&mut url_bytes, url.len() + audio_url.map_or(0, String::len), "HLS master playlist")?;
                out.push(Variant {
                    url,
                    bandwidth: attr(&inf, "BANDWIDTH").and_then(|b| b.parse().ok()).unwrap_or(0),
                    height,
                    codecs: attr(&inf, "CODECS"),
                    audio_url: audio_url.cloned(),
                });
            }
        }
    }
    Ok(out)
}

/// Compatibility entry point. Use `try_parse_media` to report limit errors.
pub fn parse_media(text: &str, base: &str) -> MediaPlaylist {
    try_parse_media(text, base).unwrap_or_default()
}

pub fn try_parse_media(text: &str, base: &str) -> Result<MediaPlaylist, String> {
    check_limits(text)?;
    let mut p = MediaPlaylist::default();
    let mut url_bytes = 0;
    let (mut pending, mut prev_end): (Option<String>, u64) = (None, 0);
    // Active AES-128 key (URL, explicit IV); without an IV the segment's media sequence number is used.
    type MediaKey = (String, Option<[u8; 16]>);
    let mut key: Option<MediaKey> = None;
    let mut seq = 0u64;
    let seg_key = |key: &Option<MediaKey>, seq| key.as_ref().map(|(u, iv)| (u.clone(), iv.unwrap_or(u128::from(seq).to_be_bytes())));
    let (mut ended, mut vod, mut twitch, mut ad) = (false, false, false, false);
    let mut duration = 0.0;
    for l in text.lines().map(str::trim) {
        if l.starts_with("#EXT-X-MAP:") {
            if let Some(u) = attr(l, "URI") {
                let url = resolve(base, &u);
                charge_url_bytes(&mut url_bytes, url.len() + key.as_ref().map_or(0, |(u, _)| u.len()), "HLS media playlist")?;
                let range = attr(l, "BYTERANGE").map(|r| byterange(&r, 0)).transpose()?;
                p.init = Some(Segment { url, range, key: seg_key(&key, seq), seq: 0, duration: 0.0 });
            } else {
                p.init = None;
            }
        } else if l == "#EXT-X-ENDLIST" {
            ended = true;
        } else if let Some(t) = l.strip_prefix("#EXT-X-PLAYLIST-TYPE:") {
            vod = t.trim() == "VOD";
        } else if let Some(t) = l.strip_prefix("#EXT-X-TARGETDURATION:") {
            p.target = t.trim().parse().unwrap_or(0);
        } else if l.starts_with("#EXT-X-TWITCH-") {
            twitch = true;
        } else if let Some(inf) = l.strip_prefix("#EXTINF:") {
            // Twitch titles its own live segments "live"; stitched-in ads carry other titles.
            duration = inf.split(',').next().and_then(|d| d.trim().parse().ok()).filter(|d: &f64| d.is_finite() && *d > 0.0).unwrap_or(0.0);
            ad = twitch && inf.split_once(',').is_some_and(|(_, t)| !t.trim().is_empty() && t.trim() != "live");
        } else if let Some(n) = l.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            seq = n.trim().parse().map_err(|_| "Invalid HLS media sequence")?;
        } else if l.starts_with("#EXT-X-KEY:") {
            match attr(l, "METHOD").as_deref() {
                Some("NONE") | None => key = None,
                Some("AES-128") => match attr(l, "URI") {
                    Some(u) => key = Some((resolve(base, &u), attr(l, "IV").and_then(|v| iv(&v)))),
                    None => p.encrypted = true,
                },
                Some(_) => p.encrypted = true,
            }
        } else if let Some(r) = l.strip_prefix("#EXT-X-BYTERANGE:") {
            pending = Some(r.to_string());
        } else if !l.is_empty() && !l.starts_with('#') {
            let url = resolve(base, l);
            let same = p.segments.last().is_some_and(|s| s.url == url);
            let range = pending.take().map(|r| byterange(&r, if same { prev_end } else { 0 })).transpose()?;
            prev_end = range.map_or(0, |(offset, length)| offset + length);
            if !std::mem::take(&mut ad) {
                charge_url_bytes(&mut url_bytes, url.len() + key.as_ref().map_or(0, |(u, _)| u.len()), "HLS media playlist")?;
                p.segments.push(Segment { url, range, key: seg_key(&key, seq), seq, duration });
            }
            duration = 0.0;
            seq = seq.checked_add(1).ok_or("HLS media sequence exceeds supported values")?;
        }
    }
    p.live = !ended && !vod;
    Ok(p)
}

/// Subtitle renditions of a master playlist: `(language, name, absolute playlist URL)`. Forced ones
/// (only the foreign-language lines) come after full ones, so a pick of one per language gets the full track.
pub fn subtitle_renditions(text: &str, base: &str) -> Vec<(String, String, String)> {
    if check_limits(text).is_err() {
        return Vec::new();
    }
    let renditions = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("#EXT-X-MEDIA:") && attr(l, "TYPE").as_deref() == Some("SUBTITLES"))
        .filter_map(|l| {
            let lang = attr(l, "LANGUAGE")?;
            let uri = attr(l, "URI")?;
            let name = attr(l, "NAME").unwrap_or_else(|| lang.clone());
            Some((attr(l, "FORCED").as_deref() == Some("YES"), (lang, name, resolve(base, &uri))))
        });
    let mut subs = Vec::new();
    let mut url_bytes = 0;
    for (forced, (lang, name, url)) in renditions {
        if charge_url_bytes(&mut url_bytes, url.len(), "HLS subtitle renditions").is_err() {
            return Vec::new();
        }
        subs.push((forced, (lang, name, url)));
    }
    subs.sort_by_key(|(forced, _)| *forced);
    subs.into_iter().map(|(_, s)| s).collect()
}

/// `X-TIMESTAMP-MAP=MPEGTS:<90 kHz ticks>,LOCAL:<cue time>` of a segment header: `(mpegts, local in ms)`.
fn timestamp_map(header: &[&str]) -> Option<(i64, i64)> {
    let rest = header.iter().find_map(|l| l.trim().strip_prefix("X-TIMESTAMP-MAP="))?;
    let (mut mpegts, mut local) = (None, None);
    for part in rest.split(',') {
        match part.trim().split_once(':') {
            Some(("MPEGTS", v)) => mpegts = v.trim().parse::<i64>().ok(),
            Some(("LOCAL", v)) => local = vtt_time(v),
            _ => {}
        }
    }
    Some((mpegts?, local?))
}

/// `[HH:]MM:SS.mmm` in milliseconds.
pub(crate) fn vtt_time(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let (sec, frac) = parts[parts.len() - 1].split_once('.').unwrap_or((parts[parts.len() - 1], "0"));
    let mut whole = 0i64;
    for p in &parts[..parts.len() - 1] {
        whole = whole * 60 + p.parse::<i64>().ok()?;
    }
    let frac = format!("{frac:0<3}");
    Some((whole * 60 + sec.parse::<i64>().ok()?) * 1000 + frac.get(..3)?.parse::<i64>().ok()?)
}

pub(crate) fn cue_time(ms: i64) -> String {
    let ms = ms.max(0);
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// The cue timing line `start --> end [settings]` of WebVTT, or of SubRip with its decimal commas, moved by
/// `delta` ms; times before zero become zero and ones after `max` become `max`.
pub(crate) fn move_cue(line: &str, delta: i64, max: i64) -> String {
    let Some((a, rest)) = line.split_once("-->") else { return line.to_string() };
    let rest = rest.trim_start();
    let (b, settings) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let fmt = |ms: i64| if a.contains(',') { cue_time(ms).replace('.', ",") } else { cue_time(ms) };
    match (vtt_time(&a.replace(',', ".")), vtt_time(&b.replace(',', "."))) {
        (Some(a), Some(b)) => format!("{} --> {} {}", fmt((a + delta).min(max)), fmt((b + delta).min(max)), settings.trim()).trim_end().to_string(),
        _ => line.to_string(),
    }
}

/// One WebVTT document from the bodies of a segmented playlist. Each segment is a standalone file:
/// its header lines drop out with the other non-cue blocks, and a cue repeated across a segment
/// boundary is kept once. Cues with no text (TED's placeholder segment) are dropped.
/// A segment with `X-TIMESTAMP-MAP` has cue times relative to its own mapping. As yt-dlp does, the first
/// mapped segment sets the zero point (the video starts there) and later ones move by the difference of
/// their MPEGTS (90 kHz, 33-bit, so wrap is handled) and LOCAL values. Segments without a map keep their times.
/// shortcut: the zero point is the first subtitle segment's MPEGTS, not the video's first PTS. They agree
/// when both playlists are cut alike (HLS does this); upgrade if a site offsets its subtitle playlist.
pub fn merge_webvtt<S: AsRef<str>>(bodies: &[S]) -> String {
    const WRAP: i64 = 1 << 33;
    let mut seen = std::collections::HashSet::new();
    let mut out = String::from("WEBVTT\n");
    let (mut first, mut wraps, mut last) = (None::<(i64, i64)>, 0i64, 0i64);
    for body in bodies {
        let (mut block, mut delta, mut header) = (Vec::<&str>::new(), 0i64, true);
        // A trailing "" flushes the last block; whitespace-only lines separate blocks too.
        for line in body.as_ref().lines().chain(std::iter::once("")) {
            if !line.trim().is_empty() {
                block.push(line.trim_end());
            } else if !block.is_empty() {
                let timing = block.iter().position(|l| l.contains("-->"));
                if std::mem::take(&mut header) {
                    if let Some((mpegts, local)) = timestamp_map(&block[..timing.unwrap_or(block.len())]) {
                        // A raw value far below the last one is the counter wrapping, not a step back.
                        let mut abs = mpegts + wraps * WRAP;
                        if last - abs > WRAP / 2 {
                            wraps += 1;
                            abs += WRAP;
                        }
                        last = abs;
                        let (m0, l0) = *first.get_or_insert((abs, local));
                        delta = (abs - m0) / 90 - (local - l0);
                    }
                }
                if let Some(t) = timing.filter(|&t| block[t + 1..].iter().any(|l| !l.trim().is_empty())) {
                    let mut lines: Vec<String> = block.iter().map(|l| l.to_string()).collect();
                    if delta != 0 {
                        lines[t] = move_cue(block[t], delta, i64::MAX);
                    }
                    let text = lines.join("\n");
                    if seen.insert(text.clone()) {
                        out.push_str(&format!("\n{text}\n"));
                    }
                }
                block.clear();
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_the_segments_that_hold_it() {
        let text = "#EXTM3U\n#EXT-X-TARGETDURATION:6\n#EXTINF:6.0,\n0.ts\n#EXTINF:6,\n1.ts\n#EXTINF:5.5,title\n2.ts\n#EXTINF:6.0,\n3.ts\n#EXTINF:2.5,\n4.ts\n#EXT-X-ENDLIST";
        let keep = |start, end| {
            let mut p = parse_media(text, "https://c/x.m3u8");
            assert_eq!(p.length(), 26.0);
            p.keep(start, end).map(|t| (t, p.segments.iter().map(|s| s.seq).collect::<Vec<_>>()))
        };
        assert_eq!(keep(13.0, Some(17.0)), Ok((6.0, vec![1, 2])), "the one that holds it and the one before");
        assert_eq!(keep(12.0, Some(17.5)), Ok((6.0, vec![1, 2])), "the end is not part of it");
        assert_eq!(keep(11.0, Some(18.0)), Ok((0.0, vec![0, 1, 2, 3])));
        assert_eq!((keep(0.0, Some(3.0)), keep(25.0, None)), (Ok((0.0, vec![0])), Ok((17.5, vec![3, 4]))));
        assert_eq!(keep(20.0, Some(99.0)), Ok((12.0, vec![2, 3, 4])));
        assert!(keep(26.0, None).unwrap_err().contains("only 0:26 long"));
        let mut live = parse_media(&text.replace("#EXT-X-ENDLIST", ""), "https://c/x.m3u8");
        assert_eq!(live.keep(1.0, None), Err(crate::part::OF_LIVE.into()));
        let mut untimed = parse_media("#EXTM3U\na.ts\n#EXT-X-ENDLIST", "https://c/x.m3u8");
        assert!(untimed.keep(1.0, None).unwrap_err().contains("does not say"));
    }

    #[test]
    fn refuses_oversized_hls_text_and_entry_counts() {
        let base = "https://h.example/v/m.m3u8";
        let oversized = " ".repeat(TEXT_LIMIT as usize + 1);
        assert!(try_parse_media(&oversized, base).unwrap_err().contains("byte manifest limit"));
        assert!(try_parse_master(&oversized, base).unwrap_err().contains("byte manifest limit"));

        let media = "segment.ts\n".repeat(MAX_SEGMENTS);
        check_limits(&media).unwrap();
        let media = media + "segment.ts\n";
        assert!(try_parse_media(&media, base).unwrap_err().contains("200000-segment limit"));
        assert!(parse_media(&media, base).segments.is_empty());

        let master = "child.m3u8\n".repeat(MAX_MASTER_ENTRIES + 1);
        assert!(try_parse_master(&master, base).unwrap_err().contains("variant limit"));
        let renditions = "#EXT-X-MEDIA:TYPE=AUDIO\n".repeat(MAX_MASTER_ENTRIES + 1);
        assert!(try_parse_master(&renditions, base).unwrap_err().contains("rendition limit"));
    }

    #[test]
    fn refuses_hls_key_url_amplification() {
        let key = "k".repeat(64 * 1024);
        let segments = "segment.ts\n".repeat(512);
        let playlist = format!("#EXT-X-KEY:METHOD=AES-128,URI=\"{key}\"\n{segments}");
        let err = try_parse_media(&playlist, "https://h.example/m.m3u8").unwrap_err();
        assert!(err.contains("expanded URL limit"), "{err}");
    }

    #[test]
    fn refuses_hls_ranges_and_sequences_that_cannot_be_incremented() {
        let base = "https://h.example/m.m3u8";
        for tag in [
            "#EXT-X-MAP:URI=\"init\",BYTERANGE=\"2@18446744073709551615\"",
            "#EXT-X-BYTERANGE:0",
            "#EXT-X-MEDIA-SEQUENCE:18446744073709551615",
        ] {
            let err = try_parse_media(&format!("{tag}\nsegment.ts\n"), base).unwrap_err();
            assert!(err.contains("exceeds supported"), "{err}");
        }
    }

    #[test]
    fn forced_subtitles_come_after_full_ones() {
        let m = "#EXTM3U\n#EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"s\",LANGUAGE=\"fr\",NAME=\"forced\",FORCED=YES,URI=\"f.m3u8\"\n#EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"s\",LANGUAGE=\"fr\",NAME=\"full\",FORCED=NO,URI=\"a.m3u8\"\n";
        let names: Vec<String> = subtitle_renditions(m, "https://x/m.m3u8").into_iter().map(|s| s.1).collect();
        assert_eq!(names, ["full", "forced"]);
    }

    #[test]
    fn subtitle_renditions_are_absolute() {
        let m = "#EXTM3U\n#EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"subs\",LANGUAGE=\"en\",NAME=\"English\",AUTOSELECT=YES,URI=\"/project_masters/7506/subtitles/en.m3u8?intro_master_id=9294\"\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",URI=\"audio.m3u8\"\n#EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"subs\",LANGUAGE=\"es\",URI=\"subtitles/es.m3u8\"\n#EXT-X-STREAM-INF:BANDWIDTH=1\nv.m3u8\n";
        assert_eq!(
            subtitle_renditions(m, "https://hls.example/project_masters/7506/manifest.m3u8?intro_master_id=9294"),
            vec![
                ("en".to_string(), "English".to_string(), "https://hls.example/project_masters/7506/subtitles/en.m3u8?intro_master_id=9294".to_string()),
                ("es".to_string(), "es".to_string(), "https://hls.example/project_masters/7506/subtitles/es.m3u8".to_string()),
            ]
        );
    }

    fn seg(map: &str, cues: &[(&str, &str)]) -> String {
        let mut s = format!("WEBVTT\n{map}\n");
        for (t, text) in cues {
            s.push_str(&format!("\n{t}\n{text}\n"));
        }
        s
    }

    #[test]
    fn mapped_segments_are_placed_against_the_first() {
        // Each segment's cues are relative to its own mapping; segment two starts 10 s (900000 ticks) later.
        let a = seg("X-TIMESTAMP-MAP=MPEGTS:900000,LOCAL:00:00:00.000", &[("00:00:01.000 --> 00:00:02.000", "A")]);
        let b = seg("X-TIMESTAMP-MAP=MPEGTS:1800000,LOCAL:00:00:00.000", &[("00:00:01.000 --> 00:00:02.500 align:start", "B")]);
        assert_eq!(
            merge_webvtt(&[a, b]),
            "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nA\n\n00:00:11.000 --> 00:00:12.500 align:start\nB\n"
        );
    }

    #[test]
    fn mapped_segment_with_absolute_local_keeps_its_times() {
        // LOCAL already carries the offset (cue times are absolute): nothing to move.
        let a = seg("X-TIMESTAMP-MAP=MPEGTS:900000,LOCAL:00:00:00.000", &[("00:00:01.000 --> 00:00:02.000", "A")]);
        let b = seg("X-TIMESTAMP-MAP=MPEGTS:1800000,LOCAL:00:00:10.000", &[("00:00:11.000 --> 00:00:12.000", "B")]);
        assert_eq!(merge_webvtt(&[a, b]), "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nA\n\n00:00:11.000 --> 00:00:12.000\nB\n");
    }

    #[test]
    fn mpegts_wrap_still_moves_forward() {
        // 2^33 - 90000 ticks, then the counter wraps to 810000: still 10 s later.
        let a = seg("X-TIMESTAMP-MAP=MPEGTS:8589844592,LOCAL:00:00:00.000", &[("00:00:08.000 --> 00:00:09.000", "Before")]);
        let b = seg("X-TIMESTAMP-MAP=MPEGTS:810000,LOCAL:00:00:00.000", &[("00:00:03.000 --> 00:00:04.000", "After")]);
        let c = seg("X-TIMESTAMP-MAP=MPEGTS:1710000,LOCAL:00:00:00.000", &[("00:00:03.000 --> 00:00:04.000", "Later")]);
        let m = merge_webvtt(&[a, b, c]);
        assert!(m.contains("00:00:13.000 --> 00:00:14.000\nAfter") && m.contains("00:00:23.000 --> 00:00:24.000\nLater"), "{m}");
    }

    #[test]
    fn short_timestamps_and_ms_precision() {
        assert_eq!(vtt_time("01:02.5"), Some(62_500));
        assert_eq!(vtt_time("1:02:03.004"), Some(3_723_004));
        assert_eq!(move_cue("00:01.000 --> 00:02.000", 1500, i64::MAX), "00:00:02.500 --> 00:00:03.500");
        assert_eq!(move_cue("00:00:01.000 --> 00:00:02.000", -5000, i64::MAX), "00:00:00.000 --> 00:00:00.000");
    }

    #[test]
    fn webvtt_segments_merge() {
        // Segment 0: CRLF, a per-segment header with X-TIMESTAMP-MAP, a placeholder cue, and a cue that segment 1 repeats.
        let a = "WEBVTT\r\nX-TIMESTAMP-MAP=MPEGTS:900000,LOCAL:00:00:00.000\r\n\r\n00:00:00.001 --> 00:00:00.002\r\n \r\n\r\n00:00:01.000 --> 00:00:02.000\r\nHello\r\n\r\n00:00:28.066 --> 00:00:31.611\r\nI despise\r\n";
        let b = "WEBVTT\n\n00:00:28.066 --> 00:00:31.611\nI despise\n\n00:00:31.611 --> 00:00:34.280\nNext\n";
        assert_eq!(
            merge_webvtt(&[a, b]),
            "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHello\n\n00:00:28.066 --> 00:00:31.611\nI despise\n\n00:00:31.611 --> 00:00:34.280\nNext\n"
        );
    }

    #[test]
    fn bare_pointer_master() {
        let m = "#EXTM3U\n#EXT-X-VERSION:4\n#EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"s\",URI=\"subtitles_en.m3u8\"\nplaylist.m3u8\n";
        assert!(is_master(m));
        assert_eq!(parse_master(m, "https://c.example/x/master.m3u8")[0].url, "https://c.example/x/playlist.m3u8");
        assert!(!is_master("#EXTM3U\n#EXTINF:2,\na.ts\n"));
    }

    #[test]
    fn fragments_dropped() {
        assert_eq!(resolve("https://h.example/m.m3u8", "https://cdn.example/v.m3u8#cell=cf3"), "https://cdn.example/v.m3u8");
    }

    #[test]
    fn aes_keys() {
        let m = "#EXTM3U\n#EXT-X-MEDIA-SEQUENCE:7\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXT-X-KEY:METHOD=AES-128,URI=\"k.key\"\n#EXTINF:6,\na.ts\n#EXT-X-KEY:METHOD=AES-128,URI=\"https://k.example/2\",IV=0x000102030405060708090a0b0c0d0e0f\n#EXTINF:6,\nb.ts\n#EXT-X-KEY:METHOD=NONE\n#EXTINF:6,\nc.ts\n";
        let p = parse_media(m, "https://h.example/v/m.m3u8");
        assert!(!p.encrypted);
        assert_eq!(p.init.unwrap().key, None);
        let mut seven = [0u8; 16];
        seven[15] = 7;
        assert_eq!(p.segments[0].key, Some(("https://h.example/v/k.key".into(), seven)));
        assert_eq!(p.segments[1].key, Some(("https://k.example/2".into(), core::array::from_fn(|i| i as u8))));
        assert_eq!(p.segments[2].key, None);
        assert!(parse_media("#EXT-X-KEY:METHOD=SAMPLE-AES,URI=\"k\"\na.ts\n", "https://h.example/").encrypted);
    }

    #[test]
    fn master_with_audio_group() {
        let m = "#EXTM3U\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",NAME=\"en\",DEFAULT=YES,URI=\"audio/a.m3u8\"\n#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360,CODECS=\"avc1.4d401e,mp4a.40.2\",AUDIO=\"a\"\nv/360.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2000000,RESOLUTION=1280x720\nhttps://cdn.example/720.m3u8\n";
        let v = parse_master(m, "https://h.example/pl/master.m3u8");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].url, "https://h.example/pl/v/360.m3u8");
        assert_eq!(v[0].height, Some(360));
        assert_eq!(v[0].audio_url.as_deref(), Some("https://h.example/pl/audio/a.m3u8"));
        assert_eq!(v[1].bandwidth, 2_000_000);
        assert_eq!(v[1].audio_url, None);
    }

    #[test]
    fn media_segments() {
        let m = "#EXTM3U\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXTINF:4,\nseg1.m4s\n#EXTINF:4,\nseg2.m4s\n#EXT-X-ENDLIST\n";
        let p = parse_media(m, "https://h.example/a/b.m3u8");
        assert_eq!(p.init.map(|s| s.url).as_deref(), Some("https://h.example/a/init.mp4"));
        assert_eq!(p.segments.iter().map(|s| s.url.as_str()).collect::<Vec<_>>(), vec!["https://h.example/a/seg1.m4s", "https://h.example/a/seg2.m4s"]);
        assert!(p.segments.iter().all(|s| s.range.is_none()));
        assert!(!p.encrypted);
    }

    #[test]
    fn live_playlists() {
        let m = "#EXTM3U\n#EXT-X-TARGETDURATION:6\n#EXT-X-MEDIA-SEQUENCE:3545\n#EXT-X-TWITCH-LIVE-SEQUENCE:3545\n#EXTINF:2.000,live\na.ts\n#EXTINF:2.000,Amazon|123\nad.ts\n#EXTINF:2.000,live\nb.ts\n";
        let p = parse_media(m, "https://h/x/p.m3u8");
        assert!(p.live);
        assert_eq!(p.target, 6);
        assert_eq!(p.segments.iter().map(|s| (s.url.as_str(), s.seq)).collect::<Vec<_>>(), vec![("https://h/x/a.ts", 3545), ("https://h/x/b.ts", 3547)]);
        assert!(!parse_media("#EXTM3U\n#EXTINF:4,\na.ts\n#EXT-X-ENDLIST\n", "https://h/").live);
        assert!(!parse_media("#EXTM3U\n#EXT-X-PLAYLIST-TYPE:VOD\n#EXTINF:4,\na.ts\n", "https://h/").live);
        // Titles are kept outside Twitch.
        assert_eq!(parse_media("#EXTM3U\n#EXTINF:4,Intro\na.ts\n", "https://h/").segments.len(), 1);
    }

    #[test]
    fn byte_ranges() {
        // Reddit's audio renditions: one file, consecutive ranges (with and without explicit offsets).
        let m = "#EXTM3U\n#EXTINF:4,\n#EXT-X-BYTERANGE:100@0\na.aac\n#EXTINF:4,\n#EXT-X-BYTERANGE:50\na.aac\n#EXTINF:4,\n#EXT-X-BYTERANGE:7@200\na.aac\n";
        let p = parse_media(m, "https://h/x/p.m3u8");
        assert_eq!(p.segments.iter().map(|s| s.range).collect::<Vec<_>>(), vec![Some((0, 100)), Some((100, 50)), Some((200, 7))]);
        let m = "#EXTM3U\n#EXT-X-MAP:URI=\"v.mp4\",BYTERANGE=\"720@0\"\n#EXTINF:4,\nv.mp4\n";
        assert_eq!(parse_media(m, "https://h/p.m3u8").init.unwrap().range, Some((0, 720)));
    }

    #[test]
    fn signed_query_is_inherited() {
        let base = "https://cdn.example/v/master.m3u8?Policy=p&Signature=s&Key-Pair-Id=k";
        assert_eq!(super::resolve(base, "720/index.m3u8"), "https://cdn.example/v/720/index.m3u8?Policy=p&Signature=s&Key-Pair-Id=k");
        assert_eq!(super::resolve(base, "seg1.ts?x=1"), "https://cdn.example/v/seg1.ts?x=1");
        assert_eq!(super::resolve("https://cdn.example/v/m.m3u8?token=t", "seg1.ts"), "https://cdn.example/v/seg1.ts");
        assert_eq!(super::resolve("https://a.akamaized.net/hls/m.m3u8?__gda__=1_ab", "v.m3u8"), "https://a.akamaized.net/hls/v.m3u8?__gda__=1_ab");
    }

    #[test]
    fn variant_pick_prefers_h264_at_equal_height() {
        let m = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=4286816,CODECS=\"avc1.640028,mp4a.40.2\",RESOLUTION=1920x1080\navc1080.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=4488776,CODECS=\"hev1.1.6.L120.B0,mp4a.40.2\",RESOLUTION=1920x1080\nhevc1080.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2758336,CODECS=\"hev1.1.6.L93.B0,mp4a.40.2\",RESOLUTION=1280x720\nhevc720.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=900000,RESOLUTION=640x360\n360.m3u8\n";
        let vs = super::parse_master(m, "https://x.example/master.m3u8");
        let pick = |h| super::pick_variant(&vs, h).map(|v| v.url.rsplit('/').next().unwrap().to_string());
        assert_eq!(pick(None).as_deref(), Some("avc1080.m3u8"));
        assert_eq!(pick(Some(720)).as_deref(), Some("hevc720.m3u8")); // the only 720p variant
        assert_eq!(pick(Some(100)).as_deref(), Some("360.m3u8")); // none fits: the smallest
    }
}
