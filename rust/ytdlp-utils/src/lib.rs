//! Ports of yt-dlp helper functions (`yt_dlp/utils/_utils.py`, Unlicense) that extractors share.
//!
//! Each function keeps yt-dlp's behavior, checked against the Python original with
//! rust-anything (record → port → diff) outside this repository. Python-only details that do
//! not exist in Rust (an `int` versus a `float` result) are noted where they matter.

use regex::Regex;
use std::sync::LazyLock;

static COLON_DURATION: LazyLock<Regex> = LazyLock::new(|| {
    // yt-dlp uses a conditional group: seconds are 1–2 digits only when a colon part precedes
    // them. Rust's regex has no conditionals, so the two cases are tried separately.
    Regex::new(r"^(?:(?:(?:([0-9]+):)?([0-9]+):)?([0-9]+):)([0-9]{1,2})([.:][0-9]+)?Z?$").unwrap()
});
static PLAIN_SECONDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([0-9]+)([.:][0-9]+)?Z?$").unwrap());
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
    Regex::new(r"(?i)^(?:(?P<hours>[0-9.]+)\s*(?:hours?)|(?P<mins>[0-9.]+)\s*(?:mins?\.?|minutes?)\s*)Z?$").unwrap()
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
    let (d, h, m, sec, ms) = if let Some(c) = COLON_DURATION.captures(s).or_else(|| PLAIN_SECONDS.captures(s)) {
        if c.len() == 6 {
            (num(c.get(1))?, num(c.get(2))?, num(c.get(3))?, num(c.get(4))?, c.get(5).map(|m| m.as_str()))
        } else {
            (0.0, 0.0, 0.0, num(c.get(1))?, c.get(2).map(|m| m.as_str()))
        }
    } else if let Some(c) = UNIT_DURATION.captures(s) {
        (num(c.name("days"))?, num(c.name("hours"))?, num(c.name("mins"))?, num(c.name("secs"))?, c.name("ms").map(|m| m.as_str()))
    } else if let Some(c) = FRACTION_DURATION.captures(s) {
        (0.0, num(c.name("hours"))?, num(c.name("mins"))?, 0.0, None)
    } else {
        return None;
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
}
