//! A one-line text field: typed or pasted text with a movable caret. GPUI 0.3 ships no text
//! input; this covers typing, paste, Left/Right/Home/End, Backspace/Delete, Enter and Escape.
// shortcut: no IME, selection or mouse placement of the caret; GPUI's EntityInputHandler
// (examples/input.rs) adds those when typing matters more than pasting.

use gpui::{Div, FocusHandle, Hsla, KeyDownEvent, ParentElement, Styled, div, px};

pub struct Field {
    pub text: String,
    /// Caret position, a byte offset on a character boundary.
    pub cursor: usize,
    pub focus: FocusHandle,
}

#[derive(Debug, PartialEq)]
pub enum Key {
    Changed,
    Moved,
    Submit,
    Escape,
    Ignored,
}

impl Field {
    pub fn new(focus: FocusHandle) -> Field {
        // A tracked handle is not a tab stop unless it says so.
        Field { text: String::new(), cursor: 0, focus: focus.tab_stop(true) }
    }

    pub fn set(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.text.len();
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    /// Insert at the caret, with a space between it and any text already there (for pasted links).
    pub fn paste(&mut self, text: &str) {
        (self.text, self.cursor) = join_paste(&self.text, self.cursor, text);
    }

    pub fn key(&mut self, e: &KeyDownEvent) -> Key {
        let k = &e.keystroke;
        if k.modifiers.control || k.modifiers.platform {
            return Key::Ignored; // shortcuts are key bindings
        }
        let at = self.cursor.min(self.text.len());
        let prev = |s: &str, i: usize| s[..i].char_indices().next_back().map_or(0, |(p, _)| p);
        let next = |s: &str, i: usize| s[i..].chars().next().map_or(i, |c| i + c.len_utf8());
        match k.key.as_str() {
            "backspace" if at > 0 => {
                let p = prev(&self.text, at);
                self.text.replace_range(p..at, "");
                self.cursor = p;
                Key::Changed
            }
            "delete" if at < self.text.len() => {
                let n = next(&self.text, at);
                self.text.replace_range(at..n, "");
                Key::Changed
            }
            "backspace" | "delete" => Key::Ignored,
            "left" => {
                self.cursor = prev(&self.text, at);
                Key::Moved
            }
            "right" => {
                self.cursor = next(&self.text, at);
                Key::Moved
            }
            "home" => {
                self.cursor = 0;
                Key::Moved
            }
            "end" => {
                self.cursor = self.text.len();
                Key::Moved
            }
            "enter" => Key::Submit,
            "escape" => Key::Escape,
            _ => match &k.key_char {
                Some(c) if !k.modifiers.alt && !c.chars().any(char::is_control) => {
                    self.text.insert_str(at, c);
                    self.cursor = at + c.len();
                    Key::Changed
                }
                _ => Key::Ignored,
            },
        }
    }

    /// The text with its caret. Text before the caret keeps its end in view (clipped on the left
    /// when long); text after it is cut at the right. The placeholder sits after the caret.
    pub fn view(&self, focused: bool, placeholder: &str, text_style: impl Fn(Div) -> Div, placeholder_style: impl Fn(Div) -> Div, caret: Hsla) -> Div {
        let bar = || div().flex_none().w(px(1.5)).h(px(18.)).mx(px(0.5)).bg(if focused { caret } else { gpui::transparent_black() });
        let row = div().flex_1().min_w_0().flex().items_center().overflow_hidden().whitespace_nowrap();
        if self.text.is_empty() {
            row.child(bar()).child(placeholder_style(div().min_w_0().truncate()).child(placeholder.to_string()))
        } else {
            let (before, after) = self.text.split_at(self.cursor.min(self.text.len()));
            row.child(text_style(div().flex_shrink(1.).min_w_0().overflow_hidden().flex().justify_end()).child(div().flex_none().child(before.to_string())))
                .child(bar())
                .child(text_style(div().flex_1().min_w_0().truncate()).child(after.to_string()))
        }
    }
}

/// `text` with `pasted` inserted at `cursor`, spaced from its neighbours, and the new caret.
pub fn join_paste(text: &str, cursor: usize, pasted: &str) -> (String, usize) {
    // One line: links on separate lines stay separate links.
    let pasted = &pasted.split_whitespace().collect::<Vec<_>>().join(" ");
    let at = cursor.min(text.len());
    let (before, after) = text.split_at(at);
    let lead = if before.is_empty() || before.ends_with(' ') { "" } else { " " };
    let tail = if after.is_empty() || after.starts_with(' ') { "" } else { " " };
    (format!("{before}{lead}{pasted}{tail}{after}"), before.len() + lead.len() + pasted.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paste_spaces_around_existing_text() {
        assert_eq!(join_paste("as music", 0, " https://x.com/a\n"), ("https://x.com/a as music".into(), 15));
        assert_eq!(join_paste("", 0, "a"), ("a".into(), 1));
        assert_eq!(join_paste("", 0, "x.com/a\r\n\nx.com/b\n").0, "x.com/a x.com/b");
        assert_eq!(join_paste("ab", 1, "x"), ("a x b".into(), 3));
    }
}
