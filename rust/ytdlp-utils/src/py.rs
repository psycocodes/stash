//! Python built-in semantics that yt-dlp's helpers rely on, so ports behave the same on odd input.

/// Python's `str.isspace()`: Unicode whitespace plus the ASCII separators `\x1c`–`\x1f`.
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// Python's `str.strip()` with no arguments.
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// The regex class for Python's `\s` in a `str` pattern (the `regex` crate's `\s` lacks `\x1c`–`\x1f`).
pub const S: &str = r"[\s\x1c-\x1f]";

/// First code point of each run of ten Unicode decimal digits (Unicode 16, as Python 3.14).
const DIGIT_ZEROS: [u32; 76] = [
    0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66,
    0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90,
    0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10,
    0x104a0, 0x10d30, 0x10d40, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0, 0x11450, 0x114d0,
    0x11650, 0x116c0, 0x116d0, 0x116da, 0x11730, 0x118e0, 0x11950, 0x11bf0, 0x11c50, 0x11d50,
    0x11da0, 0x11f50, 0x16130, 0x16a60, 0x16ac0, 0x16b50, 0x16d70, 0x1ccf0, 0x1d7ce, 0x1d7d8,
    0x1d7e2, 0x1d7ec, 0x1d7f6, 0x1e140, 0x1e2f0, 0x1e4f0, 0x1e5f1, 0x1e950, 0x1fbf0,
];

/// The value of a Unicode decimal digit (what Python's `int()` and `float()` accept), else `None`.
pub fn decimal(c: char) -> Option<u32> {
    let cp = c as u32;
    DIGIT_ZEROS
        .iter()
        .find(|&&z| (z..z + 10).contains(&cp))
        .map(|z| cp - z)
}

/// Unicode decimal digits replaced by ASCII ones, for Rust's ASCII-only number parsers.
pub fn ascii_digits(s: &str) -> String {
    s.chars()
        .map(|c| decimal(c).map_or(c, |d| char::from_digit(d, 10).unwrap_or(c)))
        .collect()
}

/// Python's `int(s)` for a base-10 `str`: surrounding whitespace, a sign, `_` between digits and
/// any Unicode decimal digits. `None` where Python raises `ValueError`.
/// Limitation: Python integers are unbounded; values beyond `i64` give `None` here.
pub fn int(s: &str) -> Option<i64> {
    let s = strip(s);
    let (neg, body) = match s.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let mut v: i64 = 0;
    let mut prev_digit = false;
    let mut any = false;
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '_' {
            // One underscore, only between digits.
            if !prev_digit || !chars.peek().is_some_and(|&n| decimal(n).is_some()) {
                return None;
            }
            prev_digit = false;
            continue;
        }
        let d = decimal(c)?;
        v = v.checked_mul(10)?.checked_add(d as i64)?;
        prev_digit = true;
        any = true;
    }
    if !any {
        return None;
    }
    Some(if neg { -v } else { v })
}

/// Python's `float(s)` for the plain decimal forms yt-dlp feeds it (`12`, `1.5`, Unicode digits).
pub fn float(s: &str) -> Option<f64> {
    ascii_digits(strip(s)).replace('_', "").parse::<f64>().ok()
}
