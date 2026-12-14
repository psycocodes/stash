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

#[derive(Clone, Debug, PartialEq, Default)]
pub struct MediaPlaylist {
    /// fMP4 initialisation segment (`#EXT-X-MAP`).
    pub init: Option<String>,
    pub segments: Vec<String>,
    pub encrypted: bool,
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
    for l in text.lines().map(str::trim) {
        if l.starts_with("#EXT-X-MAP:") {
            p.init = attr(l, "URI").map(|u| resolve(base, &u));
        } else if l.starts_with("#EXT-X-KEY:") && attr(l, "METHOD").is_some_and(|m| m != "NONE") {
            p.encrypted = true;
        } else if !l.is_empty() && !l.starts_with('#') {
            p.segments.push(resolve(base, l));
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
        assert_eq!(p.init.as_deref(), Some("https://h.example/a/init.mp4"));
        assert_eq!(p.segments, vec!["https://h.example/a/seg1.m4s", "https://h.example/a/seg2.m4s"]);
        assert!(!p.encrypted);
    }
}
