//! HTML and JavaScript text helpers: ports of yt-dlp's `unescapeHTML`, `clean_html`,
//! `url_or_none` and `js_to_json` (`yt_dlp/utils/_utils.py`, Unlicense).

use crate::entities::ENTITIES;
use crate::pyjson::{self, Json};
use crate::{fre, py, re};
use regex::Regex;
use std::sync::LazyLock;

/// Port of `_htmlentity_transform`: one `name;` / `#123;` / `#x7b;` entity to its text.
fn entity(with_semicolon: &str) -> String {
    let name = &with_semicolon[..with_semicolon.len() - 1];
    if let Ok(i) = ENTITIES.binary_search_by(|(k, _)| (*k).cmp(name)) {
        return ENTITIES[i].1.to_string();
    }
    static NUM: LazyLock<Regex> = LazyLock::new(|| re(r"^#(x[0-9a-fA-F]+|[0-9]+)"));
    if let Some(c) = NUM.captures(name) {
        let n = &c[1];
        let v = match n.strip_prefix('x') {
            Some(h) => u32::from_str_radix(h, 16),
            None => n.parse::<u32>(),
        };
        // shortcut: Python returns a lone surrogate for &#xD800; and raises OverflowError past
        // 2^31; both stay literal text here, since Rust strings cannot hold surrogates.
        if let Some(ch) = v.ok().and_then(char::from_u32) {
            return ch.to_string();
        }
    }
    format!("&{name};")
}

/// HTML entities decoded the way yt-dlp does it. Port of `unescapeHTML`.
pub fn unescape_html(s: &str) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| re(r"&([^&;]+;)"));
    R.replace_all(s, |c: &regex::Captures| entity(&c[1]))
        .into_owned()
}

/// An HTML snippet as readable text: `<br>` and paragraph breaks become newlines, tags go,
/// entities are decoded. Port of `clean_html`.
pub fn clean_html(html: &str) -> String {
    static WS: LazyLock<Regex> = LazyLock::new(|| re(&format!("{}+", py::S)));
    static BR: LazyLock<Regex> =
        LazyLock::new(|| re(&format!("{s}?<{s}?br{s}?/?{s}?>{s}?", s = py::S)));
    static P: LazyLock<Regex> =
        LazyLock::new(|| re(&format!("<{s}?/{s}?p{s}?>{s}?<{s}?p[^>]*>", s = py::S)));
    static TAG: LazyLock<Regex> = LazyLock::new(|| re("<.*?>"));
    let h = WS.replace_all(html, " ");
    let h = BR.replace_all(&h, "\n");
    let h = P.replace_all(&h, "\n");
    let h = TAG.replace_all(&h, "");
    py::strip(&unescape_html(&h)).to_string()
}

/// The URL, trimmed, when it starts with a scheme yt-dlp downloads from (or `//`).
/// Port of `url_or_none`.
pub fn url_or_none(url: &str) -> Option<String> {
    static R: LazyLock<Regex> =
        LazyLock::new(|| re(r"^(?:(?:https?|rtm(?:pt?[es]?|fp)|ftps?|wss?):)?//"));
    let u = py::strip(url);
    (!url.is_empty() && R.is_match(u)).then(|| u.to_string())
}

/// `re.sub` with a callback that may fail.
fn sub(
    re: &fancy_regex::Regex,
    text: &str,
    mut f: impl FnMut(&fancy_regex::Captures<'_, str>) -> Result<String, String>,
) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for caps in re.captures_iter(text) {
        let caps = caps.map_err(|e| format!("RuntimeError: {e}"))?;
        let Some(m) = caps.get(0) else { continue };
        out.push_str(&text[last..m.start()]);
        out.push_str(&f(&caps)?);
        last = m.end();
    }
    out.push_str(&text[last..]);
    Ok(out)
}

/// Python's `str(int(digits, base))` for any length of digits.
fn to_decimal(digits: &str, base: u32) -> String {
    const LIMB: u64 = 1_000_000_000;
    let mut limbs: Vec<u64> = vec![0]; // little-endian, base 10^9
    for c in digits.chars() {
        let mut carry = u64::from(c.to_digit(base).unwrap_or(0));
        for l in &mut limbs {
            let v = *l * u64::from(base) + carry;
            *l = v % LIMB;
            carry = v / LIMB;
        }
        if carry > 0 {
            limbs.push(carry);
        }
    }
    let mut it = limbs.iter().rev();
    let mut s = it.next().map_or_else(String::new, u64::to_string);
    for l in it {
        s.push_str(&format!("{l:09}"));
    }
    s
}

const STRING_RE: &str = r#"'(?:\\.|[^\\'])*'|"(?:\\.|[^\\"])*"|`(?:\\.|[^\\`])*`"#;
const COMMENT_RE: &str =
    r"/\*(?:(?!\*/).)*?\*/|//[^\r\n\x{2028}\x{2029}]*(?:\r\n|[\r\n\x{2028}\x{2029}]|$)";

fn skip_re() -> String {
    format!("{s}*(?:{COMMENT_RE})?{s}*", s = py::S)
}

/// JavaScript object/array literal text rewritten as JSON: quotes keys and single-quoted or
/// template strings, drops comments and trailing commas, turns hex/octal into decimal,
/// substitutes `vars` (name → JSON text). With `strict`, unknown names are an error instead of
/// being quoted. Port of `js_to_json`.
pub fn js_to_json(code: &str, vars: &[(&str, &str)], strict: bool) -> Result<String, String> {
    static ARRAY: LazyLock<fancy_regex::Regex> =
        LazyLock::new(|| fre(&format!(r"(?:new{}+)?Array\((.*?)\)", py::S)));
    static MAP: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fre(r"new Map\((\[.*?\])?\)"));
    static DATE: LazyLock<fancy_regex::Regex> =
        LazyLock::new(|| fre(&format!(r"new Date\(({STRING_RE})\)")));
    static NEW: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fre(r"new \w+\((.*?)\)"));
    static PARSE_INT: LazyLock<fancy_regex::Regex> =
        LazyLock::new(|| fre(r"parseInt\([^\d]+(\d+)[^\d]+\)"));
    static IIFE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
        fre(&format!(
            r#"\(function\([^)]*\){s}*\{{[^}}]*\}}{s}*\){s}*\({s}*(["'][^)]*["']){s}*\)"#,
            s = py::S
        ))
    });
    static TOKEN: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
        let skip = skip_re();
        fre(&format!(
            "(?s){STRING_RE}|{COMMENT_RE}|,(?={skip}[\\]}}])|void{s}0|\
             (?:(?<![0-9])[eE]|[a-df-zA-DF-Z_$])[.a-zA-Z_$0-9]*|\
             \\b(?:0[xX][0-9a-fA-F]+|(?<!\\.)0+[0-7]+)(?:{skip}:)?|\
             [0-9]+(?={skip}:)|!+",
            s = py::S
        ))
    });
    let group =
        |c: &fancy_regex::Captures<'_, str>, i| c.get(i).map_or("", |m| m.as_str()).to_string();

    let code = sub(&ARRAY, code, |c| Ok(format!("[{}]", group(c, 1))))?;
    let code = sub(&MAP, &code, |c| {
        let inner = c.get(1).map_or("[]", |m| m.as_str());
        create_map(&js_to_json(inner, vars, false)?)
    })?;
    let code = if strict {
        code
    } else {
        let code = sub(&DATE, &code, |c| Ok(group(c, 1)))?;
        let code = sub(&NEW, &code, |c| Ok(pyjson::dumps_str(&group(c, 0))))?;
        let code = sub(&PARSE_INT, &code, |c| Ok(group(c, 1)))?;
        sub(&IIFE, &code, |c| Ok(group(c, 1)))?
    };
    sub(&TOKEN, &code, |c| fix_kv(&group(c, 0), vars, strict))
}

/// One token of `js_to_json`: the inner `fix_kv`.
fn fix_kv(v: &str, vars: &[(&str, &str)], strict: bool) -> Result<String, String> {
    static TEMPLATE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fre(r"(?s)\$\{([^}]+)\}"));
    static ESCAPE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fre(r#"(?s)(")|\\(.)"#));
    static INTEGERS: LazyLock<[(fancy_regex::Regex, u32); 2]> = LazyLock::new(|| {
        let skip = skip_re();
        [
            (fre(&format!(r"(?s)^(0[xX][0-9a-fA-F]+){skip}:?$")), 16),
            (fre(&format!(r"(?s)^(0+[0-7]+){skip}:?$")), 8),
        ]
    });
    match v {
        "true" | "false" | "null" => return Ok(v.into()),
        "undefined" | "void 0" => return Ok("null".into()),
        _ if v.starts_with("/*") || v.starts_with("//") || v.starts_with('!') || v == "," => {
            return Ok(String::new());
        }
        _ => {}
    }
    if let Some(q @ ('\'' | '"' | '`')) = v.chars().next() {
        let inner = &v[1..v.len() - 1];
        let inner = if q == '`' {
            sub(&TEMPLATE, inner, |c| {
                let evaluated = js_to_json(c.get(1).map_or("", |m| m.as_str()), vars, strict)?;
                if !evaluated.starts_with('"') {
                    // Python indexes evaluated[0], so an empty result raises.
                    return if evaluated.is_empty() {
                        Err("IndexError: string index out of range".into())
                    } else {
                        Ok(evaluated)
                    };
                }
                Ok(match pyjson::loads(&evaluated) {
                    Ok(Json::Str(s)) => s,
                    _ => evaluated,
                })
            })?
        } else {
            inner.to_string()
        };
        let escaped = sub(&ESCAPE, &inner, |c| {
            let e = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
            Ok(match e {
                "\"" | "\\" | "b" | "f" | "n" | "r" | "t" | "u" => format!("\\{e}"),
                "x" => "\\u00".into(),
                "\n" => String::new(),
                _ => e.into(),
            })
        })?;
        return Ok(format!("\"{escaped}\""));
    }
    for (re, base) in INTEGERS.iter() {
        if let Ok(Some(c)) = re.captures(v) {
            let digits = c.get(1).map_or("", |m| m.as_str());
            let digits = if *base == 16 { &digits[2..] } else { digits };
            let i = to_decimal(digits, *base);
            return Ok(if v.ends_with(':') {
                format!("\"{i}\":")
            } else {
                i
            });
        }
    }
    if let Some((_, val)) = vars.iter().find(|(k, _)| *k == v) {
        if !strict && pyjson::loads(val).is_err() {
            return Ok(pyjson::dumps_str(val));
        }
        return Ok((*val).to_string());
    }
    if strict {
        return Err(format!("ValueError: Unknown value: {v}"));
    }
    Ok(format!("\"{v}\""))
}

/// `json.dumps(dict(json.loads(text)))`, the body of `new Map([...])`.
fn create_map(text: &str) -> Result<String, String> {
    // Dict keys compare as Python values do: True == 1 == 1.0, and NaN equals nothing.
    #[derive(PartialEq)]
    enum Key {
        Str(String),
        Num(String),
        Float(u64),
        Null,
        Unique,
    }
    fn key(k: &Json) -> Result<(Key, String), String> {
        Ok(match k {
            Json::Str(s) => (Key::Str(s.clone()), s.clone()),
            Json::Bool(b) => (Key::Num(u8::from(*b).to_string()), b.to_string()),
            Json::Int(i) => (Key::Num(i.clone()), i.clone()),
            Json::Float(f) if f.is_nan() => (Key::Unique, pyjson::float_json(*f)),
            Json::Float(f) if f.is_finite() && f.fract() == 0.0 => {
                let n = format!("{f:.0}");
                (
                    Key::Num(if n == "-0" { "0".into() } else { n }),
                    pyjson::float_json(*f),
                )
            }
            Json::Float(f) => (Key::Float(f.to_bits()), pyjson::float_json(*f)),
            Json::Null => (Key::Null, "null".into()),
            Json::List(_) => return Err("TypeError: unhashable type: 'list'".into()),
            Json::Dict(_) => return Err("TypeError: unhashable type: 'dict'".into()),
        })
    }
    let chars = |s: &str| s.chars().map(|c| Json::Str(c.into())).collect::<Vec<_>>();
    let pairs: Vec<Json> = match pyjson::loads(text)? {
        Json::Dict(d) => return Ok(pyjson::dumps(&Json::Dict(d))),
        Json::List(items) => items,
        Json::Str(s) => chars(&s),
        _ => return Err("TypeError: object is not iterable".into()),
    };
    let mut keys: Vec<Key> = Vec::new();
    let mut out: Vec<(String, Json)> = Vec::new();
    for (n, p) in pairs.into_iter().enumerate() {
        let seq = match p {
            Json::List(items) => items,
            Json::Str(s) => chars(&s),
            Json::Dict(d) => d.into_iter().map(|(k, _)| Json::Str(k)).collect(),
            _ => {
                return Err(format!(
                    "TypeError: cannot convert dictionary update sequence element #{n} to a sequence"
                ));
            }
        };
        let [k, v]: [Json; 2] = seq.try_into().map_err(|s: Vec<Json>| {
            format!(
                "ValueError: dictionary update sequence element #{n} has length {}; 2 is required",
                s.len()
            )
        })?;
        let (id, text) = key(&k)?;
        match keys.iter().position(|e| *e == id && id != Key::Unique) {
            Some(i) => out[i].1 = v,
            None => {
                keys.push(id);
                out.push((text, v));
            }
        }
    }
    Ok(pyjson::dumps(&Json::Dict(out)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values are yt-dlp's own test_utils.py assertions.
    #[test]
    fn html() {
        assert_eq!(unescape_html("%20;"), "%20;");
        assert_eq!(unescape_html("&#x2F;"), "/");
        assert_eq!(unescape_html("&#47;"), "/");
        assert_eq!(unescape_html("&eacute;"), "é");
        assert_eq!(unescape_html("&#2013266066;"), "&#2013266066;");
        assert_eq!(unescape_html("&a&quot;"), "&a\"");
        assert_eq!(unescape_html("&period;&apos;"), ".'");
        assert_eq!(clean_html("a:\nb"), "a: b");
        assert_eq!(clean_html("a:\n   \"b\""), "a: \"b\"");
        assert_eq!(clean_html("a<br>\u{a0}b"), "a\nb");
        assert_eq!(
            url_or_none(" https://x.example/a "),
            Some("https://x.example/a".into())
        );
        assert_eq!(url_or_none("mailto:a@b"), None);
    }

    #[test]
    fn js() {
        let j = |s| js_to_json(s, &[], false).unwrap();
        assert_eq!(
            j("{abc_def:'1\\'\\\\2\\\\\\'3\"4'}"),
            r#"{"abc_def":"1'\\2\\'3\"4"}"#
        );
        assert_eq!(j("{\"abc\": true}"), "{\"abc\": true}");
        assert_eq!(
            j("[0x7f, 0o7, 077, 0xFFFFFFFFFFFFFFFFFFFF]"),
            "[127, 0\"o7\", 63, 1208925819614629174706175]"
        );
        assert_eq!(
            j("{a: 1, /* c */ b: [2, 3,], }"),
            "{\"a\": 1,  \"b\": [2, 3] }"
        );
        assert_eq!(j("42a1"), "42\"a1\"");
        assert_eq!(
            j("new Map([Array(5, 10),new Array(15,5)])"),
            "{\"5\": 10, \"15\": 5}"
        );
        assert_eq!(
            js_to_json("`${name}\"${name}\"`", &[("name", "5")], false).unwrap(),
            r#""5\"5\"""#
        );
        assert!(js_to_json("{a: b}", &[], true).is_err());
    }
}
