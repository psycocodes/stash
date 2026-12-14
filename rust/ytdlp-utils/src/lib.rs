//! Ports of yt-dlp helper functions (`yt_dlp/utils/_utils.py`, Unlicense) that extractors share.
//!
//! Each function keeps yt-dlp's behavior, checked against the Python original with
//! rust-anything (record → port → diff) outside this repository. Python-only details that do
//! not exist in Rust (an `int` versus a `float` result) are noted where they matter.

mod entities;
pub mod py;
pub mod pyjson;
mod text;

pub use text::{clean_html, js_to_json, unescape_html, url_or_none};

use regex::Regex;
use std::sync::LazyLock;

pub(crate) fn re(p: &str) -> Regex {
    Regex::new(p).expect("valid regex")
}

pub(crate) fn fre(p: &str) -> fancy_regex::Regex {
    fancy_regex::Regex::new(p).expect("valid regex")
}

/// yt-dlp's `KNOWN_EXTENSIONS`: media and manifest extensions.
pub const KNOWN_EXTENSIONS: &[&str] = &[
    "3g2", "3gp", "f4v", "mk3d", "divx", "mpg", "ogv", "m4v", "wmv", "avi", "flv", "mkv", "mov",
    "mp4", "webm", "aac", "ape", "asf", "f4a", "f4b", "m4b", "m4r", "oga", "ogx", "spx", "vorbis",
    "wma", "weba", "aiff", "alac", "flac", "m4a", "mka", "mp3", "ogg", "opus", "wav", "f4f", "f4m",
    "m3u8", "smil", "mpd",
];

/// File extension guessed from a URL path, else `default`. Port of `determine_ext`.
pub fn determine_ext(url: &str, default: &str) -> String {
    if !url.contains('.') {
        return default.to_string();
    }
    let before_query = url.split_once('?').map_or(url, |(a, _)| a);
    let guess = before_query
        .rsplit_once('.')
        .map_or(before_query, |(_, b)| b);
    // Python's `$` also matches before one trailing newline.
    static ALNUM: LazyLock<Regex> = LazyLock::new(|| re(r"\A[A-Za-z0-9]+\n?\z"));
    if ALNUM.is_match(guess) {
        return guess.to_string();
    }
    let trimmed = guess.trim_end_matches('/');
    if KNOWN_EXTENSIONS.contains(&trimmed) {
        trimmed.to_string()
    } else {
        default.to_string()
    }
}

/// File extension for a MIME type (`video/mp4; codecs=…` → `mp4`). Port of `mimetype2ext`
/// without a default: unknown types give their subtype with `+` turned into `.`.
pub fn mimetype2ext(mt: &str) -> String {
    const MAP: &[(&str, &str)] = &[
        ("3gpp", "3gp"),
        ("mp2t", "ts"),
        ("mp4", "mp4"),
        ("mpeg", "mpeg"),
        ("mpegurl", "m3u8"),
        ("quicktime", "mov"),
        ("webm", "webm"),
        ("vp9", "vp9"),
        ("video/ogg", "ogv"),
        ("x-flv", "flv"),
        ("x-m4v", "m4v"),
        ("x-matroska", "mkv"),
        ("x-mng", "mng"),
        ("x-mp4-fragmented", "mp4"),
        ("x-ms-asf", "asf"),
        ("x-ms-wmv", "wmv"),
        ("x-msvideo", "avi"),
        ("vnd.dlna.mpeg-tts", "mpeg"),
        ("dash+xml", "mpd"),
        ("f4m+xml", "f4m"),
        ("hds+xml", "f4m"),
        ("vnd.apple.mpegurl", "m3u8"),
        ("vnd.ms-sstr+xml", "ism"),
        ("x-mpegurl", "m3u8"),
        ("audio/mp4", "m4a"),
        ("audio/mpeg", "mp3"),
        ("audio/webm", "webm"),
        ("audio/x-matroska", "mka"),
        ("audio/x-mpegurl", "m3u"),
        ("aacp", "aac"),
        ("flac", "flac"),
        ("midi", "mid"),
        ("ogg", "ogg"),
        ("wav", "wav"),
        ("wave", "wav"),
        ("x-aac", "aac"),
        ("x-flac", "flac"),
        ("x-m4a", "m4a"),
        ("x-realaudio", "ra"),
        ("x-wav", "wav"),
        ("avif", "avif"),
        ("bmp", "bmp"),
        ("gif", "gif"),
        ("jpeg", "jpg"),
        ("png", "png"),
        ("svg+xml", "svg"),
        ("tiff", "tif"),
        ("vnd.wap.wbmp", "wbmp"),
        ("webp", "webp"),
        ("x-icon", "ico"),
        ("x-jng", "jng"),
        ("x-ms-bmp", "bmp"),
        ("filmstrip+json", "fs"),
        ("smptett+xml", "tt"),
        ("ttaf+xml", "dfxp"),
        ("ttml+xml", "ttml"),
        ("x-ms-sami", "sami"),
        ("x-subrip", "srt"),
        ("x-srt", "srt"),
        ("gzip", "gz"),
        ("json", "json"),
        ("xml", "xml"),
        ("zip", "zip"),
    ];
    let get = |k: &str| {
        MAP.iter()
            .find(|(m, _)| *m == k)
            .map(|(_, e)| e.to_string())
    };
    let mimetype = py::strip(mt.split_once(';').map_or(mt, |(a, _)| a)).to_lowercase();
    let subtype = mimetype
        .rsplit_once('/')
        .map_or(mimetype.as_str(), |(_, b)| b);
    let last = subtype.rsplit('+').next().unwrap_or(subtype);
    get(&mimetype)
        .or_else(|| get(subtype))
        .or_else(|| get(last))
        .unwrap_or_else(|| subtype.replace('+', "."))
}

/// Codecs from an RFC 6381 `codecs` string. Port of `parse_codecs`: keys `vcodec`, `acodec`,
/// `dynamic_range` (`None` when not HDR) and `scodec` when present; empty when nothing is known.
pub fn parse_codecs(codecs: &str) -> Vec<(&'static str, Option<String>)> {
    let mut out = Vec::new();
    let split: Vec<&str> = py::strip(codecs)
        .trim_matches(',')
        .split(',')
        .map(py::strip)
        .filter(|c| !c.is_empty())
        .collect();
    let (mut v, mut a, mut sub, mut hdr): (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<&str>,
    ) = (None, None, None, None);
    for raw in &split {
        // Lower-case the part before the first dot.
        let full = match raw.find('.') {
            Some(i) => format!("{}{}", raw[..i].to_lowercase(), &raw[i..]),
            None => raw.to_lowercase(),
        };
        let stripped = strip_zero_padding(&full);
        let parts: Vec<&str> = stripped.split('.').collect();
        let p0 = parts[0];
        if [
            "avc1", "avc2", "avc3", "avc4", "vp9", "vp8", "hev1", "hev2", "h263", "h264", "mp4v",
            "hvc1", "av1", "theora", "dvh1", "dvhe",
        ]
        .contains(&p0)
        {
            if v.is_some() {
                continue;
            }
            v = Some(full.clone());
            if p0 == "dvh1" || p0 == "dvhe" {
                hdr = Some("DV");
            } else if (p0 == "av1" && parts.get(3) == Some(&"10"))
                || (p0 == "vp9" && parts.get(1) == Some(&"2"))
            {
                hdr = Some("HDR10");
            }
        } else if [
            "flac", "mp4a", "opus", "vorbis", "mp3", "aac", "ac-4", "ac-3", "ec-3", "eac3", "dtsc",
            "dtse", "dtsh", "dtsl",
        ]
        .contains(&p0)
        {
            a = a.or(Some(full.clone()));
        } else if p0 == "stpp" || p0 == "wvtt" {
            sub = sub.or(Some(full.clone()));
        }
    }
    if v.is_some() || a.is_some() || sub.is_some() {
        out.push(("vcodec", Some(v.unwrap_or_else(|| "none".into()))));
        out.push(("acodec", Some(a.unwrap_or_else(|| "none".into()))));
        out.push(("dynamic_range", hdr.map(str::to_string)));
        if sub.is_some() {
            out.push(("scodec", sub));
        }
    } else if split.len() == 2 {
        out.push(("vcodec", Some(split[0].to_string())));
        out.push(("acodec", Some(split[1].to_string())));
    }
    out
}

/// `re.sub(r'0+(?=\d)', '', s)`: drop zero padding before a digit, keeping a lone trailing zero.
fn strip_zero_padding(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '0' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i] == '0' {
            i += 1;
        }
        let run = i - start;
        let digit_follows = i < chars.len() && py::decimal(chars[i]).is_some();
        // Greedy `0+` backs off one zero when the run is not followed by a digit.
        let keep = if digit_follows { 0 } else { 1 };
        for _ in 0..keep.min(run) {
            out.push('0');
        }
    }
    out
}

/// An integer from text with `,`, `.` and `+` removed (`1,234` → 1234). Port of `str_to_int`.
pub fn str_to_int(s: &str) -> Option<i64> {
    py::int(&s.replace([',', '.', '+'], ""))
}

/// Width, height and frame rate from text like `1920x1080`, `720p60` or `4K`. Port of
/// `parse_resolution`; keys are present only when found.
pub fn parse_resolution(s: &str, lenient: bool, parse_fps: bool) -> Vec<(&'static str, i64)> {
    static WH_LENIENT: LazyLock<fancy_regex::Regex> =
        LazyLock::new(|| fre(r"(?P<w>\d+)[\s\x1c-\x1f]*[xX×,][\s\x1c-\x1f]*(?P<h>\d+)"));
    static WH: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
        fre(
            r"(?<![a-zA-Z0-9])(?P<w>\d+)[\s\x1c-\x1f]*[xX×,][\s\x1c-\x1f]*(?P<h>\d+)(?![a-zA-Z0-9])",
        )
    });
    static P: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
        fre(r"(?<![a-zA-Z0-9])(?P<height>\d+)[pPiI](?P<fps>\d{2,3})?(?![a-zA-Z0-9])")
    });
    static K: LazyLock<fancy_regex::Regex> =
        LazyLock::new(|| fre(r"\b(?P<height>[48])[kK](?P<fps>\d{2,3})?\b"));
    static W: LazyLock<fancy_regex::Regex> =
        LazyLock::new(|| fre(r"(?<!\d)(\d{2,5})w(?![a-zA-Z0-9])"));
    let mut out = Vec::new();
    let first = |r: &fancy_regex::Regex| r.captures(s).ok().flatten();
    if let Some(c) = first(if lenient { &WH_LENIENT } else { &WH }) {
        if let (Some(w), Some(h)) = (py::int(&c["w"]), py::int(&c["h"])) {
            out.push(("width", w));
            out.push(("height", h));
        }
        return out;
    }
    let (m, scale) = match first(&P) {
        Some(c) => (Some(c), 1),
        None => (first(&K), 540),
    };
    if let Some(c) = m {
        if let Some(h) = py::int(&c["height"]) {
            out.push(("height", h * scale));
        }
        if parse_fps && let Some(f) = c.name("fps").and_then(|f| py::int(f.as_str())) {
            out.push(("fps", f));
        }
        return out;
    }
    if lenient && let Some(w) = first(&W).and_then(|c| py::int(&c[1])) {
        out.push(("width", w));
    }
    out
}

/// `lookup_unit_table` (non-strict): a number with a unit from `table`, rounded half to even.
fn lookup_unit_table(table: &[(&str, f64)], s: &str) -> Option<f64> {
    let units: Vec<String> = table.iter().map(|(u, _)| regex::escape(u)).collect();
    let r = re(&format!(
        r"\A(?P<num>\d+(?:[,.]\d+)?){}*(?P<unit>{})\b",
        py::S,
        units.join("|")
    ));
    let c = r.captures(s)?;
    let num = py::float(&c["num"].replace(',', "."))?;
    let mult = table.iter().find(|(u, _)| *u == &c["unit"])?.1;
    Some((num * mult).round_ties_even())
}

/// Bytes in a size like `1.5 GiB` or `200 kB`. Port of `parse_filesize`.
/// Limitation: sizes beyond about 9.2 EB exceed `i64` and give `None`.
pub fn parse_filesize(s: &str) -> Option<i64> {
    let k = 1024f64;
    let table: Vec<(&str, f64)> = vec![
        ("B", 1.0),
        ("b", 1.0),
        ("bytes", 1.0),
        ("KiB", k),
        ("KB", 1e3),
        ("kB", k),
        ("Kb", 1e3),
        ("kb", 1e3),
        ("kilobytes", 1e3),
        ("kibibytes", k),
        ("MiB", k.powi(2)),
        ("MB", 1e6),
        ("mB", k.powi(2)),
        ("Mb", 1e6),
        ("mb", 1e6),
        ("megabytes", 1e6),
        ("mebibytes", k.powi(2)),
        ("GiB", k.powi(3)),
        ("GB", 1e9),
        ("gB", k.powi(3)),
        ("Gb", 1e9),
        ("gb", 1e9),
        ("gigabytes", 1e9),
        ("gibibytes", k.powi(3)),
        ("TiB", k.powi(4)),
        ("TB", 1e12),
        ("tB", k.powi(4)),
        ("Tb", 1e12),
        ("tb", 1e12),
        ("terabytes", 1e12),
        ("tebibytes", k.powi(4)),
        ("PiB", k.powi(5)),
        ("PB", 1e15),
        ("pB", k.powi(5)),
        ("Pb", 1e15),
        ("pb", 1e15),
        ("petabytes", 1e15),
        ("pebibytes", k.powi(5)),
        ("EiB", k.powi(6)),
        ("EB", 1e18),
        ("eB", k.powi(6)),
        ("Eb", 1e18),
        ("eb", 1e18),
        ("exabytes", 1e18),
        ("exbibytes", k.powi(6)),
        ("ZiB", k.powi(7)),
        ("ZB", 1e21),
        ("zB", k.powi(7)),
        ("Zb", 1e21),
        ("zb", 1e21),
        ("zettabytes", 1e21),
        ("zebibytes", k.powi(7)),
        ("YiB", k.powi(8)),
        ("YB", 1e24),
        ("yB", k.powi(8)),
        ("Yb", 1e24),
        ("yb", 1e24),
        ("yottabytes", 1e24),
        ("yobibytes", k.powi(8)),
    ];
    lookup_unit_table(&table, s).and_then(f64_to_i64)
}

/// A count like `1,234 views`, `1.5M` or `12K`. Port of `parse_count`.
pub fn parse_count(s: &str) -> Option<i64> {
    static PREFIX: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"\A[^\d]+{}", py::S)));
    static ALL_DIGITS: LazyLock<Regex> = LazyLock::new(|| re(r"\A[\d,.]+\n?\z"));
    static LEADING: LazyLock<Regex> =
        LazyLock::new(|| re(&format!(r"\A([\d,.]+)(?:\n?\z|{})", py::S)));
    let s = PREFIX.replace(s, "");
    let s = py::strip(&s);
    if ALL_DIGITS.is_match(s) {
        return str_to_int(s);
    }
    let table = [
        ("k", 1e3),
        ("K", 1e3),
        ("m", 1e6),
        ("M", 1e6),
        ("kk", 1e6),
        ("KK", 1e6),
        ("b", 1e9),
        ("B", 1e9),
    ];
    if let Some(v) = lookup_unit_table(&table, s) {
        return f64_to_i64(v);
    }
    LEADING.captures(s).and_then(|c| str_to_int(&c[1]))
}

/// Kilobits per second from text like `128 kbps`. Port of `parse_bitrate`.
pub fn parse_bitrate(s: &str) -> Option<i64> {
    static KBPS: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"\b(\d+){}*kbps", py::S)));
    KBPS.captures(s).and_then(|c| py::int(&c[1]))
}

fn f64_to_i64(v: f64) -> Option<i64> {
    (v.is_finite() && v.abs() < 9.2e18).then_some(v as i64)
}

static COLON_DURATION: LazyLock<Regex> = LazyLock::new(|| {
    // yt-dlp uses a conditional group: seconds are 1–2 digits only when a colon part precedes
    // them. Rust's regex has no conditionals, so the two cases are tried separately.
    Regex::new(r"^(?:(?:(?:([0-9]+):)?([0-9]+):)?([0-9]+):)([0-9]{1,2})([.:][0-9]+)?Z?$").unwrap()
});
static PLAIN_SECONDS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+)([.:][0-9]+)?Z?$").unwrap());
static UNIT_DURATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)^(?:P?
            (?:[0-9]+\s*y(?:ears?)?,?\s*)?
            (?:[0-9]+\s*m(?:onths?)?,?\s*)?
            (?:[0-9]+\s*w(?:eeks?)?,?\s*)?
            (?:(?P<days>[0-9]+)\s*d(?:ays?)?,?\s*)?
            T)?
            (?:(?P<hours>[0-9]+)\s*h(?:(?:ou)?rs?)?,?\s*)?
            (?:(?P<mins>[0-9]+)\s*m(?:in(?:ute)?s?)?,?\s*)?
            (?:(?P<secs>[0-9]+)(?P<ms>\.[0-9]+)?\s*s(?:ec(?:ond)?s?)?\s*)?Z?$",
    )
    .unwrap()
});
static FRACTION_DURATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:(?P<hours>[0-9.]+)\s*(?:hours?)|(?P<mins>[0-9.]+)\s*(?:mins?\.?|minutes?)\s*)Z?$",
    )
    .unwrap()
});

/// Seconds in a duration such as `1:02:03.5`, `3h 11m 53s`, `PT1H0.040S` or `87 Min.`;
/// `None` when the text is not a duration. Port of yt-dlp's `parse_duration`.
pub fn parse_duration(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let num = |m: Option<regex::Match>| -> Option<f64> {
        match m {
            Some(m) => m.as_str().parse::<f64>().ok(),
            None => Some(0.0),
        }
    };
    // (days, hours, mins, secs, fractional part as text)
    let (d, h, m, sec, ms) = if let Some(c) = COLON_DURATION
        .captures(s)
        .or_else(|| PLAIN_SECONDS.captures(s))
    {
        if c.len() == 6 {
            (
                num(c.get(1))?,
                num(c.get(2))?,
                num(c.get(3))?,
                num(c.get(4))?,
                c.get(5).map(|m| m.as_str()),
            )
        } else {
            (0.0, 0.0, 0.0, num(c.get(1))?, c.get(2).map(|m| m.as_str()))
        }
    } else if let Some(c) = UNIT_DURATION.captures(s) {
        (
            num(c.name("days"))?,
            num(c.name("hours"))?,
            num(c.name("mins"))?,
            num(c.name("secs"))?,
            c.name("ms").map(|m| m.as_str()),
        )
    } else {
        let c = FRACTION_DURATION.captures(s)?;
        (0.0, num(c.name("hours"))?, num(c.name("mins"))?, 0.0, None)
    };
    let ms = match ms {
        Some(f) => f.replacen(':', ".", 1).parse::<f64>().ok()?,
        None => 0.0,
    };
    Some(d * 86400.0 + h * 3600.0 + m * 60.0 + sec + ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        // A sample of yt-dlp's own test_parse_duration vectors.
        for (s, want) in [
            ("1337:12", Some(80232.0)),
            ("9:12:43", Some(33163.0)),
            ("x:y", None),
            ("3 hours, 11 mins, 53 secs", Some(11513.0)),
            ("01:02:03.05", Some(3723.05)),
            ("2.5 hours", Some(9000.0)),
            ("01:02:03:04", Some(93784.0)),
            ("87 Min.", Some(5220.0)),
            ("PT1H0.040S", Some(3600.04)),
            ("P0Y0M0DT0H4M20.880S", Some(260.88)),
            ("103:050", Some(103.05)),
            ("2hrs 3mins", Some(7380.0)),
            ("invalid", None),
        ] {
            assert_eq!(parse_duration(s), want, "{s}");
        }
    }

    // Expected values below were produced by yt-dlp 2026.12.12 (the differential oracle).
    #[test]
    fn formats() {
        assert_eq!(
            determine_ext("http://example.com/foo/bar.mp4/?download", "unknown_video"),
            "mp4"
        );
        assert_eq!(
            determine_ext("http://a/b.weird-ext", "unknown_video"),
            "unknown_video"
        );
        assert_eq!(mimetype2ext("application/x-mpegURL"), "m3u8");
        assert_eq!(mimetype2ext("video/mp4; codecs=\"avc1.64001F\""), "mp4");
        assert_eq!(mimetype2ext("application/dash+xml"), "mpd");
        let s = |v: &str| Some(v.to_string());
        assert_eq!(
            parse_codecs("dvh1.05.06, ec-3"),
            vec![
                ("vcodec", s("dvh1.05.06")),
                ("acodec", s("ec-3")),
                ("dynamic_range", s("DV"))
            ]
        );
        assert_eq!(
            parse_codecs("wvtt"),
            vec![
                ("vcodec", s("none")),
                ("acodec", s("none")),
                ("dynamic_range", None),
                ("scodec", s("wvtt"))
            ]
        );
        assert_eq!(
            parse_codecs("foo, bar"),
            vec![("vcodec", s("foo")), ("acodec", s("bar"))]
        );
        assert_eq!(parse_codecs("unknown"), vec![]);
        assert_eq!(
            parse_resolution("pre_1920x1080_post", false, false),
            vec![("width", 1920), ("height", 1080)]
        );
        assert_eq!(
            parse_resolution("8K120", false, true),
            vec![("height", 4320), ("fps", 120)]
        );
        assert_eq!(parse_resolution("ep1x2", false, false), vec![]);
        assert_eq!(parse_resolution("640w", true, false), vec![("width", 640)]);
    }

    #[test]
    fn numbers() {
        assert_eq!(str_to_int("123,456"), Some(123456));
        assert_eq!(str_to_int("noninteger"), None);
        assert_eq!(parse_count("1.5M views"), Some(1_500_000));
        assert_eq!(parse_count("1,234"), Some(1234));
        assert_eq!(parse_filesize("1.5 GiB"), Some(1_610_612_736));
        assert_eq!(parse_filesize("200 kB"), Some(204_800));
        assert_eq!(parse_bitrate("128 kbps"), Some(128));
    }
}
