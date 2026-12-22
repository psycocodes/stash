//! What opens over the Vault: the right-click menu, the sort menu, the Rule and folder dialogs,
//! search, and removing a folder with its Undo.

use crate::grow::Grow;
use crate::field::{Field, Key};
use crate::theme::*;
use crate::ui::{StashApp, Tab, icon, round, short};
use crate::vault_ui::{SETS, SET_NAMES, SIDE, SORTS, SharedId, TINTS, TOP, colours, media_look, name_hash, rule_sentence, type_word};
use stash_engine::rules::{Inferred, MediaType, Origin, Rule, RuleChoice, Tree, infer};
use stash_engine::vault::FolderEntry;
use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, KeyDownEvent, MouseButton, Pixels, Point, Stateful, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px,
};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// The dialog's background.
const BOX: u32 = 0x151515;
const SITES: [&str; 6] = ["youtube.com", "x.com", "instagram.com", "reddit.com", "tiktok.com", "soundcloud.com"];
const SEARCH_CHIPS: [&str; 6] = ["All", "Folders", "Video", "Audio", "Photo", "GIF"];

#[derive(Default)]
pub struct Over {
    pub menu: Option<Menu>,
    /// The sort menu: its right edge, and when it opened.
    pub sort: Option<(f32, Instant)>,
    pub dialog: Option<Dialog>,
    pub search: Option<Search>,
    /// The folder just removed, while its "Undo" is on screen. Not an overlay, so `clear` keeps it.
    pub removed: Option<Removed>,
}

impl Over {
    /// Whether a menu, sort menu or search sits over the page.
    pub fn has_overlay(&self) -> bool {
        self.menu.is_some() || self.sort.is_some() || self.search.is_some()
    }

    pub fn clear(&mut self) {
        self.menu = None;
        self.sort = None;
        self.dialog = None;
        self.search = None;
    }

    pub fn menu_on(&self, path: &str) -> bool {
        self.menu.as_ref().is_some_and(|m| m.folder && m.path == path)
    }
}

pub struct Menu {
    folder: bool,
    path: String,
    name: String,
    rule: Option<Rule>,
    at: Point<Pixels>,
    opened: Instant,
}

#[derive(Clone)]
pub enum Sheet {
    /// `kind`: 0 from a site, 1 by type, 2 no rule.
    Rule { id: u64, name: String, kind: u8, site: String, media: Option<MediaType> },
    /// New folder, or `edit`: the folder's id and path. `mode`: 0 random, 1 from a file, 2 pick.
    Folder { edit: Option<(u64, String)>, mode: u8, colour: String },
}

pub struct Dialog {
    pub sheet: Sheet,
    opened: Instant,
    closing: Option<Instant>,
    field: Option<Field>,
    error: Option<String>,
    grow: Grow,
}

pub struct Search {
    field: Field,
    chip: &'static str,
    items: Option<Vec<Found>>,
    opened: Instant,
}

#[derive(Clone)]
pub struct Found {
    name: String,
    path: String,
    folder: bool,
    count: usize,
    /// The folders it sits in, "Vault / YouTube".
    chain: String,
    ext: String,
    media: Option<MediaType>,
    colour: Option<String>,
}

pub struct Removed {
    dir: PathBuf,
    moved: Vec<(PathBuf, PathBuf)>,
    /// The toast that offers the Undo.
    pub at: Instant,
}

/// Is this a result for the words typed under the chip picked?
fn hit(f: &Found, chip: &str, query: &str) -> bool {
    let kind = match chip {
        "All" => true,
        "Folders" => f.folder,
        _ => !f.folder && type_word(f.media) == chip,
    };
    kind && (!query.is_empty() || chip != "All") && f.name.to_lowercase().contains(query)
}

/// Everything below the base folder, a few levels deep, listed once when the search opens.
fn walk(base: &Path, tree: &Tree) -> Vec<Found> {
    let mut out = Vec::new();
    let mut todo = vec![(String::new(), "Vault".to_string(), 0)];
    while let Some((rel, chain, depth)) = todo.pop() {
        let Ok(l) = stash_engine::vault::list(base, &rel, tree) else { continue };
        for f in l.folders {
            if depth < 3 && out.len() < 400 {
                todo.push((f.path.clone(), format!("{chain} / {}", f.name), depth + 1));
            }
            out.push(Found { name: f.name, path: f.path, folder: true, count: f.items, chain: chain.clone(), ext: String::new(), media: None, colour: f.colour });
        }
        for f in l.files {
            out.push(Found { name: f.name, path: f.path, folder: false, count: 0, chain: chain.clone(), ext: f.ext, media: f.media, colour: None });
        }
    }
    out
}

/// A name in `parent` that nothing has yet: `name`, then `name (1)`, with the extension kept.
fn free_name(parent: &Path, name: &std::ffi::OsStr) -> PathBuf {
    let taken = |p: &Path| p.symlink_metadata().is_ok();
    let first = parent.join(name);
    if !taken(&first) {
        return first;
    }
    let (stem, ext) = match Path::new(name).extension() {
        Some(e) => (Path::new(name).file_stem().unwrap_or(name).to_string_lossy().into_owned(), format!(".{}", e.to_string_lossy())),
        None => (name.to_string_lossy().into_owned(), String::new()),
    };
    (1..).map(|n| parent.join(format!("{stem} ({n}){ext}"))).find(|p| !taken(p)).unwrap()
}

/// Move everything in `dir` up one level and delete the empty `dir`. Nothing is written over; if any
/// step fails, what had moved goes back.
fn lift_out(dir: &Path) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let parent = dir.parent().ok_or("That folder has nowhere to move to")?;
    let fail = |e: std::io::Error| format!("The folder could not be removed: {e}");
    let entries = std::fs::read_dir(dir).and_then(|d| d.collect::<Result<Vec<_>, _>>()).map_err(fail)?;
    if entries.iter().any(|e| e.file_name().to_string_lossy().starts_with(".dlpart")) {
        return Err("stash is still saving into this folder.".into());
    }
    let mut moved = Vec::new();
    for e in entries {
        let to = free_name(parent, &e.file_name());
        if let Err(err) = std::fs::rename(e.path(), &to) {
            let _ = put_back(dir, &moved);
            return Err(fail(err));
        }
        moved.push((e.path(), to));
    }
    if let Err(err) = std::fs::remove_dir(dir) {
        let _ = put_back(dir, &moved);
        return Err(fail(err));
    }
    Ok(moved)
}

/// The reverse of [`lift_out`]. What has a new namesake since stays where it is.
fn put_back(dir: &Path, moved: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("The folder could not be made again: {e}"))?;
    let mut left = 0;
    for (from, to) in moved.iter().rev() {
        if from.symlink_metadata().is_ok() || std::fs::rename(to, from).is_err() {
            left += 1;
        }
    }
    match left {
        0 => Ok(()),
        n => Err(format!("{n} of the files could not be moved back.")),
    }
}

/// A colour for a new folder: any set but Tinted.
fn any_colour() -> String {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos() as usize / 1000).unwrap_or(0);
    format!("{}-{}", SET_NAMES[n % 4], n / 4 % 6)
}

/// A dialog in the middle of the window: the veil fades in over 220 ms, the box rises 16 px over
/// 380 ms, and both go the same way back over 200 and 260 ms.
#[allow(clippy::too_many_arguments)]
pub fn dialog(w: f32, h: f32, opened: Instant, closing: Option<Instant>, still: bool, window: &mut Window, grow: &mut Grow, head: Div, body: Div, foot: Option<Div>) -> (Stateful<Div>, Stateful<Div>) {
    let (veil, k) = match closing {
        _ if still => (1., 1.),
        Some(at) => {
            let t = at.elapsed().as_secs_f32();
            (1. - (t / 0.2).min(1.), 1. - leave((t / 0.26).min(1.)))
        }
        None => {
            let t = opened.elapsed().as_secs_f32();
            (ease_in((t / 0.22).min(1.)), ease_in((t / 0.38).min(1.)))
        }
    };
    if !still && (closing.is_some() || opened.elapsed().as_secs_f32() < 0.4) {
        window.request_animation_frame();
    }
    // As tall as what is in it. Only a body too tall for the window scrolls; head and foot stay.
    let content = div()
        .flex()
        .flex_col()
        .max_h(px(h * 0.92 - 2.))
        .px(px(18.))
        .pt(px(16.))
        .pb(px(20.))
        .child(head.flex_none())
        .child(div().id("dialog-scroll").min_h_0().overflow_y_scroll().child(body))
        .children(foot.map(|f| f.flex_none()));
    let panel = grow
        .wrap(div(), 2., content, still, window)
        .id("dialog")
        .w(px(460f32.min(w - 40.)))
        .relative()
        .top(px(16. * (1. - k)))
        .opacity(k)
        .rounded(px(26.))
        .bg(rgb(BOX))
        .border_1()
        .border_color(rgba_a(0xffffff, 0.08))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    let veil = div().id("veil").absolute().top_0().left_0().size_full().occlude().bg(rgba_a(0, 0.6 * veil)).flex().items_center().justify_center();
    (veil, panel)
}

fn chip(id: impl Into<gpui::ElementId>, label: &str, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .h(px(30.))
        .px(px(12.))
        .rounded(px(15.))
        .bg(rgb(if on { TEXT } else { 0x202020 }))
        .text_color(rgb(if on { 0x111111 } else { TEXT }))
        .text_size(px(12.5))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(label.to_string())
}

fn field_label(s: &str) -> Div {
    div().mt(px(16.)).mb(px(7.)).font_family(MONO).text_size(px(9.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(T3)).child(s.to_string())
}

fn sentence(text: &str, on: bool, small: Option<&str>) -> Div {
    div()
        .flex()
        .gap(px(10.))
        .items_center()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(12.))
        .bg(rgb(0x0e0e0e))
        .border_1()
        .border_color(rgb(0x232323))
        .child(div().size(px(26.)).flex_none().rounded(px(8.)).bg(rgba_a(0xffffff, 0.07)).flex().items_center().justify_center().opacity(if on { 1. } else { 0.35 }).child(icon("auto", 12., TEXT)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.5))
                .text_color(rgb(T2))
                .child(text.to_string())
                .children(small.map(|s| div().mt(px(2.)).text_size(px(10.5)).text_color(rgb(T3)).child(s.to_string()))),
        )
}

fn swatch(id: impl Into<gpui::ElementId>, pal: [u32; 5], on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .size(px(28.))
        .flex_none()
        .rounded(px(14.))
        .bg(linear_gradient(135., linear_color_stop(rgb(pal[1]), 0.), linear_color_stop(rgb(pal[2]), 0.7)))
        .when(on, |d| d.shadow(vec![drop_shadow(rgb(BOX), 0., 0., 2.), drop_shadow(rgb(TEXT), 0., 0., 3.5)]))
        .cursor_pointer()
}

/// The text field of a dialog or of search.
fn input(f: &Field, placeholder: &str, window: &Window) -> Div {
    let focused = f.focus.is_focused(window);
    div().flex_1().min_w_0().flex().items_center().cursor_text().child(f.view(focused, placeholder, |d| d.text_size(px(15.)).font_weight(FontWeight::MEDIUM), |d| d.text_size(px(15.)).text_color(rgb(T3)), rgb(TEXT)))
}

impl StashApp {
    /// The `vault.json` folder for a directory, made (with its parents) when it has none yet, so a
    /// folder made outside the app can still get a rule or a colour.
    pub fn ensure_folder(&mut self, rel: &str) -> Result<u64, String> {
        let Ok(core) = &self.core else { return Err("No engine".into()) };
        core.engine.edit_folders(|t| {
            let mut parent = None;
            let mut path = String::new();
            for part in rel.split('/').filter(|p| !p.is_empty()) {
                path = if path.is_empty() { part.to_string() } else { format!("{path}/{part}") };
                let found = t.folders.iter().find(|f| t.path(f.id).is_some_and(|p| p.eq_ignore_ascii_case(&path))).map(|f| f.id);
                parent = Some(match found {
                    Some(id) => id,
                    None => t.create(parent, part, &RuleChoice::Auto, None)?,
                });
            }
            parent.ok_or_else(|| "That is the Vault itself".to_string())
        })
    }

    pub fn open_folder_menu(&mut self, f: &FolderEntry, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.vault.press = Some((f.path.clone(), Instant::now()));
        self.vault.over.menu = Some(Menu { folder: true, path: f.path.clone(), name: f.name.clone(), rule: f.rule.clone(), at, opened: Instant::now() });
        cx.notify();
    }

    pub fn open_file_menu(&mut self, path: String, name: String, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.vault.over.menu = Some(Menu { folder: false, path, name, rule: None, at, opened: Instant::now() });
        cx.notify();
    }

    pub fn open_sort_menu(&mut self, right: f32, cx: &mut Context<Self>) {
        self.vault.over.sort = Some((right, Instant::now()));
        cx.notify();
    }

    fn open_dialog(&mut self, sheet: Sheet, text: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.vault.over.clear();
        self.vault.press = None;
        let field = text.map(|t| {
            let mut f = Field::new(cx.focus_handle());
            f.set(t);
            f.focus.focus(window, cx);
            f
        });
        self.vault.over.dialog = Some(Dialog { sheet, opened: Instant::now(), closing: None, field, error: None, grow: Grow::default() });
        cx.notify();
    }

    /// New folder (`None`), or Edit folder for the one at `rel`.
    pub fn open_folder_dialog(&mut self, rel: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rel) = rel else {
            return self.open_dialog(Sheet::Folder { edit: None, mode: 0, colour: any_colour() }, Some(String::new()), window, cx);
        };
        match self.ensure_folder(&rel) {
            Ok(id) => {
                let name = rel.rsplit('/').next().unwrap_or(&rel).to_string();
                let colour = self.core.as_ref().ok().and_then(|c| c.engine.folders().get(id).and_then(|f| f.colour.clone())).unwrap_or_else(|| format!("poster-{}", name_hash(&name) % 6));
                self.open_dialog(Sheet::Folder { edit: Some((id, rel)), mode: 2, colour }, Some(name), window, cx);
            }
            Err(e) => self.say(e, true),
        }
    }

    fn open_rule_dialog(&mut self, rel: &str, rule: Option<Rule>, window: &mut Window, cx: &mut Context<Self>) {
        match self.ensure_folder(rel) {
            Ok(id) => {
                let (kind, site, media) = match rule {
                    Some(Rule { host: Some(h), .. }) => (0, h, None),
                    Some(Rule { media: Some(m), .. }) => (1, String::new(), Some(m)),
                    _ => (0, String::new(), None),
                };
                let name = rel.rsplit('/').next().unwrap_or(rel).to_string();
                let text = (kind == 0).then(|| site.clone());
                self.open_dialog(Sheet::Rule { id, name, kind, site, media }, text, window, cx);
            }
            Err(e) => self.say(e, true),
        }
    }

    fn close_dialog(&mut self, cx: &mut Context<Self>) {
        if self.reduce_motion() {
            self.vault.over.dialog = None;
        } else if let Some(d) = &mut self.vault.over.dialog {
            d.closing.get_or_insert_with(Instant::now);
        }
        cx.notify();
    }

    /// Escape shuts whatever lies over the page: a dialog first, then a menu or the search.
    pub fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.home.picker.is_some() {
            // The focus goes back to its column, not to the window.
            return self.close_picker(window, cx);
        } else if self.home.part_open {
            return self.close_part(window, cx);
        } else if self.settings_ui.ask.is_some() {
            self.close_ask(cx);
        } else if self.vault.over.dialog.is_some() {
            self.close_dialog(cx);
        } else if self.vault.over.has_overlay() || self.queue.menu.is_some() {
            self.vault.close_overlays();
            self.queue.menu = None;
        } else {
            return;
        }
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn dialog_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.vault.over.dialog.as_mut().and_then(|d| d.field.as_mut()) else { return };
        match f.key(e) {
            Key::Submit => self.save_dialog(cx),
            Key::Escape => self.close_dialog(cx),
            Key::Ignored => {}
            _ => cx.notify(),
        }
    }

    fn save_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.vault.over.dialog.as_ref().filter(|d| d.closing.is_none()) else { return };
        let (sheet, text) = (d.sheet.clone(), d.field.as_ref().map(|f| f.text.trim().to_string()).unwrap_or_default());
        let Ok(core) = self.core.clone() else { return };
        let result: Result<String, String> = match sheet {
            Sheet::Rule { id, kind, site, media, .. } => {
                let site = if kind != 0 { String::new() } else if text.is_empty() { site } else { text };
                let choice = match kind {
                    0 if !site.is_empty() => RuleChoice::Set { site: Some(site), media: None },
                    1 if media.is_some() => RuleChoice::Set { site: None, media },
                    _ => RuleChoice::None,
                };
                core.engine.edit_folders(|t| t.set_rule(id, &choice)).map(|_| "Rule saved".into())
            }
            Sheet::Folder { edit: None, colour, .. } => {
                let name = if text.is_empty() { "New folder".to_string() } else { text };
                // From the Rules page a new folder goes at the top, and becomes the sentence's folder.
                let rel = if self.vault.rules.is_some() { String::new() } else { self.vault.rel.clone() };
                let parent = if rel.is_empty() { Ok(None) } else { self.ensure_folder(&rel).map(Some) };
                parent.and_then(|p| core.engine.edit_folders(|t| t.create(p, &name, &RuleChoice::Auto, Some(colour)))).map(|_| {
                    self.rule_draft_folder(&name);
                    format!("Made “{name}”")
                })
            }
            Sheet::Folder { edit: Some((id, path)), colour, .. } => self.rename_and_colour(id, &path, &text, colour),
        };
        match result {
            Ok(m) => {
                self.close_dialog(cx);
                self.say(m, false);
            }
            Err(e) => {
                if let Some(d) = &mut self.vault.over.dialog {
                    d.error = Some(e);
                }
            }
        }
        self.refresh_vault(cx);
    }

    /// A rename moves the directory too.
    fn rename_and_colour(&mut self, id: u64, path: &str, name: &str, colour: String) -> Result<String, String> {
        let (Ok(core), Some(base)) = (self.core.clone(), self.out_dir()) else { return Err("No engine".into()) };
        let (parent, old_name) = path.rsplit_once('/').map_or((None, path), |(p, n)| (Some(p), n));
        core.engine.edit_folders(|t| t.set_colour(id, Some(colour)))?;
        if name == old_name || name.is_empty() {
            return Ok("Saved".into());
        }
        let new_path = parent.map_or_else(|| name.to_string(), |p| format!("{p}/{name}"));
        core.engine.edit_folders(|t| t.rename(id, name))?;
        let old = base.join(path);
        if old.is_dir() {
            std::fs::rename(&old, base.join(&new_path)).map_err(|e| format!("Renamed in stash, but the folder on disk could not be renamed: {e}"))?;
        }
        if self.vault.rel == path {
            self.vault.rel = new_path;
        }
        Ok(format!("Renamed to “{name}”"))
    }

    fn remove_folder(&mut self, rel: &str, cx: &mut Context<Self>) {
        let (Ok(core), Some(base)) = (self.core.clone(), self.out_dir()) else { return };
        let dir = base.join(rel);
        let result = self.ensure_folder(rel).and_then(|id| {
            core.engine.edit_folders(|t| {
                t.remove(id, true)?;
                lift_out(&dir)
            })
        });
        match result {
            Ok(moved) => {
                let name = rel.rsplit('/').next().unwrap_or(rel);
                self.say(format!("Removed “{name}”. Its files moved up one level."), false);
                let at = self.toast.as_ref().map_or_else(Instant::now, |t| t.2);
                self.vault.over.removed = Some(Removed { dir, moved, at });
            }
            Err(e) => self.say(e, true),
        }
        self.refresh_vault(cx);
    }

    pub fn undo_remove(&mut self, cx: &mut Context<Self>) {
        let (Some(r), Ok(core)) = (self.vault.over.removed.take(), self.core.clone()) else { return };
        let result = put_back(&r.dir, &r.moved).and_then(|_| core.engine.edit_folders(|t| t.restore_last()));
        self.toast = None;
        if let Err(e) = result {
            self.say(e, true);
        }
        self.refresh_vault(cx);
    }

    pub fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Ok(core), Some(base)) = (self.core.clone(), self.out_dir()) else { return };
        self.vault.over.clear();
        let field = Field::new(cx.focus_handle());
        field.focus.focus(window, cx);
        self.vault.over.search = Some(Search { field, chip: "All", items: None, opened: Instant::now() });
        let tree = core.engine.folders();
        cx.spawn(async move |this, cx| {
            let items = cx.background_spawn(async move { walk(&base, &tree) }).await;
            let _ = this.update(cx, |app, cx| {
                if let Some(s) = &mut app.vault.over.search {
                    s.items = Some(items);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn search_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &mut self.vault.over.search else { return };
        match s.field.key(e) {
            Key::Escape => self.vault.over.search = None,
            Key::Ignored => return,
            _ => {}
        }
        cx.notify();
    }

    /// The menus, dialogs and search, above everything else on the Vault.
    pub fn vault_overlay(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        if self.tab != Tab::Vault {
            return None;
        }
        if self.vault.over.dialog.as_ref().is_some_and(|d| d.closing.is_some_and(|at| at.elapsed().as_secs_f32() >= 0.26)) {
            self.vault.over.dialog = None;
        }
        let search = self.vault.over.search.is_some().then(|| self.search_view(window, cx));
        let sort = self.vault.over.sort.map(|(x, at)| self.sort_menu(x, at, window, cx));
        let menu = self.vault.over.menu.is_some().then(|| self.context_menu(w, h, window, cx));
        let dialog = self.vault.over.dialog.is_some().then(|| self.dialog_view(w, h, window, cx));
        let parts: Vec<AnyElement> = [search, sort, menu, dialog].into_iter().flatten().collect();
        (!parts.is_empty()).then(|| div().absolute().top_0().left_0().size_full().children(parts))
    }

    /// A menu's box, faded in over 240 ms, over a veil that closes it.
    pub(crate) fn menu_box(&mut self, x: f32, y: f32, opened: Instant, veil: f32, window: &mut Window, cx: &mut Context<Self>, rows: Vec<AnyElement>) -> AnyElement {
        let k = if self.reduce_motion() { 1. } else { (opened.elapsed().as_secs_f32() / 0.24).min(1.) };
        if k < 1. {
            window.request_animation_frame();
        }
        div()
            .id("menu-veil")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(rgba_a(0, veil * ease_in(k)))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.vault.over.menu = None;
                this.vault.over.sort = None;
                this.vault.press = None;
                this.close_picker(window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .id("menu")
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(200.))
                    .p(px(6.))
                    .rounded(px(18.))
                    .bg(rgb(0x1b1b1b))
                    .border_1()
                    .border_color(rgb(0x2a2a2a))
                    .opacity(ease_in(k))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .children(rows),
            )
            .into_any_element()
    }

    fn context_menu(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(m) = &self.vault.over.menu else { return div().into_any_element() };
        let (folder, path, name, rule, opened) = (m.folder, m.path.clone(), m.name.clone(), m.rule.clone(), m.opened);
        let height = if folder { 260. } else { 60. };
        let x = f32::from(m.at.x).clamp(12., (w - 212.).max(12.));
        let y = f32::from(m.at.y) + 4.;
        let y = if y + height > h - 12. { (y - height - 8.).max(12.) } else { y };
        let item = |id: &'static str, ic: &str, label: &str, sub: Option<String>, c: u32| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .flex()
                .items_center()
                .gap(px(12.))
                .p(px(10.))
                .rounded(px(12.))
                .cursor_pointer()
                .hover(|s| s.bg(rgba_a(0xffffff, 0.05)))
                .child(icon(ic, 16., c))
                .child(div().flex_1().min_w_0().text_size(px(13.5)).text_color(rgb(c)).child(label.to_string()).children(sub.map(|s| div().text_size(px(11.)).text_color(rgb(T3)).child(s))))
        };
        let rows: Vec<AnyElement> = if folder {
            let sub = rule.as_ref().map(|r| if r.host.is_some() { r.label() } else { format!("every {}", r.label()) }).unwrap_or_else(|| "Let it fill itself".into());
            let (p1, p2, p3, p4) = (path.clone(), path.clone(), path.clone(), path);
            let label = if rule.is_some() { "Edit rule" } else { "Add rule" };
            vec![
                item("m-rule", "auto", label, Some(sub), TEXT).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_rule_dialog(&p1, rule.clone(), window, cx))).into_any_element(),
                item("m-rename", "pencil", "Rename", None, TEXT).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_folder_dialog(Some(p2.clone()), window, cx))).into_any_element(),
                item("m-colour", "palette", "Colour", None, TEXT).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_folder_dialog(Some(p3.clone()), window, cx))).into_any_element(),
                div().h(px(1.)).mx(px(8.)).my(px(4.)).bg(rgba_a(0xffffff, 0.07)).into_any_element(),
                item("m-remove", "x", "Remove folder", Some("Its files stay, moved up one level".into()), RED_SOFT)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.vault.over.menu = None;
                        this.vault.press = None;
                        this.remove_folder(&p4, cx);
                    }))
                    .into_any_element(),
            ]
        } else {
            let full = self.out_dir().unwrap_or_default().join(&path);
            let _ = name;
            vec![
                item("m-open", "open", "Open", None, TEXT)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.vault.over.menu = None;
                        this.open_file(&full, cx);
                    }))
                    .into_any_element(),
            ]
        };
        self.menu_box(x, y, opened, 0.53, window, cx, rows)
    }

    fn sort_menu(&mut self, right: f32, opened: Instant, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (sort, first) = self.core.as_ref().map(|c| c.settings.lock().unwrap()).map(|s| (s.vault_sort.min(4), s.folders_first)).unwrap_or((0, true));
        let row = |id: SharedId| div().id(id).role(gpui::Role::Button).flex().items_center().gap(px(12.)).p(px(10.)).rounded(px(12.)).cursor_pointer().text_size(px(13.5)).hover(|s| s.bg(rgba_a(0xffffff, 0.05)));
        let mut rows: Vec<AnyElement> = SORTS
            .iter()
            .enumerate()
            .map(|(i, (label, _))| {
                row(SharedId::from(format!("sort-{i}")))
                    .child(div().flex_1().child(*label))
                    .when(sort as usize == i, |d| d.child(icon("check", 16., TEXT)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.vault.over.sort = None;
                        this.set_settings(|s| s.vault_sort = i as u8, cx);
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        rows.push(div().h(px(1.)).mx(px(8.)).my(px(4.)).bg(rgba_a(0xffffff, 0.07)).into_any_element());
        let knob = div().size(px(14.)).rounded(px(7.)).bg(rgb(if first { 0x111111 } else { 0xd8d8d4 }));
        rows.push(
            row(SharedId::from("sort-first"))
                .child(div().flex_1().child("Folders first"))
                .child(div().w(px(34.)).h(px(20.)).rounded(px(10.)).p(px(3.)).flex().when(first, |d| d.justify_end()).bg(rgb(if first { 0xe8e8e4 } else { 0x333333 })).child(knob))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_settings(|s| s.folders_first = !first, cx);
                    cx.notify();
                }))
                .into_any_element(),
        );
        self.menu_box(right - 200., TOP + 50., opened, 0., window, cx, rows)
    }

    fn search_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(s) = &self.vault.over.search else { return div().into_any_element() };
        let still = self.reduce_motion();
        let k = if still { 1. } else { (s.opened.elapsed().as_secs_f32() / 0.2).min(1.) };
        if k < 1. {
            window.request_animation_frame();
        }
        let query = s.field.text.trim().to_lowercase();
        let chip_on = s.chip;
        let field = div()
            .id("search-field")
            .track_focus(&s.field.focus)
            .on_key_down(cx.listener(Self::search_key))
            .flex_1()
            .min_w_0()
            .h(px(44.))
            .pl(px(14.))
            .pr(px(6.))
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded(px(15.))
            .bg(rgb(0x161616))
            .border_1()
            .border_color(rgba_a(0xffffff, 0.07))
            .child(icon("search", 16., T3))
            .child(input(&s.field, "Search Vault", window))
            .when(!query.is_empty(), |d| {
                d.child(round("search-clear", "x", "Clear", 32.).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    if let Some(s) = &mut this.vault.over.search {
                        s.field.set("");
                        s.field.focus.focus(window, cx);
                    }
                    cx.notify();
                })))
            });
        let chips = div().flex().flex_wrap().gap(px(6.)).mb(px(8.)).children(SEARCH_CHIPS.into_iter().map(|name| {
            chip(SharedId::from(format!("sc-{name}")), name, chip_on == name).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.vault.over.search {
                    s.chip = name;
                }
                cx.notify();
            }))
        }));
        let note = |text: String| div().pt(px(40.)).flex().justify_center().child(crate::vault_ui::line(&text));
        let body = match &s.items {
            None => note("Looking through the Vault…".into()),
            _ if query.is_empty() && chip_on == "All" => note("Search folders and files by name.".into()),
            Some(items) => {
                let found: Vec<Found> = items.iter().filter(|f| hit(f, chip_on, &query)).cloned().collect();
                if found.is_empty() {
                    let typed = s.field.text.trim();
                    note(if typed.is_empty() { "Nothing here.".into() } else { format!("Nothing called “{typed}”.") })
                } else {
                    let count = format!("{} RESULT{}", found.len(), if found.len() == 1 { "" } else { "S" });
                    let rows: Vec<AnyElement> = found.into_iter().take(50).enumerate().map(|(i, f)| self.search_row(i, f, cx)).collect();
                    div().child(div().font_family(MONO).text_size(px(10.)).text_color(rgb(T3)).mb(px(4.)).child(count)).children(rows)
                }
            }
        };
        let cancel = div()
            .id("search-cancel")
            .role(gpui::Role::Button)
            .flex_none()
            .text_size(px(13.5))
            .text_color(rgb(T2))
            .cursor_pointer()
            .child("Cancel")
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.vault.over.search = None;
                cx.notify();
            }));
        div()
            .id("search")
            .absolute()
            .top_0()
            .left(px(crate::queue_ui::RAIL))
            .right_0()
            .bottom_0()
            .occlude()
            .bg(rgb(S1))
            .opacity(ease_out_css(k))
            .overflow_y_scroll()
            .px(px(SIDE))
            .pt(px(TOP))
            .pb(px(32.))
            .child(div().max_w(px(560.)).child(div().flex().items_center().gap(px(10.)).mb(px(14.)).child(field).child(cancel)).child(chips).child(body))
            .into_any_element()
    }

    fn search_row(&mut self, i: usize, f: Found, cx: &mut Context<Self>) -> AnyElement {
        let mark = if f.folder {
            let pal = colours(f.colour.as_deref(), &f.name);
            div().size(px(36.)).flex_none().rounded(px(10.)).bg(linear_gradient(135., linear_color_stop(rgb(pal[1]), 0.), linear_color_stop(rgb(pal[2]), 1.)))
        } else {
            let (glyph, tc) = f.media.map_or(("t-file", T2), media_look);
            div().size(px(36.)).flex_none().flex().items_center().justify_center().child(icon(glyph, 18., tc))
        };
        let kind = if f.folder { format!("{} items", f.count) } else { short(&f.ext.to_uppercase(), 5) };
        let (folder, path) = (f.folder, f.path);
        div()
            .id(("found", i))
            .role(gpui::Role::Button)
            .h(px(56.))
            .flex()
            .items_center()
            .gap(px(14.))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0x161616)))
            .child(mark)
            .child(div().flex_1().min_w_0().child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).truncate().child(f.name)).child(div().text_size(px(11.5)).text_color(rgb(T3)).truncate().child(f.chain)))
            .child(div().font_family(MONO).text_size(px(10.5)).text_color(rgb(T3)).child(kind))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.vault.over.search = None;
                if folder {
                    this.open_folder(path.clone(), cx);
                } else {
                    let full = this.out_dir().unwrap_or_default().join(&path);
                    this.open_file(&full, cx);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    fn dialog_view(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(d) = &self.vault.over.dialog else { return div().into_any_element() };
        let (sheet, opened, closing, error) = (d.sheet.clone(), d.opened, d.closing, d.error.clone());
        let typed = d.field.as_ref().map(|f| f.text.clone()).unwrap_or_default();
        let field = d.field.as_ref().map(|f| {
            div()
                .id("dialog-field")
                .track_focus(&f.focus)
                .on_key_down(cx.listener(Self::dialog_key))
                .h(px(40.))
                .px(px(11.))
                .rounded(px(12.))
                .bg(rgb(0x0e0e0e))
                .border_1()
                .border_color(rgb(if f.focus.is_focused(window) { 0x555555 } else { 0x2a2a2a }))
                .flex()
                .items_center()
                .child(input(f, if matches!(sheet, Sheet::Rule { .. }) { "example.com" } else { "e.g. Reddit, Music, Trip 2026" }, window))
        });
        let (title, done, body) = match sheet {
            Sheet::Rule { name, kind, site, media, .. } => ("Rule", "Done", self.rule_body(name, kind, if typed.is_empty() { site } else { typed }, media, field, cx)),
            Sheet::Folder { edit, mode, colour } => {
                let title = if edit.is_some() { "Edit folder" } else { "New folder" };
                (title, if edit.is_some() { "Save" } else { "Create" }, self.folder_body(edit, mode, colour, typed.trim(), field, cx))
            }
        };
        let head = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .mb(px(14.))
            .child(chip("dialog-cancel", "Cancel", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_dialog(cx))))
            .child(div().flex_1().text_center().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(title))
            .child(chip("dialog-save", done, true).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_dialog(cx))));
        let body = div().child(body).children(error.map(|e| div().mt(px(10.)).text_size(px(12.)).text_color(rgb(RED_SOFT)).child(e)));
        let still = self.reduce_motion();
        let Some(d) = &mut self.vault.over.dialog else { return div().into_any_element() };
        let (veil, panel) = dialog(w, h, opened, closing, still, window, &mut d.grow, head, body, None);
        veil.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_dialog(cx))).child(panel.on_click(|_, _, cx| cx.stop_propagation())).into_any_element()
    }

    fn rule_body(&mut self, name: String, kind: u8, site: String, media: Option<MediaType>, field: Option<Stateful<Div>>, cx: &mut Context<Self>) -> Div {
        let preview = match kind {
            0 if !site.trim().is_empty() => stash_engine::rules::canonical_host(site.trim()).map(|h| Rule { host: Some(h), media: None, origin: Origin::Explicit }),
            1 => media.map(|m| Rule { host: None, media: Some(m), origin: Origin::Explicit }),
            _ => None,
        };
        let seg = div().flex().gap(px(6.)).mb(px(12.)).children(["From a site", "By type", "No rule"].into_iter().enumerate().map(|(i, l)| {
            chip(("seg", i), l, kind == i as u8).flex_1().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if let Some(d) = &mut this.vault.over.dialog {
                    if let Sheet::Rule { kind, .. } = &mut d.sheet {
                        *kind = i as u8;
                    }
                    if i == 0 && d.field.is_none() {
                        let f = Field::new(cx.focus_handle());
                        f.focus.focus(window, cx);
                        d.field = Some(f);
                    }
                }
                cx.notify();
            }))
        }));
        let mut b = div().child(div().mb(px(14.)).text_size(px(12.5)).text_color(rgb(T2)).child(format!("Downloads that match go straight into {name}."))).child(seg);
        if kind == 0 {
            b = b.children(field).child(div().flex().flex_wrap().gap(px(6.)).mt(px(10.)).mb(px(14.)).children(SITES.into_iter().enumerate().map(|(i, s)| {
                chip(("site", i), s, site == s).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(f) = this.vault.over.dialog.as_mut().and_then(|d| d.field.as_mut()) {
                        f.set(s);
                    }
                    cx.notify();
                }))
            })));
        } else if kind == 1 {
            b = b.child(div().flex().flex_wrap().gap(px(6.)).mb(px(14.)).children(MediaType::ALL.into_iter().enumerate().map(|(i, m)| {
                chip(("type", i), type_word(Some(m)), media == Some(m)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(Dialog { sheet: Sheet::Rule { media, .. }, .. }) = &mut this.vault.over.dialog {
                        *media = Some(m);
                    }
                    cx.notify();
                }))
            })));
        }
        let text = match &preview {
            Some(r) => rule_sentence(Some(r), ""),
            None => "No rule. Only what you move here.".into(),
        };
        b.child(sentence(&text, preview.is_some(), None))
    }

    fn folder_body(&mut self, edit: Option<(u64, String)>, mode: u8, colour: String, name: &str, field: Option<Stateful<Div>>, cx: &mut Context<Self>) -> Div {
        let tree = self.core.as_ref().map(|c| c.engine.folders()).unwrap_or_default();
        let stored = edit.as_ref().and_then(|(id, _)| tree.get(*id)).and_then(|f| f.rule.clone());
        let inferred = match infer(name) {
            Inferred::Rule { host, media } => Some(Rule { host, media, origin: Origin::Inferred }),
            _ => None,
        };
        let by_hand = stored.as_ref().is_some_and(|r| r.origin == Origin::Explicit);
        let rule = if edit.is_some() && stored.is_some() { stored } else { inferred };
        let shown = if name.is_empty() { "New folder" } else { name };
        let preview = FolderEntry { name: shown.to_string(), path: String::new(), items: 0, size: 0, id: None, rule: rule.clone(), colour: Some(colour.clone()) };
        let cell = self.folder_face(&preview, 128., BOX);
        let small = match &rule {
            _ if by_hand => "Set by hand. Right click the folder to change it.",
            Some(_) => "Set by the name. Right click the folder later to change it.",
            None => "Name it after a site or a type, or right click the folder later to add one.",
        };
        let pick = |id: SharedId, c: String, pal: [u32; 5], cx: &mut Context<Self>| {
            let on = c == colour;
            swatch(id, pal, on).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_dialog_colour(None, Some(c.clone()), cx)))
        };
        let modes = div().flex().gap(px(6.)).mb(px(12.)).children(["Random", "From a file", "Pick"].into_iter().enumerate().map(|(i, l)| {
            chip(("mode", i), l, mode == i as u8).flex_1().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_dialog_colour(Some(i as u8), (i == 0).then(any_colour), cx)))
        }));
        let colour_body = match mode {
            0 => div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(swatch("sw-random", colours(Some(&colour), name), false))
                .child(div().flex_1().min_w_0().text_size(px(12.5)).text_color(rgb(T2)).child("A random colour from the sets. New folders get one by default."))
                .child(chip("shuffle", "Shuffle", false).flex_none().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_dialog_colour(None, Some(any_colour()), cx)))),
            1 => {
                let mut kinds: Vec<MediaType> = Vec::new();
                for f in self.vault.listing.iter().flat_map(|l| l.files.iter()) {
                    if let Some(m) = f.media.filter(|m| !kinds.contains(m)) {
                        kinds.push(m);
                    }
                }
                if kinds.is_empty() {
                    div().text_size(px(12.5)).text_color(rgb(T3)).child("A new folder is empty, so there is no file to take a colour from yet.")
                } else {
                    div().flex().gap(px(8.)).children(kinds.into_iter().take(4).enumerate().map(|(i, m)| {
                        let c = format!("kind-{}", m.word());
                        let (glyph, tc) = media_look(m);
                        let on = c == colour;
                        div()
                            .id(("kind", i))
                            .role(gpui::Role::Button)
                            .w(px(64.))
                            .h(px(48.))
                            .rounded(px(12.))
                            .bg(rgba_a(tc, 0.13))
                            .border_1()
                            .border_color(rgba_a(TEXT, if on { 1. } else { 0. }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .child(icon(glyph, 26., tc))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_dialog_colour(None, Some(c.clone()), cx)))
                    }))
                }
            }
            _ => {
                let label = |s: &str| div().w(px(52.)).font_family(MONO).text_size(px(9.5)).text_color(rgb(T3)).child(s.to_uppercase());
                let mut rows = div().flex().flex_col().gap(px(8.));
                for (s, set) in SET_NAMES.iter().zip(SETS.iter()) {
                    let swatches: Vec<_> = set.iter().enumerate().map(|(i, pal)| pick(SharedId::from(format!("sw-{s}-{i}")), format!("{s}-{i}"), *pal, cx)).collect();
                    rows = rows.child(div().flex().items_center().gap(px(10.)).child(label(s)).children(swatches));
                }
                let tints: Vec<_> = TINTS.iter().enumerate().map(|(i, t)| {
                    let c = format!("tint-{t:06x}");
                    let pal = colours(Some(&c), "");
                    pick(SharedId::from(format!("sw-tint-{i}")), c, pal, cx)
                }).collect();
                rows.child(div().flex().items_center().gap(px(10.)).child(label("tinted")).children(tints))
            }
        };
        div()
            .child(div().flex().justify_center().child(cell))
            .child(field_label("NAME"))
            .children(field)
            .child(field_label("RULE"))
            .child(sentence(&rule_sentence(rule.as_ref(), name), rule.is_some(), Some(small)))
            .child(field_label("COLOUR"))
            .child(modes)
            .child(colour_body)
    }

    fn set_dialog_colour(&mut self, new_mode: Option<u8>, new_colour: Option<String>, cx: &mut Context<Self>) {
        if let Some(Dialog { sheet: Sheet::Folder { mode, colour, .. }, .. }) = &mut self.vault.over.dialog {
            if let Some(m) = new_mode {
                *mode = m;
            }
            if let Some(c) = new_colour {
                *colour = c;
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_folder_moves_its_files_up_and_undo_brings_them_back() {
        let base = std::env::temp_dir().join(format!("stash-lift-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let dir = base.join("Reels");
        std::fs::create_dir_all(dir.join("Old")).unwrap();
        std::fs::write(base.join("a.mp4"), "already there").unwrap();
        std::fs::write(dir.join("a.mp4"), "mine").unwrap();
        std::fs::write(dir.join(".dlpart-1"), "half").unwrap();
        assert!(lift_out(&dir).is_err(), "a save in progress is left alone");
        std::fs::remove_file(dir.join(".dlpart-1")).unwrap();
        let moved = lift_out(&dir).unwrap();
        assert!(!dir.exists() && base.join("Old").is_dir());
        assert_eq!(std::fs::read_to_string(base.join("a.mp4")).unwrap(), "already there");
        assert_eq!(std::fs::read_to_string(base.join("a (1).mp4")).unwrap(), "mine");
        put_back(&dir, &moved).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("a.mp4")).unwrap(), "mine");
        assert!(dir.join("Old").is_dir() && !base.join("a (1).mp4").exists());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn search_matches_names_under_the_chip() {
        let f = |name: &str, folder, ext: &str| Found { name: name.into(), path: name.into(), folder, count: 0, chain: "Vault".into(), ext: ext.into(), media: MediaType::of_extension(ext), colour: None };
        let (dir, song) = (f("Coast", true, ""), f("coastline.m4a", false, "m4a"));
        assert!(hit(&dir, "All", "coast") && hit(&song, "Audio", "coast") && hit(&song, "Audio", ""));
        assert!(!hit(&dir, "Audio", "coast") && !hit(&song, "Folders", "") && !hit(&song, "All", ""));
    }

    #[test]
    fn has_overlay_only_tracks_open_overlays() {
        let mut over = Over::default();
        assert!(!over.has_overlay());
        over.sort = Some((0., Instant::now()));
        assert!(over.has_overlay());
        over.clear();
        assert!(!over.has_overlay());
    }
}
