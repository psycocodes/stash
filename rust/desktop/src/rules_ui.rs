//! The Rules page: every rule as a sentence, in the order they win; a new one is made by filling in
//! the same sentence; and "Where would this go?" tries a link against them.

use crate::field::{Field, Key};
use crate::queue_ui::RAIL;
use crate::theme::*;
use crate::ui::{Tap, StashApp, icon, round};
use crate::vault_ui::SharedId;
use stash_engine::rules::{Folder, MediaType, RuleChoice, RuleRow, STARTER, Tree};
use gpui::{AnyElement, ClickEvent, Context, Div, FontWeight, KeyDownEvent, Stateful, Window, div, prelude::*, px};
use std::time::Instant;

const CARD: u32 = 0x1a1a1a;
const SITES: [&str; 6] = ["youtube.com", "x.com", "instagram.com", "reddit.com", "tiktok.com", "soundcloud.com"];
const EXAMPLES: [(&str, &str, MediaType); 3] = [
    ("A YouTube video", "https://youtube.com/watch", MediaType::Video),
    ("A YouTube song", "https://youtube.com/watch", MediaType::Audio),
    ("An Instagram photo", "https://instagram.com/p", MediaType::Photo),
];

pub struct RulesUi {
    probe: Field,
    /// One of the example chips, tried instead of the typed link.
    example: Option<usize>,
    draft: Option<Draft>,
}

/// A sentence being filled in.
pub struct Draft {
    /// The folder whose rule is being changed; `None` for a new rule.
    id: Option<u64>,
    media: Option<MediaType>,
    site: Option<String>,
    pub folder: Option<String>,
    /// Which blank shows its choices: 0 type, 1 site, 2 folder.
    active: u8,
    /// The type and site blanks have been filled (with "anything" and "any site" too).
    set: [bool; 2],
    /// A site that is not among the chips.
    other: Field,
    error: Option<String>,
}

impl Draft {
    fn new(other: Field) -> Draft {
        Draft { id: None, media: None, site: None, folder: None, active: 0, set: [false; 2], other, error: None }
    }

    fn of(row: &RuleRow, other: Field) -> Draft {
        Draft { id: Some(row.id), media: row.media, site: row.host.clone(), folder: Some(row.folder.clone()), active: 0, set: [true; 2], other, error: None }
    }

    /// A rule needs a folder, and a type or a site to match.
    fn ready(&self) -> bool {
        self.folder.is_some() && (self.media.is_some() || self.site.is_some())
    }
}

fn media_words(m: Option<MediaType>) -> &'static str {
    match m {
        None => "anything",
        Some(MediaType::Video) => "video",
        Some(MediaType::Audio) => "audio",
        Some(MediaType::Photo) => "a photo",
        Some(MediaType::Gif) => "a GIF",
        Some(MediaType::Playlist) => "a playlist",
        Some(MediaType::Captions) => "captions",
    }
}

/// A rule as words and tokens, `true` for a token: "If it's **audio** from **youtube.com**, save it to
/// **Music**." What the rule does not ask about is left out.
fn parts(row: &RuleRow) -> Vec<(String, bool)> {
    let word = |s: &str| (s.to_string(), false);
    let mut out = vec![word("If it's")];
    if row.media.is_some() {
        out.push((media_words(row.media).to_string(), true));
    }
    if let Some(h) = &row.host {
        out.extend([word("from"), (h.clone(), true)]);
    }
    out.extend([word(", save it to"), (row.folder.clone(), true), word(".")]);
    out
}

/// The folder's own colours, small, beside its name.
fn swatch(colour: Option<&str>, name: &str, side: f32) -> Div {
    let [_, light, main, ..] = crate::vault_ui::colours(colour, name);
    div().size(px(side)).flex_none().rounded(px(side * 0.3)).bg(gpui::linear_gradient(150., gpui::linear_color_stop(rgb(light), 0.), gpui::linear_color_stop(rgb(main), 0.6)))
}

fn starter_folder<'a>(t: &'a Tree, name: &str) -> Option<&'a Folder> {
    t.children(None).find(|f| f.name.eq_ignore_ascii_case(name))
}

fn add_starter(t: &mut Tree) {
    for (name, site, media) in STARTER {
        if let Some(id) = starter_folder(t, name).filter(|f| f.rule.is_none()).map(|f| f.id) {
            // Refused only when another folder has the rule; that one keeps it.
            let _ = t.set_rule(id, &RuleChoice::Set { site: site.map(str::to_string), media: *media });
        }
    }
    t.add_starter();
}

impl StashApp {
    pub fn open_rules(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.vault.close_overlays();
        let probe = Field::new(cx.focus_handle());
        let draft = None;
        self.vault.rules = Some(RulesUi { probe, example: None, draft });
        self.page_at = Instant::now();
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// The folder a rule draft has picked, set by the New folder dialog opened from it.
    pub fn rule_draft_folder(&mut self, name: &str) {
        if let Some(d) = self.vault.rules.as_mut().and_then(|r| r.draft.as_mut()) {
            d.folder = Some(name.to_string());
        }
    }

    /// The folders a new stash starts with, each with its rule. `add_starter` skips a folder that is
    /// there, so one that lost its rule gets it back here first.
    pub fn add_starter_folders(&mut self, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        if let Err(e) = core.engine.edit_folders(|t| Ok(add_starter(t))) {
            self.say(e, true);
        }
        self.refresh_vault(cx);
    }

    fn draft_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.vault.rules.as_mut().and_then(|r| r.draft.as_mut()) else { return };
        match d.other.key(e) {
            Key::Ignored => return,
            _ => {
                let typed = d.other.text.trim();
                d.site = (!typed.is_empty()).then(|| typed.to_string());
                d.set[1] = d.site.is_some();
                d.error = None;
            }
        }
        cx.notify();
    }

    fn probe_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = &mut self.vault.rules else { return };
        if r.probe.key(e) != Key::Ignored {
            r.example = None;
            cx.notify();
        }
    }

    fn save_rule(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.vault.rules.as_ref().and_then(|r| r.draft.as_ref()).filter(|d| d.ready()) else { return };
        let (old, media, site, folder) = (d.id, d.media, d.site.clone(), d.folder.clone().unwrap_or_default());
        let Ok(core) = self.core.clone() else { return };
        let result = self.ensure_folder(&folder).and_then(|id| {
            core.engine.edit_folders(|t| {
                // A rule moved to another folder leaves the first one.
                if let Some(old) = old.filter(|&o| o != id) {
                    t.set_rule(old, &RuleChoice::None)?;
                }
                t.set_rule(id, &RuleChoice::Set { site, media })
            })
        });
        let Some(r) = &mut self.vault.rules else { return };
        match result {
            Ok(()) => {
                r.draft = None;
                self.say("Rule saved. It applies to new downloads.", false);
            }
            Err(e) => {
                if let Some(d) = &mut r.draft {
                    d.error = Some(e);
                }
            }
        }
        self.refresh_vault(cx);
    }

    fn remove_rule(&mut self, id: u64, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        match core.engine.edit_folders(|t| t.set_rule(id, &RuleChoice::None)) {
            Ok(()) => {
                if let Some(r) = &mut self.vault.rules {
                    r.draft = None;
                }
                self.say("Rule removed", false);
            }
            Err(e) => self.say(e, true),
        }
        self.refresh_vault(cx);
    }

    /// Where the typed link, or the chip picked, would be saved: the words, and the rule that decides.
    fn tried(&self) -> Option<(String, Option<u64>)> {
        let (r, core) = (self.vault.rules.as_ref()?, self.core.as_ref().ok()?);
        let (url, media) = match r.example {
            Some(i) => (EXAMPLES[i].1.to_string(), Some(EXAMPLES[i].2)),
            None => {
                let typed = r.probe.text.trim();
                if typed.is_empty() {
                    return None;
                }
                (core.engine.links(typed).ok().and_then(|l| l.links.into_iter().next()).map_or_else(|| typed.to_string(), |l| l.url), None)
            }
        };
        let place = core.engine.place(&url, media);
        Some(match place.folder {
            Some(f) => (format!("Goes to {f}"), place.rule.and(place.id)),
            None => (format!("No rule, so it goes to {}.", self.base_words()), None),
        })
    }

    /// The base folder as words, below the home folder when it is inside it ("Downloads/Stash").
    fn base_words(&self) -> String {
        let out = self.out_dir().unwrap_or_default();
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        home.and_then(|h| out.strip_prefix(h).ok().map(|p| p.to_path_buf())).unwrap_or(out).display().to_string()
    }

    pub fn page_rules(&mut self, w: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let rows = self.core.as_ref().map(|c| c.engine.rules()).unwrap_or_default();
        let tree = self.core.as_ref().map(|c| c.engine.folders()).unwrap_or_default();
        let tried = self.tried();
        let hit = tried.as_ref().and_then(|t| t.1);
        let Some(r) = &self.vault.rules else { return div() };
        let editing = r.draft.as_ref().map(|d| d.id);

        let head = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(44.))
            .child(round("rules-back", "back", "Back to the Vault", 42.).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.vault.rules = None;
                this.page_at = Instant::now();
                cx.notify();
            })))
            .child(div().text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).child("Rules"));
        let note = if rows.is_empty() { format!("Everything lands in {}. Rules sort it into folders for you.", self.base_words()) } else { "New downloads go by the first rule that fits. The more exact a rule is, the higher it sits.".into() };

        let mut list = div().flex().flex_col().gap(px(8.));
        if rows.is_empty() && editing.is_none() {
            // Only the rules are missing when every folder is there.
            let there = STARTER.iter().all(|(n, _, _)| starter_folder(&tree, n).is_some());
            let names = STARTER.iter().enumerate().map(|(i, (name, _, _))| {
                div().h(px(32.)).px(px(12.)).flex().items_center().gap(px(8.)).rounded(px(16.)).bg(rgb(0x262626)).text_size(px(13.)).child(swatch(Some(&format!("poster-{}", i % 6)), name, 16.)).child(*name)
            });
            list = list.child(
                div()
                    .p(px(18.))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(14.))
                    .rounded(px(18.))
                    .bg(rgb(CARD))
                    .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(if there { "Your folders have no rules" } else { "Start with a folder for each" }))
                    .child(div().flex().flex_wrap().gap(px(6.)).children(names))
                    .child(
                        div()
                            .id("rules-starter")
                            .role(gpui::Role::Button)
                            .h(px(42.))
                            .px(px(20.))
                            .flex()
                            .items_center()
                            .rounded(px(21.))
                            .bg(rgb(TEXT))
                            .text_color(rgb(INK))
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .child(if there { "Add default rules" } else { "Add these folders" })
                            .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| this.add_starter_folders(cx))),
                    ),
            );
        }
        for row in &rows {
            if editing == Some(Some(row.id)) {
                list = list.child(self.builder(window, cx));
                continue;
            }
            let colour = tree.folders.iter().find(|f| f.id == row.id).and_then(|f| f.colour.as_deref());
            let words = div().flex().flex_wrap().items_center().gap_x(px(5.)).text_size(px(15.)).font_weight(FontWeight::MEDIUM).children(parts(row).into_iter().map(|(s, token)| {
                // The full stop sits against the folder's name.
                let close = s == "." || s.starts_with(',');
                div()
                    .when(close, |d| d.ml(px(-5.)))
                    .when(token, |d| d.text_color(rgb(TEXT)).font_weight(FontWeight::SEMIBOLD))
                    .when(!token, |d| d.text_color(rgb(T2)))
                    .child(s)
            }));
            let edit = row.clone();
            list = list.child(
                div()
                    .id(("rule", row.id as usize))
                    .role(gpui::Role::Button)
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .px(px(16.))
                    .py(px(14.))
                    .rounded(px(18.))
                    .bg(rgb(if hit == Some(row.id) { 0x1c3531 } else { CARD }))
                    .cursor_pointer()
                    .when(hit != Some(row.id), |d| d.hover(|s| s.bg(rgb(0x212121))))
                    .child(swatch(colour, row.folder.rsplit('/').next().unwrap_or_default(), 26.))
                    .child(div().flex_1().min_w_0().child(words).children(row.conflict.clone().map(|c| div().mt(px(4.)).text_size(px(13.)).text_color(rgb(T3)).child(c))))
                    .child(icon("back", 16., T3).with_transformation(gpui::Transformation::rotate(gpui::percentage(0.5))))
                    .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(r) = &mut this.vault.rules {
                            r.draft = Some(Draft::of(&edit, Field::new(cx.focus_handle())));
                        }
                        cx.notify();
                    })),
            );
        }
        if !rows.is_empty() {
            list = list.child(div().px(px(16.)).py(px(6.)).text_size(px(14.)).text_color(rgb(T2)).child(format!("Everything else goes to {}", self.base_words())));
        }
        if editing == Some(None) {
            list = list.child(self.builder(window, cx));
        } else {
            list = list.child(
                div()
                    .id("rule-new")
                    .role(gpui::Role::Button)
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .px(px(16.))
                    .py(px(14.))
                    .rounded(px(18.))
                    .border_1()
                    .border_color(rgba_a(0xffffff, 0.12))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x161616)))
                    .child(icon("plus", 18., T3))
                    .child(div().font_weight(FontWeight::MEDIUM).text_size(px(15.)).child("New rule"))
                    .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(r) = &mut this.vault.rules {
                            r.draft = Some(Draft::new(Field::new(cx.focus_handle())));
                        }
                        cx.notify();
                    })),
            );
        }

        let Some(r) = &self.vault.rules else { return div() };
        let focused = r.probe.focus.is_focused(window);
        let typing = div()
            .id("rules-probe")
            .track_focus(&r.probe.focus)
            .on_key_down(cx.listener(Self::probe_key))
            .mt(px(10.))
            .h(px(52.))
            .px(px(20.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(26.))
            .bg(rgb(CARD))
            .border_1()
            .border_color(if focused { rgba_a(ACCENT, 0.33) } else { rgba_a(ACCENT, 0.) })
            .child(div().flex_1().min_w_0().flex().items_center().cursor_text().child(r.probe.view(focused, "Paste a link", |d| d.text_size(px(15.)), |d| d.text_size(px(15.)).text_color(rgb(T3)), rgb(TEXT))))
            .children(tried.map(|t| div().flex_none().text_color(rgb(ACCENT)).font_weight(FontWeight::MEDIUM).text_size(px(15.)).child(t.0)));
        let examples = div().flex().flex_wrap().gap(px(8.)).mt(px(10.)).children(EXAMPLES.iter().enumerate().map(|(i, (label, _, _))| {
            div()
                .id(("example", i))
                .role(gpui::Role::Button)
                .h(px(36.))
                .px(px(14.))
                .flex()
                .items_center()
                .rounded(px(18.))
                .bg(rgb(0x262626))
                .text_size(px(13.5))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(0x303030)))
                .child(*label)
                .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(r) = &mut this.vault.rules {
                        r.example = Some(i);
                        r.probe.set("");
                    }
                    cx.notify();
                }))
        }));

        let column = div()
            .w(px(620f32.min(w - RAIL - 40.)))
            .mx_auto()
            .flex_none()
            .pt(px(22.))
            .pb(px(40.))
            .child(head)
            .child(div().mt(px(10.)).mb(px(16.)).text_size(px(15.)).text_color(rgb(T2)).child(note))
            .child(list)
            .child(div().mt(px(28.)).text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child("Where would this go?"))
            .child(typing)
            .child(examples);
        div().size_full().pl(px(RAIL)).child(div().id("rules-scroll").size_full().overflow_y_scroll().flex().flex_col().child(column))
    }

    /// The sentence with its blanks, the choices of the blank picked, and the buttons.
    fn builder(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut folders: Vec<String> = self.vault.root.folders.iter().map(|f| f.path.clone()).collect();
        let tree = self.core.as_ref().map(|c| c.engine.folders()).unwrap_or_default();
        for p in tree.folders.iter().filter_map(|f| tree.path(f.id)) {
            if !folders.iter().any(|x| x.eq_ignore_ascii_case(&p)) {
                folders.push(p);
            }
        }
        let Some(d) = self.vault.rules.as_ref().and_then(|r| r.draft.as_ref()) else { return div().id("builder") };
        let error = d.error.clone();
        let blank = |i: u8, label: &str, text: String, set: bool| {
            div()
                .id(("blank", i as usize))
                .role(gpui::Role::Button)
                .aria_label(format!("{label}, {text}"))
                .px(px(10.))
                .py(px(3.))
                .rounded(px(11.))
                .bg(rgb(if set { 0x2b2b2b } else { 0x232323 }))
                .border_1()
                .border_color(if d.active == i { rgb(TEXT) } else if set { rgba_a(0, 0.) } else { rgb(0x555555) })
                .when(!set && d.active != i, |x| x.border_dashed())
                .text_color(rgb(if set || d.active == i { TEXT } else { 0x9a9a9a }))
                .cursor_pointer()
                .child(text)
        };
        let pick = |i: u8, label: &str, text: String, set: bool, cx: &mut Context<Self>| {
            blank(i, label, text, set).on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(d) = this.vault.rules.as_mut().and_then(|r| r.draft.as_mut()) {
                    d.active = i;
                }
                cx.notify();
            }))
        };
        let media = if d.set[0] { media_words(d.media).to_string() } else { "anything".into() };
        let site = d.site.clone().unwrap_or_else(|| "any site".into());
        let folder = d.folder.clone().unwrap_or_else(|| "a folder".into());
        let sentence = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(7.))
            .gap_y(px(10.))
            .text_size(px(19.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(T2))
            .child("If it's")
            .child(pick(0, "Type", media, d.set[0], cx))
            .child("from")
            .child(div().flex().items_center().child(pick(1, "Site", site.clone(), d.set[1], cx)).child(","))
            .child("save it to")
            .child(div().flex().items_center().child(pick(2, "Folder", folder, d.folder.is_some(), cx)).child("."));
        let option = |id: SharedId, label: String, on: bool| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .h(px(34.))
                .px(px(13.))
                .flex()
                .items_center()
                .rounded(px(15.))
                .bg(rgb(if on { TEXT } else { 0x242424 }))
                .text_color(rgb(if on { 0x111111 } else { TEXT }))
                .text_size(px(13.))
                .cursor_pointer()
                .child(label)
        };
        let mut options: Vec<AnyElement> = Vec::new();
        match d.active {
            0 => {
                for (i, m) in std::iter::once(None).chain(MediaType::ALL.into_iter().map(Some)).enumerate() {
                    let on = d.set[0] && d.media == m;
                    options.push(option(SharedId::from(format!("o-type-{i}")), media_words(m).into(), on).on_tap(fill(cx, move |d| (d.media, d.set[0]) = (m, true))).into_any_element());
                }
            }
            1 => {
                for (i, s) in std::iter::once(None).chain(SITES.into_iter().map(Some)).enumerate() {
                    let on = d.set[1] && d.site.as_deref() == s;
                    let set = fill(cx, move |d| {
                        d.other.set("");
                        (d.site, d.set[1]) = (s.map(str::to_string), true);
                    });
                    options.push(option(SharedId::from(format!("o-site-{i}")), s.unwrap_or("any site").into(), on).on_tap(set).into_any_element());
                }
                let focused = d.other.focus.is_focused(window);
                options.push(
                    div()
                        .id("o-site-other")
                        .track_focus(&d.other.focus)
                        .on_key_down(cx.listener(Self::draft_key))
                        .h(px(34.))
                        .w(px(180.))
                        .px(px(13.))
                        .flex()
                        .items_center()
                        .rounded(px(15.))
                        .bg(rgb(0x0e0e0e))
                        .border_1()
                        .border_color(rgb(if focused { 0x555555 } else { 0x333333 }))
                        .cursor_text()
                        .child(d.other.view(focused, "another site", |x| x.text_size(px(13.)), |x| x.text_size(px(13.)).text_color(rgb(T3)), rgb(TEXT)))
                        .into_any_element(),
                );
            }
            _ => {
                for (i, f) in folders.iter().enumerate() {
                    let on = d.folder.as_deref() == Some(f.as_str());
                    let name = f.clone();
                    options.push(option(SharedId::from(format!("o-folder-{i}")), f.clone(), on).on_tap(fill(cx, move |d| d.folder = Some(name.clone()))).into_any_element());
                }
                options.push(
                    option(SharedId::from("o-folder-new"), "+ New folder".into(), false)
                        .on_tap(cx.listener(|this, _: &ClickEvent, window, cx| this.open_folder_dialog(None, window, cx)))
                        .into_any_element(),
                );
            }
        }
        // One folder holds one rule: say what would be lost.
        let replaced = d.folder.as_deref().and_then(|f| {
            let id = tree.folders.iter().find(|x| tree.path(x.id).is_some_and(|p| p.eq_ignore_ascii_case(f)))?;
            (id.rule.is_some() && d.id != Some(id.id)).then(|| format!("{f} has a rule already. This one takes its place."))
        });
        let ready = d.ready();
        let id = d.id;
        let button = |bid: &'static str, label: &str, bg: u32, c: u32| {
            div().id(bid).role(gpui::Role::Button).h(px(38.)).px(px(18.)).flex().items_center().rounded(px(19.)).bg(rgb(bg)).text_color(rgb(c)).text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).cursor_pointer().child(label.to_string())
        };
        let buttons = div()
            .flex()
            .gap(px(8.))
            .child(button("rule-save", if id.is_some() { "Save" } else { "Add rule" }, TEXT, INK).when(!ready, |b| b.opacity(0.35)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| this.save_rule(cx))))
            .child(button("rule-cancel", "Cancel", 0x242424, TEXT).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(r) = &mut this.vault.rules {
                    r.draft = None;
                }
                cx.notify();
            })))
            .children(id.map(|id| button("rule-remove", "Remove rule", 0x242424, RED_SOFT).on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.remove_rule(id, cx)))));
        div()
            .id("builder")
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(16.))
            .rounded(px(18.))
            .bg(rgb(CARD))
            .child(sentence)
            .child(div().flex().flex_wrap().gap(px(6.)).children(options))
            .children(replaced.map(|t| div().text_size(px(12.5)).text_color(rgb(T2)).child(t)))
            .children(error.map(|e| div().text_size(px(12.5)).text_color(rgb(RED_SOFT)).child(e)))
            .child(buttons)
    }
}

/// Picking a choice fills its blank and moves on to the next one still empty.
fn fill(cx: &mut Context<StashApp>, set: impl Fn(&mut Draft) + 'static) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |this, _: &ClickEvent, _, cx| {
        if let Some(d) = this.vault.rules.as_mut().and_then(|r| r.draft.as_mut()) {
            set(d);
            d.error = None;
            d.active = if !d.set[0] { 0 } else if !d.set[1] { 1 } else if d.folder.is_none() { 2 } else { d.active };
        }
        cx.notify();
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use stash_engine::rules::Origin;

    #[test]
    fn default_rules_come_back_to_the_folders_that_lost_them() {
        let mut t = Tree::default();
        add_starter(&mut t);
        let first = t.rules();
        for id in t.folders.iter().map(|f| f.id).collect::<Vec<_>>() {
            t.set_rule(id, &RuleChoice::None).unwrap();
        }
        assert!(t.rules().is_empty());
        add_starter(&mut t);
        assert_eq!((t.folders.len(), t.rules()), (STARTER.len(), first));
    }

    #[test]
    fn a_rule_reads_as_a_sentence() {
        let row = RuleRow { id: 1, folder: "YouTube".into(), host: Some("youtube.com".into()), media: Some(MediaType::Video), origin: Origin::Explicit, conflict: None };
        let text: Vec<String> = parts(&row).into_iter().map(|p| p.0).collect();
        assert_eq!(text.join(" ").replace(" ,", ",").replace(" .", "."), "If it's video from youtube.com, save it to YouTube.");
        let site = RuleRow { media: None, ..row };
        let text: Vec<String> = parts(&site).into_iter().map(|p| p.0).collect();
        assert_eq!(text.join(" ").replace(" ,", ",").replace(" .", "."), "If it's from youtube.com, save it to YouTube.");
    }
}
