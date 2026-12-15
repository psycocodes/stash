//! Minimal HLS (m3u8) parsing: master variants and media segment lists.

#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub url: String,
    pub bandwidth: u64,
    pub height: Option<u32>,
    pub codecs: Option<String>,
    /// Separate audio rendition playlist, when the variant references one with a URI.
    pub audio_url: Option<String>,
}

/// One media segment: a URL, or a byte range `(offset, length)` of it (`#EXT-X-BYTERANGE`).
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub url: String,
    pub range: Option<(u64, u64)>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct MediaPlaylist {
    /// fMP4 initialisation segment (`#EXT-X-MAP`).
    pub init: Option<Segment>,
    pub segments: Vec<Segment>,
    pub encrypted: bool,
}

/// `"length[@offset]"`; without an offset the range continues where the previous one of the same URL ended.
fn byterange(v: &str, prev_end: u64) -> Option<(u64, u64)> {
    let (len, off) = match v.trim().split_once('@') {
        Some((l, o)) => (l.parse().ok()?, o.parse().ok()?),
        None => (v.trim().parse().ok()?, prev_end),
    };
    Some((off, len))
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

pub fn resolve(base: &str, rel: &str) -> String {
    url::Url::parse(base).and_then(|b| b.join(rel)).map(|u| u.to_string()).unwrap_or_else(|_| rel.to_string())
}

pub fn is_master(text: &str) -> bool {
    text.contains("#EXT-X-STREAM-INF")
}

pub fn parse_master(text: &str, base: &str) -> Vec<Variant> {
    let mut audio: Vec<(String, String)> = Vec::new(); // (group, uri)
    for l in text.lines() {
        if l.starts_with("#EXT-X-MEDIA:") && attr(l, "TYPE").as_deref() == Some("AUDIO") {
            if let (Some(g), Some(u)) = (attr(l, "GROUP-ID"), attr(l, "URI")) {
                let default = attr(l, "DEFAULT").as_deref() == Some("YES");
                if default || !audio.iter().any(|(x, _)| *x == g) {
                    audio.retain(|(x, _)| *x != g);
                    audio.push((g, resolve(base, &u)));
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for l in text.lines().map(str::trim) {
        if l.starts_with("#EXT-X-STREAM-INF:") {
            pending = Some(l.to_string());
        } else if !l.is_empty() && !l.starts_with('#') {
            if let Some(inf) = pending.take() {
                let height = attr(&inf, "RESOLUTION").and_then(|r| r.split_once('x').and_then(|(_, h)| h.parse().ok()));
                let audio_url = attr(&inf, "AUDIO").and_then(|g| audio.iter().find(|(x, _)| *x == g).map(|(_, u)| u.clone()));
                out.push(Variant {
                    url: resolve(base, l),
                    bandwidth: attr(&inf, "BANDWIDTH").and_then(|b| b.parse().ok()).unwrap_or(0),
                    height,
                    codecs: attr(&inf, "CODECS"),
                    audio_url,
                });
            }
        }
    }
    out
}

pub fn parse_media(text: &str, base: &str) -> MediaPlaylist {
    let mut p = MediaPlaylist::default();
    let (mut pending, mut prev_end): (Option<String>, u64) = (None, 0);
    for l in text.lines().map(str::trim) {
        if l.starts_with("#EXT-X-MAP:") {
            p.init = attr(l, "URI").map(|u| Segment { url: resolve(base, &u), range: attr(l, "BYTERANGE").and_then(|r| byterange(&r, 0)) });
        } else if l.starts_with("#EXT-X-KEY:") && attr(l, "METHOD").is_some_and(|m| m != "NONE") {
            p.encrypted = true;
        } else if let Some(r) = l.strip_prefix("#EXT-X-BYTERANGE:") {
            pending = Some(r.to_string());
        } else if !l.is_empty() && !l.starts_with('#') {
            let url = resolve(base, l);
            let same = p.segments.last().is_some_and(|s| s.url == url);
            let range = pending.take().and_then(|r| byterange(&r, if same { prev_end } else { 0 }));
            prev_end = range.map_or(0, |(o, n)| o + n);
            p.segments.push(Segment { url, range });
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn byte_ranges() {
        // Reddit's audio renditions: one file, consecutive ranges (with and without explicit offsets).
        let m = "#EXTM3U\n#EXTINF:4,\n#EXT-X-BYTERANGE:100@0\na.aac\n#EXTINF:4,\n#EXT-X-BYTERANGE:50\na.aac\n#EXTINF:4,\n#EXT-X-BYTERANGE:7@200\na.aac\n";
        let p = parse_media(m, "https://h/x/p.m3u8");
        assert_eq!(p.segments.iter().map(|s| s.range).collect::<Vec<_>>(), vec![Some((0, 100)), Some((100, 50)), Some((200, 7))]);
        let m = "#EXTM3U\n#EXT-X-MAP:URI=\"v.mp4\",BYTERANGE=\"720@0\"\n#EXTINF:4,\nv.mp4\n";
        assert_eq!(parse_media(m, "https://h/p.m3u8").init.unwrap().range, Some((0, 720)));
    }
}
