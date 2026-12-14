//! Python's `json.loads` / `json.dumps` (default arguments), as far as yt-dlp's helpers observe them:
//! dict order and duplicate keys, big integers, `NaN`/`Infinity`, `float.__repr__`, `ensure_ascii`.

/// A value as Python's `json.loads` returns it.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// Decimal digits with an optional `-`; Python ints are unbounded.
    Int(String),
    Float(f64),
    Str(String),
    List(Vec<Json>),
    /// A dict: insertion order, one entry per key.
    Dict(Vec<(String, Json)>),
}

/// `json.loads(s)`; `Err` carries Python's exception message.
pub fn loads(s: &str) -> Result<Json, String> {
    let mut p = Parser {
        s: s.as_bytes(),
        text: s,
        i: 0,
    };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("JSONDecodeError: Extra data: char {}", p.i));
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a [u8],
    text: &'a str,
    i: usize,
}

impl Parser<'_> {
    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("JSONDecodeError: {msg}: char {}", self.i))
    }

    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn eat(&mut self, lit: &str) -> bool {
        let hit = self.text[self.i..].starts_with(lit);
        if hit {
            self.i += lit.len();
        }
        hit
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.s.get(self.i) {
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'{') => self.dict(),
            Some(b'[') => self.list(),
            _ if self.eat("null") => Ok(Json::Null),
            _ if self.eat("true") => Ok(Json::Bool(true)),
            _ if self.eat("false") => Ok(Json::Bool(false)),
            _ if self.eat("NaN") => Ok(Json::Float(f64::NAN)),
            _ if self.eat("Infinity") => Ok(Json::Float(f64::INFINITY)),
            _ if self.eat("-Infinity") => Ok(Json::Float(f64::NEG_INFINITY)),
            _ => self.number(),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        let digits = |p: &mut Self| {
            let st = p.i;
            while p.s.get(p.i).is_some_and(u8::is_ascii_digit) {
                p.i += 1;
            }
            p.i - st
        };
        if self.s.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        match self.s.get(self.i) {
            Some(b'0') => self.i += 1,
            Some(b'1'..=b'9') => {
                digits(self);
            }
            _ => {
                self.i = start;
                return self.err("Expecting value");
            }
        }
        let int_end = self.i;
        if self.s.get(self.i) == Some(&b'.') {
            self.i += 1;
            if digits(self) == 0 {
                self.i -= 1;
            }
        }
        if matches!(self.s.get(self.i), Some(b'e' | b'E')) {
            let back = self.i;
            self.i += 1;
            if matches!(self.s.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if digits(self) == 0 {
                self.i = back;
            }
        }
        let t = &self.text[start..self.i];
        if self.i == int_end {
            Ok(Json::Int(if t == "-0" { "0".into() } else { t.into() }))
        } else {
            Ok(Json::Float(t.parse().unwrap_or(f64::NAN)))
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let h = self
            .text
            .get(self.i..self.i + 4)
            .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()));
        match h.and_then(|h| u32::from_str_radix(h, 16).ok()) {
            Some(v) => {
                self.i += 4;
                Ok(v)
            }
            None => self.err("Invalid \\uXXXX escape"),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out = String::new();
        loop {
            let rest = &self.text[self.i..];
            let Some(c) = rest.chars().next() else {
                return self.err("Unterminated string starting at");
            };
            self.i += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self.s.get(self.i).copied();
                    self.i += 1;
                    match e {
                        Some(b'"') => out.push('"'),
                        Some(b'\\') => out.push('\\'),
                        Some(b'/') => out.push('/'),
                        Some(b'b') => out.push('\x08'),
                        Some(b'f') => out.push('\x0c'),
                        Some(b'n') => out.push('\n'),
                        Some(b'r') => out.push('\r'),
                        Some(b't') => out.push('\t'),
                        Some(b'u') => {
                            let mut cp = self.hex4()?;
                            if (0xd800..0xdc00).contains(&cp)
                                && self.text[self.i..].starts_with("\\u")
                            {
                                let save = self.i;
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xdc00..0xe000).contains(&lo) {
                                    cp = 0x10000 + ((cp - 0xd800) << 10) + (lo - 0xdc00);
                                } else {
                                    self.i = save;
                                }
                            }
                            // shortcut: Python keeps lone surrogates; Rust strings cannot, so they become U+FFFD.
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        _ => {
                            self.i -= 1;
                            return self.err("Invalid \\escape");
                        }
                    }
                }
                c if (c as u32) < 0x20 => {
                    self.i -= 1;
                    return self.err("Invalid control character at");
                }
                c => out.push(c),
            }
        }
    }

    fn list(&mut self) -> Result<Json, String> {
        self.i += 1;
        let mut items = Vec::new();
        self.ws();
        if self.eat("]") {
            return Ok(Json::List(items));
        }
        loop {
            self.ws();
            items.push(self.value()?);
            self.ws();
            if self.eat("]") {
                return Ok(Json::List(items));
            }
            if !self.eat(",") {
                return self.err("Expecting ',' delimiter");
            }
        }
    }

    fn dict(&mut self) -> Result<Json, String> {
        self.i += 1;
        let mut d = Vec::new();
        self.ws();
        if self.eat("}") {
            return Ok(Json::Dict(d));
        }
        loop {
            self.ws();
            if self.s.get(self.i) != Some(&b'"') {
                return self.err("Expecting property name enclosed in double quotes");
            }
            let k = self.string()?;
            self.ws();
            if !self.eat(":") {
                return self.err("Expecting ':' delimiter");
            }
            self.ws();
            let v = self.value()?;
            set(&mut d, k, v);
            self.ws();
            if self.eat("}") {
                return Ok(Json::Dict(d));
            }
            if !self.eat(",") {
                return self.err("Expecting ',' delimiter");
            }
        }
    }
}

/// `d[k] = v` for a Python dict: an existing key keeps its place.
pub fn set(d: &mut Vec<(String, Json)>, k: String, v: Json) {
    match d.iter_mut().find(|(e, _)| *e == k) {
        Some(slot) => slot.1 = v,
        None => d.push((k, v)),
    }
}

/// `json.dumps(v)` with default arguments.
pub fn dumps(v: &Json) -> String {
    let mut out = String::new();
    dump(v, &mut out);
    out
}

fn dump(v: &Json, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Int(i) => out.push_str(i),
        Json::Float(f) => out.push_str(&float_json(*f)),
        Json::Str(s) => out.push_str(&dumps_str(s)),
        Json::List(items) => {
            out.push('[');
            for (n, item) in items.iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                dump(item, out);
            }
            out.push(']');
        }
        Json::Dict(d) => {
            out.push('{');
            for (n, (k, item)) in d.iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                out.push_str(&dumps_str(k));
                out.push_str(": ");
                dump(item, out);
            }
            out.push('}');
        }
    }
}

/// `json.dumps(s)` for a `str` (`ensure_ascii=True`).
pub fn dumps_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            ' '..='~' => out.push(c),
            _ => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{u:04x}"));
                }
            }
        }
    }
    out.push('"');
    out
}

/// A float as `json.dumps` writes it: `float.__repr__`, with `NaN` and `Infinity` spelled out.
pub fn float_json(f: f64) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    float_repr(f)
}

/// Python's `repr(float)` for a finite value: shortest round-trip digits, exponent form when the
/// decimal point would sit before position -4 or after 16.
pub fn float_repr(f: f64) -> String {
    let sci = format!("{:e}", f.abs());
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let decpt = exp.parse::<i32>().unwrap_or(0) + 1;
    let sign = if f.is_sign_negative() { "-" } else { "" };
    let n = digits.len() as i32;
    let body = if decpt <= -4 || decpt > 16 {
        let e = decpt - 1;
        let m = if n > 1 {
            format!("{}.{}", &digits[..1], &digits[1..])
        } else {
            digits
        };
        format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
    } else if decpt <= 0 {
        format!("0.{}{digits}", "0".repeat((-decpt) as usize))
    } else if decpt < n {
        format!(
            "{}.{}",
            &digits[..decpt as usize],
            &digits[decpt as usize..]
        )
    } else {
        format!("{digits}{}.0", "0".repeat((decpt - n) as usize))
    };
    format!("{sign}{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_like_python() {
        // Expected strings are CPython 3.14 `json.dumps(json.loads(src))`.
        for (src, want) in [
            (
                r#"{"b": 1, "a": [1.50, 1E5, -0], "b": 2}"#,
                r#"{"b": 2, "a": [1.5, 100000.0, 0]}"#,
            ),
            (
                "123456789012345678901234567890",
                "123456789012345678901234567890",
            ),
            (
                "[1e16, 1e15, 0.0001, 0.00001, -0.0, 1e400, NaN]",
                "[1e+16, 1000000000000000.0, 0.0001, 1e-05, -0.0, Infinity, NaN]",
            ),
            (
                r#""é😀\u007f""#,
                concat!("\"", "\\u00e9", "\\ud83d", "\\ude00", "\\u007f", "\""),
            ),
        ] {
            assert_eq!(dumps(&loads(src).unwrap()), want, "{src}");
        }
        assert!(loads("[1,]").is_err());
        assert!(loads("\"a\nb\"").is_err());
        assert!(loads(" 1 2").is_err());
    }
}
