//! How things look in a terminal (docs/UX-GUIDE.md section 4): palette, logo, plain fallbacks and
//! widths. Colour is decided per stream; a stream that is not a terminal gets none.

use std::io::IsTerminal;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Color {
    None,
    Basic,
    Ansi256,
    True,
}

#[derive(Clone, Copy)]
pub struct Style {
    pub color: Color,
    pub utf8: bool,
}

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

/// The first of LC_ALL, LC_CTYPE, LANG that is set decides.
pub fn utf8() -> bool {
    cfg!(windows)
        || ["LC_ALL", "LC_CTYPE", "LANG"].iter().map(|k| env(k)).find(|v| !v.is_empty()).is_some_and(|v| {
            let v = v.to_ascii_lowercase();
            v.contains("utf-8") || v.contains("utf8")
        })
}

fn depth(tty: bool, no_color: &str, term: &str, colorterm: &str) -> Color {
    if !tty || !no_color.is_empty() || term == "dumb" {
        Color::None
    } else if matches!(colorterm, "truecolor" | "24bit") {
        Color::True
    } else if term.contains("256color") {
        Color::Ansi256
    } else {
        Color::Basic
    }
}

impl Style {
    fn new(tty: bool) -> Style {
        Style { color: depth(tty, &env("NO_COLOR"), &env("TERM"), &env("COLORTERM")), utf8: utf8() }
    }
    pub fn stdout() -> Style {
        Style::new(std::io::stdout().is_terminal())
    }
    pub fn stderr() -> Style {
        Style::new(std::io::stderr().is_terminal())
    }

    fn paint(&self, code: &str, s: &str) -> String {
        if self.color != Color::None && !s.is_empty() { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    pub fn dim(&self, s: &str) -> String {
        self.paint("2", s)
    }
    pub fn bold(&self, s: &str) -> String {
        self.paint("1", s)
    }
    fn accent_code(&self) -> &'static str {
        match self.color {
            Color::True => "38;2;26;150;138",
            Color::Ansi256 => "38;5;30",
            _ => "36",
        }
    }
    /// The arrow and the `›` prompt, nothing else.
    pub fn accent(&self, s: &str) -> String {
        self.paint(self.accent_code(), s)
    }
    pub fn alert(&self, s: &str) -> String {
        let code = match self.color {
            Color::True => "38;2;229;72;77",
            Color::Ansi256 => "38;5;167",
            _ => "31",
        };
        self.paint(code, s)
    }
    pub fn glyph<'a>(&self, utf8: &'a str, ascii: &'a str) -> &'a str {
        if self.utf8 { utf8 } else { ascii }
    }

    /// Fixed words and engine messages without UTF-8. Titles and paths are not passed through here.
    pub fn plain(&self, s: &str) -> String {
        if self.utf8 {
            return s.to_string();
        }
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            match c {
                '…' => out.push_str("..."),
                '·' => out.push(','),
                '—' | '–' => out.push('-'),
                '“' | '”' => out.push('"'),
                '‘' | '’' => out.push('\''),
                '✓' => out.push('+'),
                '✕' => out.push('x'),
                '●' => out.push('*'),
                '›' => out.push('>'),
                '×' => out.push('x'),
                '≤' => out.push_str("<="),
                '⠂' => out.push('.'),
                '\u{2800}'..='\u{28ff}' => out.push('#'),
                c => out.push(c),
            }
        }
        out
    }

    /// `s` cut to `w` terminal cells, ending in "…" (or "...") when cut.
    pub fn fit(&self, s: &str, w: usize) -> String {
        fit_with(s, w, self.glyph("…", "..."))
    }

    /// `s` with its front cut off to fit `w` cells, for folders, whose end says the most.
    pub fn fit_end(&self, s: &str, w: usize) -> String {
        if cells(s) <= w {
            return s.to_string();
        }
        let dots = self.glyph("…", "...");
        let mut start = s.len();
        for (i, _) in s.char_indices().rev() {
            if cells(&s[i..]) + cells(dots) > w {
                break;
            }
            start = i;
        }
        format!("{dots}{}", &s[start..])
    }

    /// `p` of the way through, in `n` braille cells: full cells dense, the edge cell part-filled, the rest a dim dotted track.
    pub fn bar(&self, p: f32, n: usize) -> String {
        let eighths = (p.clamp(0.0, 1.0) * (n * 8) as f32).round() as usize;
        let (full, part) = (eighths / 8, eighths % 8);
        let (fill, levels, track) = if self.utf8 { ("⣿", ["", "⡀", "⣀", "⣄", "⣤", "⣦", "⣶", "⣷"], "⠂") } else { ("#", ["", ".", ".", ".", "#", "#", "#", "#"], ".") };
        let mut s = fill.repeat(full);
        let mut used = full;
        if part > 0 && full < n {
            s += levels[part];
            used += 1;
        }
        s + &self.dim(&track.repeat(n - used))
    }

    /// No total yet: a small halftone cluster drifts along the dotted track.
    pub fn drift(&self, frame: usize, n: usize) -> String {
        if !self.utf8 {
            return self.dim(&".".repeat(n));
        }
        let head = frame % (n + 4);
        (0..n)
            .map(|i| match head.checked_sub(i) {
                Some(0) | Some(2) => "⣀".to_string(),
                Some(1) => "⣤".to_string(),
                _ => self.dim("⠂"),
            })
            .collect()
    }

    /// The stash arrow and name, with an empty line above and below. `large` needs 62 cells, small 33.
    pub fn logo(&self, large: bool) -> Vec<String> {
        if !self.utf8 {
            return vec![String::new(), "  stash".into(), String::new()];
        }
        // Each row: the arrow's cells, then the name. `dim` marks the arrow's top and side squares.
        let dim = |s: &str| self.paint(&format!("2;{}", self.accent_code()), s);
        let a = |s: &str| self.accent(s);
        let rows: Vec<String> = if large {
            vec![
                format!("      {}                    ██                        ██", dim("▇▇")),
                format!("      {}                    ██                        ██", a("▇▇")),
                format!("      {}        ▄███████  ██████  ▄███████  ▄███████  ███████▄", a("▇▇")),
                format!("  {}  {}  {}    ██▄▄▄▄▄     ██    ██    ██  ██▄▄▄▄▄   ██    ██", dim("▇▇"), a("▇▇"), dim("▇▇")),
                format!("    {}       ▀▀▀▀▀██    ██    ██    ██   ▀▀▀▀▀██  ██    ██", a("▇▇▇▇▇▇")),
                format!("      {}        ███████▀    ▀███  ▀███████  ███████▀  ██    ██", a("▇▇")),
            ]
        } else {
            vec![
                format!("    {}           █            █", dim("█")),
                format!("  {} {} {}   ▄█▀▀ ▀█▀ ▄▀▀█ ▄█▀▀ █▀▀▄", dim("▄"), a("█"), dim("▄")),
                format!("   {}    ▄▄█▀  █▄ ▀▄▄█ ▄▄█▀ █  █", a("▀█▀")),
            ]
        };
        std::iter::once(String::new()).chain(rows).chain(std::iter::once(String::new())).collect()
    }
}

/// Terminal cells: East Asian wide and emoji count two, combining marks and joiners none. A terminal
/// that does not join an emoji sequence draws each part, so the larger of the two measures is used.
pub fn cells(s: &str) -> usize {
    s.chars().map(|c| c.width().unwrap_or(1)).sum::<usize>().max(s.width())
}

/// Cells of a line that may carry colour codes.
pub fn visible(s: &str) -> usize {
    let mut plain = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for e in chars.by_ref() {
                if e.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    cells(&plain)
}

fn fit_with(s: &str, w: usize, dots: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if cells(&s) <= w {
        return s;
    }
    let dots = if cells(dots) > w { "" } else { dots };
    let mut out = String::new();
    for c in s.chars() {
        out.push(c);
        if cells(&out) + cells(dots) > w {
            out.pop();
            break;
        }
    }
    // A joiner left at the cut would glue the dots to the emoji before it.
    out.truncate(out.trim_end_matches('\u{200d}').len());
    out + dots
}

pub fn fit(s: &str, w: usize) -> String {
    fit_with(s, w, if utf8() { "…" } else { "..." })
}

/// `s` padded with spaces to `w` cells.
pub fn pad(s: &str, w: usize) -> String {
    format!("{s}{}", " ".repeat(w.saturating_sub(visible(s))))
}

/// Words of `s` in lines of at most `w` cells; a longer word is cut across lines.
pub fn wrap(s: &str, w: usize) -> Vec<String> {
    let w = w.max(2);
    let mut lines = vec![String::new()];
    for word in s.split_whitespace() {
        let last = lines.last_mut().unwrap();
        if !last.is_empty() && cells(last) + 1 + cells(word) <= w {
            last.push(' ');
            last.push_str(word);
            continue;
        }
        if !last.is_empty() {
            lines.push(String::new());
        }
        for c in word.chars() {
            let last = lines.last_mut().unwrap();
            last.push(c);
            if cells(last) > w {
                last.pop();
                lines.push(c.to_string());
            }
        }
    }
    lines
}

/// Columns and rows of the terminal on `fd` (1 stdout, 2 stderr).
pub fn size_of(fd: i32) -> (usize, usize) {
    #[cfg(unix)]
    {
        let mut w: libc::winsize = unsafe { std::mem::zeroed() };
        if unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut w) } == 0 && w.ws_col > 0 {
            return (w.ws_col as usize, if w.ws_row > 0 { w.ws_row as usize } else { 24 });
        }
    }
    let _ = fd;
    (env("COLUMNS").parse().unwrap_or(80), 24)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Style = Style { color: Color::None, utf8: true };

    #[test]
    fn colour_depth() {
        assert_eq!(depth(true, "", "xterm-256color", "truecolor"), Color::True);
        assert_eq!(depth(true, "", "xterm-256color", ""), Color::Ansi256);
        assert_eq!(depth(true, "", "xterm", ""), Color::Basic);
        assert_eq!(depth(true, "1", "xterm", "truecolor"), Color::None);
        assert_eq!(depth(true, "", "dumb", "truecolor"), Color::None);
        assert_eq!(depth(false, "", "xterm", "24bit"), Color::None);
    }

    #[test]
    fn bar_fills_in_eighths_and_keeps_its_width() {
        for p in [0.0, 0.01, 0.37, 0.5, 0.99, 1.0, 1.5] {
            assert_eq!(PLAIN.bar(p, 16).chars().count(), 16, "{p}");
        }
        assert_eq!(PLAIN.bar(0.5, 16), format!("{}{}", "⣿".repeat(8), "⠂".repeat(8)));
        assert!(PLAIN.bar(0.03, 16).starts_with('⣤'));
        assert!(Style { utf8: false, ..PLAIN }.bar(0.37, 40).is_ascii());
    }

    #[test]
    fn widths_of_wide_combining_and_emoji() {
        assert_eq!(cells("日本語"), 6);
        assert_eq!(cells("e\u{301}"), 1);
        assert_eq!(cells("❤\u{fe0f}"), 2);
        assert_eq!(cells("👨\u{200d}👩\u{200d}👧"), 6);
        assert_eq!(fit_with("abcdef", 4, "…"), "abc…");
        assert_eq!(fit_with("abcdef", 5, "..."), "ab...");
        assert_eq!(fit_with("abc", 4, "…"), "abc");
        for w in 0..9 {
            assert!(cells(&fit_with("日本語👨\u{200d}👩x", w, "…")) <= w, "{w}");
        }
        assert_eq!(fit_with("a\nb", 5, "…"), "a b");
        assert_eq!(visible("\x1b[2mab\x1b[0m"), 2);
        assert_eq!(PLAIN.fit_end("/home/me/Videos", 8), "…/Videos");
    }

    #[test]
    fn long_words_are_cut_and_the_logo_fits() {
        assert!(wrap("see https://example.com/a/very/long/path now", 10).iter().all(|l| cells(l) <= 10));
        for large in [true, false] {
            let w = if large { 62 } else { 33 };
            assert!(PLAIN.logo(large).iter().all(|l| cells(l) <= w));
        }
        assert_eq!(Style { utf8: false, ..PLAIN }.logo(true), ["", "  stash", ""]);
        assert_eq!(Style { utf8: false, ..PLAIN }.plain("a … ✓ ⣿⠂ — b"), "a ... + #. - b");
    }
}
