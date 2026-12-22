//! Pure timing helpers for saving a part of a video/audio or stopping a live recording.
//! No GPUI dependency here, so everything is unit-testable without a display.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use stash_engine::Options;

/// Longest allowed part or live recording stop offset (7 days, matching the engine).
pub const MAX_TIMING_SECONDS: u64 = 7 * 24 * 3600;

/// Choices for ending a live recording.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StopPreset {
    #[default]
    None,
    Min30,
    Hour1,
    Hour2,
    At23,
}

impl StopPreset {
    pub const ALL: [StopPreset; 5] = [
        StopPreset::None,
        StopPreset::Min30,
        StopPreset::Hour1,
        StopPreset::Hour2,
        StopPreset::At23,
    ];

    pub fn row_label(self) -> &'static str {
        match self {
            StopPreset::None => "When I stop it",
            StopPreset::Min30 => "After 30 minutes",
            StopPreset::Hour1 => "After 1 hour",
            StopPreset::Hour2 => "After 2 hours",
            StopPreset::At23 => "At 23:00",
        }
    }

    pub fn strip_value(self) -> &'static str {
        self.row_label()
    }

    pub fn button_detail(self) -> Option<&'static str> {
        match self {
            StopPreset::None => None,
            StopPreset::Min30 => Some("30 min"),
            StopPreset::Hour1 => Some("1 hour"),
            StopPreset::Hour2 => Some("2 hours"),
            StopPreset::At23 => Some("23:00"),
        }
    }

    pub fn to_engine_timing(self, now_epoch_sec: i64, tz: &TimeZone) -> (Option<u64>, Option<u64>) {
        match self {
            StopPreset::None => (None, None),
            StopPreset::Min30 => (Some(1800), None),
            StopPreset::Hour1 => (Some(3600), None),
            StopPreset::Hour2 => (Some(7200), None),
            StopPreset::At23 => (None, Some(next_twenty_three_epoch_seconds(now_epoch_sec, tz))),
        }
    }

    pub fn from_options(o: &Options) -> StopPreset {
        match (o.stop_after, o.stop_at) {
            (Some(1800), _) => StopPreset::Min30,
            (Some(3600), _) => StopPreset::Hour1,
            (Some(7200), _) => StopPreset::Hour2,
            (_, Some(_)) => StopPreset::At23,
            _ => StopPreset::None,
        }
    }
}

/// The next local 23:00 strictly after `now_epoch_sec`.
pub fn next_twenty_three_epoch_seconds(now_epoch_sec: i64, tz: &TimeZone) -> u64 {
    let ts = Timestamp::from_second(now_epoch_sec).unwrap_or(Timestamp::UNIX_EPOCH);
    let now = ts.to_zoned(tz.clone());
    let today = now.date().at(23, 0, 0, 0).to_zoned(tz.clone());
    let target = match today {
        Ok(t) if t.timestamp() > now.timestamp() => t,
        _ => now
            .date()
            .tomorrow()
            .ok()
            .and_then(|d| d.at(23, 0, 0, 0).to_zoned(tz.clone()).ok())
            .unwrap_or(now),
    };
    target.timestamp().as_second().max(0) as u64
}

/// Parses `90`, `1:30`, or `1:02:03` into seconds, or `None` if invalid.
pub fn parse_timing_seconds(raw: &str) -> Option<f64> {
    let s = raw.trim();
    if s.is_empty() || s.starts_with('-') {
        return None;
    }
    let parts: Vec<&str> = s.split(':').collect();
    let all_digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let seconds: u64 = match parts.as_slice() {
        [sec] if all_digits(sec) => sec.parse().ok()?,
        [min, sec] if all_digits(min) && all_digits(sec) => {
            let m: u64 = min.parse().ok()?;
            let s: u64 = sec.parse().ok()?;
            if s >= 60 {
                return None;
            }
            m.checked_mul(60)?.checked_add(s)?
        }
        [hr, min, sec] if all_digits(hr) && all_digits(min) && all_digits(sec) => {
            let h: u64 = hr.parse().ok()?;
            let m: u64 = min.parse().ok()?;
            let s: u64 = sec.parse().ok()?;
            if m >= 60 || s >= 60 {
                return None;
            }
            h.checked_mul(3600)?.checked_add(m.checked_mul(60)?)?.checked_add(s)?
        }
        _ => return None,
    };
    if seconds > MAX_TIMING_SECONDS {
        return None;
    }
    Some(seconds as f64)
}

pub fn format_timing_clock(seconds: u64) -> String {
    if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// Only one video or audio with a known positive duration can pick a Part.
/// Not for playlists, photos, GIFs, files, live streams, or unknown length.
pub fn can_choose_part(kind: Option<&str>, whole_playlist: bool, duration: Option<u64>) -> bool {
    !whole_playlist
        && matches!(kind, Some("video" | "audio"))
        && duration.is_some_and(|d| d > 0)
}

/// True when `start`/`end` pick a proper sub-range of a video with known `duration`.
pub fn is_part_active(start: Option<f64>, end: Option<f64>, duration: Option<u64>) -> bool {
    let s = start.unwrap_or(0.0).max(0.0);
    match duration.filter(|&d| d > 0) {
        None => s > 0.0 || end.is_some(),
        Some(d) => {
            let df = d as f64;
            let e = end.unwrap_or(df).min(df);
            s > 0.0 || e < df
        }
    }
}

/// Formats a chosen part as `12:30–18:05`, or `None` when the whole video is selected.
pub fn format_part_range(start: Option<f64>, end: Option<f64>, duration: Option<u64>) -> Option<String> {
    if !is_part_active(start, end, duration) {
        return None;
    }
    let s = start.unwrap_or(0.0).max(0.0).round() as u64;
    let raw_end = end.or_else(|| duration.map(|d| d as f64))?;
    let e = raw_end.max(0.0).round() as u64;
    let clamped_e = duration.filter(|&d| d > 0).map_or(e, |d| e.min(d));
    Some(format!("{}\u{2013}{}", format_timing_clock(s), format_timing_clock(clamped_e)))
}

pub fn part_summary_text(start: Option<f64>, end: Option<f64>, duration: Option<u64>) -> String {
    let Some(d) = duration.filter(|&d| d > 0) else {
        return "The whole video will be saved".into();
    };
    if !is_part_active(start, end, Some(d)) {
        return "The whole video will be saved".into();
    }
    let df = d as f64;
    let s = start.unwrap_or(0.0).clamp(0.0, df).round() as u64;
    let e = end.unwrap_or(df).clamp(0.0, df).round() as u64;
    let kept = e.saturating_sub(s);
    format!("{} of {} will be saved", format_timing_clock(kept), format_timing_clock(d))
}

pub fn estimate_part_bytes(full_bytes: Option<u64>, start: Option<f64>, end: Option<f64>, duration: Option<u64>) -> Option<u64> {
    let full = full_bytes?;
    if !is_part_active(start, end, duration) {
        return Some(full);
    }
    let Some(d) = duration.filter(|&d| d > 0) else {
        return Some(full);
    };
    let df = d as f64;
    let s = start.unwrap_or(0.0).clamp(0.0, df);
    let e = end.unwrap_or(df).clamp(s, df);
    let frac = ((e - s) / df).clamp(0.0, 1.0);
    Some(((full as f64 * frac).round() as u64).max(1))
}

pub fn is_youtube_url(url: &str) -> bool {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .split('@')
        .next_back()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let h = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(&host);
    h == "youtube.com" || h.ends_with(".youtube.com") || h == "youtu.be"
}

pub fn youtube_url_at(url: &str, start_seconds: Option<f64>) -> String {
    let Some(s) = start_seconds.map(|x| x.round() as i64).filter(|&x| x > 0) else {
        return url.to_string();
    };
    let (base_with_query, frag) = match url.split_once('#') {
        Some((a, f)) => (a, Some(f)),
        None => (url, None),
    };
    let (base, query) = match base_with_query.split_once('?') {
        Some((a, q)) => (a, Some(q)),
        None => (base_with_query, None),
    };
    let mut params: Vec<&str> = query
        .into_iter()
        .flat_map(|q| q.split('&'))
        .filter(|kv| {
            !kv.is_empty()
                && !kv.starts_with("t=")
                && !kv.starts_with("start=")
                && *kv != "t"
                && *kv != "start"
        })
        .collect();
    let t_param = format!("t={s}");
    params.push(&t_param);
    let mut out = format!("{base}?{}", params.join("&"));
    if let Some(f) = frag {
        out.push('#');
        out.push_str(f);
    }
    out
}

/// Apply the current Part or Stop-after choice to the engine `Options` sent on stash.
pub fn apply_timing(
    base: &Options,
    kind: Option<&str>,
    duration: Option<u64>,
    whole_playlist: bool,
    start: Option<f64>,
    end: Option<f64>,
    stop: StopPreset,
    now_epoch_sec: i64,
    tz: &TimeZone,
) -> Options {
    let clean = base.clone().lasting();
    if kind == Some("live") {
        let (stop_after, stop_at) = stop.to_engine_timing(now_epoch_sec, tz);
        return clean.timed(None, None, stop_after, stop_at);
    }
    if can_choose_part(kind, whole_playlist, duration) && is_part_active(start, end, duration) {
        let s = start.filter(|&v| v > 0.0);
        let e = match (end, duration) {
            (Some(v), Some(d)) if v < d as f64 => Some(v),
            (Some(v), None) => Some(v),
            _ => None,
        };
        return clean.timed(s, e, None, None);
    }
    clean
}

/// Format bytes concisely for the main button, matching Android's style (e.g. `42 MB`).
pub fn fmt_bytes_short(bytes: u64) -> String {
    let (n, unit) = crate::vault_ui::fmt_size(bytes);
    format!("{n} {unit}")
}

/// Step size for keyboard adjustments on the range bar.
pub fn range_step(duration: u64) -> u64 {
    (duration / 60).clamp(1, 30)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_seconds_minutes_and_hours() {
        assert_eq!(parse_timing_seconds("0"), Some(0.0));
        assert_eq!(parse_timing_seconds("90"), Some(90.0));
        assert_eq!(parse_timing_seconds("  90 "), Some(90.0));
        assert_eq!(parse_timing_seconds("1:30"), Some(90.0));
        assert_eq!(parse_timing_seconds("12:30"), Some(750.0));
        assert_eq!(parse_timing_seconds("18:05"), Some(1085.0));
        assert_eq!(parse_timing_seconds("1:02:03"), Some(3723.0));
        assert_eq!(parse_timing_seconds("01:02:03"), Some(3723.0));
        assert_eq!(parse_timing_seconds("42:10"), Some(2530.0));
    }

    #[test]
    fn rejects_invalid_times() {
        for bad in ["", "   ", "-5", "1:60", "1:60:00", "1:02:60", "1:2:3:4", "abc", "1:ab", ":30", "10:", "700000"] {
            assert_eq!(parse_timing_seconds(bad), None, "{bad}");
        }
    }

    #[test]
    fn formats_part_range_and_summary() {
        assert!(!is_part_active(None, None, Some(2530)));
        assert!(!is_part_active(Some(0.0), Some(2530.0), Some(2530)));
        assert_eq!(format_part_range(None, None, Some(2530)), None);
        assert_eq!(format_part_range(Some(0.0), Some(2530.0), Some(2530)), None);
        assert_eq!(part_summary_text(None, None, Some(2530)), "The whole video will be saved");

        assert!(is_part_active(Some(750.0), Some(1085.0), Some(2530)));
        assert_eq!(format_part_range(Some(750.0), Some(1085.0), Some(2530)).as_deref(), Some("12:30\u{2013}18:05"));
        assert_eq!(part_summary_text(Some(750.0), Some(1085.0), Some(2530)), "5:35 of 42:10 will be saved");
        assert_eq!(format_part_range(Some(3723.0), Some(3900.0), Some(4000)).as_deref(), Some("1:02:03\u{2013}1:05:00"));
        assert_eq!(format_part_range(Some(750.0), None, Some(2530)).as_deref(), Some("12:30\u{2013}42:10"));
    }

    #[test]
    fn estimates_part_size_proportionally() {
        assert_eq!(estimate_part_bytes(None, Some(750.0), Some(1085.0), Some(2530)), None);
        assert_eq!(estimate_part_bytes(Some(320_000_000), None, None, Some(2530)), Some(320_000_000));
        assert_eq!(estimate_part_bytes(Some(320_000_000), Some(750.0), Some(1085.0), Some(2530)), Some(42_371_542));
        assert_eq!(estimate_part_bytes(Some(320_000_000), Some(0.0), Some(1265.0), Some(2530)), Some(160_000_000));
    }

    #[test]
    fn part_eligibility_matches_requirements() {
        assert!(can_choose_part(Some("video"), false, Some(2530)));
        assert!(can_choose_part(Some("audio"), false, Some(180)));

        assert!(!can_choose_part(Some("playlist"), false, Some(2530)));
        assert!(!can_choose_part(Some("video"), true, Some(2530)));
        assert!(!can_choose_part(Some("gif"), false, Some(10)));
        assert!(!can_choose_part(Some("photo"), false, Some(10)));
        assert!(!can_choose_part(Some("file"), false, Some(10)));
        assert!(!can_choose_part(Some("live"), false, Some(10)));
        assert!(!can_choose_part(Some("video"), false, None));
        assert!(!can_choose_part(Some("video"), false, Some(0)));
        assert!(!can_choose_part(None, false, Some(120)));
    }

    #[test]
    fn next_twenty_three_computes_next_occurrence() {
        let tz = TimeZone::UTC;
        let morning = jiff::civil::date(2026, 12, 22).at(14, 0, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_second();
        let expected_today = jiff::civil::date(2026, 12, 22).at(23, 0, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_second() as u64;
        assert_eq!(next_twenty_three_epoch_seconds(morning, &tz), expected_today);

        let exact = expected_today as i64;
        let expected_tomorrow = jiff::civil::date(2026, 12, 23).at(23, 0, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_second() as u64;
        assert_eq!(next_twenty_three_epoch_seconds(exact, &tz), expected_tomorrow);

        let late = jiff::civil::date(2026, 12, 22).at(23, 30, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_second();
        assert_eq!(next_twenty_three_epoch_seconds(late, &tz), expected_tomorrow);
    }

    #[test]
    fn apply_timing_sends_expected_values() {
        let tz = TimeZone::UTC;
        let now = jiff::civil::date(2026, 12, 22).at(14, 0, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_second();
        let base = Options { playlist: Some(true), ..Options::default() };

        let part = apply_timing(&base, Some("video"), Some(2530), false, Some(750.0), Some(1085.0), StopPreset::Hour1, now, &tz);
        assert_eq!(part.start, Some(750.0));
        assert_eq!(part.end, Some(1085.0));
        assert_eq!(part.stop_after, None);
        assert_eq!(part.stop_at, None);
        assert_eq!(part.playlist, Some(false));
        assert!(part.validate().is_ok());

        let whole = apply_timing(&base, Some("video"), Some(2530), false, Some(0.0), Some(2530.0), StopPreset::Hour1, now, &tz);
        assert_eq!((whole.start, whole.end, whole.stop_after, whole.stop_at), (None, None, None, None));

        let live = apply_timing(&base, Some("live"), None, false, Some(10.0), Some(20.0), StopPreset::Hour1, now, &tz);
        assert_eq!(live.stop_after, Some(3600));
        assert_eq!((live.start, live.end, live.stop_at), (None, None, None));

        let at23 = apply_timing(&base, Some("live"), None, false, None, None, StopPreset::At23, now, &tz);
        let expected_23 = jiff::civil::date(2026, 12, 22).at(23, 0, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_second() as u64;
        assert_eq!(at23.stop_at, Some(expected_23));
        assert_eq!(at23.stop_after, None);
        assert_eq!(StopPreset::from_options(&at23), StopPreset::At23);

        let playlist = apply_timing(&base, Some("playlist"), Some(2530), true, Some(10.0), Some(20.0), StopPreset::Min30, now, &tz);
        assert_eq!((playlist.start, playlist.end, playlist.stop_after, playlist.stop_at), (None, None, None, None));
    }

    #[test]
    fn youtube_host_and_timestamp_url() {
        assert!(is_youtube_url("https://www.youtube.com/watch?v=abc"));
        assert!(is_youtube_url("https://m.youtube.com/watch?v=abc"));
        assert!(is_youtube_url("https://youtu.be/abc"));
        assert!(!is_youtube_url("https://vimeo.com/123"));
        assert!(!is_youtube_url("https://notyoutube.com/watch?v=abc"));

        assert_eq!(
            youtube_url_at("https://www.youtube.com/watch?v=abc&t=5", Some(750.0)),
            "https://www.youtube.com/watch?v=abc&t=750"
        );
        assert_eq!(
            youtube_url_at("https://youtu.be/abc", Some(0.0)),
            "https://youtu.be/abc"
        );
    }
}
