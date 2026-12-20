//! Vault (artifact `vault` "final" and DESIGN.md "Vault (final)"): the real folders and files in
//! the base folder, with each folder's rule and colour from the engine (`vault.json`). Folders are
//! the classic shape: a Poster gradient sleeve (six palettes, grain, a slow flow that only moves and
//! scales the colour blobs) behind a solid dark front with the Album label and the rules pill. Files
//! are Line cards at folder size in their type colour. Hold a folder (480 ms) or right-click it for
//! its menu: Add or Edit rule, Rename, Colour. The + makes a new folder. Wide windows show the
//! folder list beside the grid.

use crate::field::{Field, Key};
use crate::theme::*;
use crate::ui::{StashApp, icon, round, sec_label, short};
use download_engine::rules::{Inferred, MediaType, Origin, Rule, RuleChoice, Tree, infer};
use download_engine::vault::{FileEntry, FolderEntry, Listing};
use gpui::{
    Bounds, ClickEvent, Context, ContentMask, Div, FontWeight, KeyDownEvent, MouseButton, MouseDownEvent, ObjectFit, PathBuilder, Pixels, Point,
    Stateful, Task, Window, canvas, div, fill, img, point, prelude::*, px, size,
};
use std::time::{Duration, Instant};

/// The Poster gradient set: six palettes `c0..c4` (vault artifact `PAL`).
pub const POSTER: [[u32; 5]; 6] = [
    [0x5aa0e0, 0xeaf4ff, 0xb9a8ff, 0x2d6fd6, 0x9fd8ff],
    [0x10304a, 0xd8b86a, 0xff5ab4, 0x0a1a2a, 0x3a8a7a],
    [0xff5a1e, 0xffb02e, 0xff3a8c, 0x5a1a8a, 0xff8a3e],
    [0xf0b030, 0xb8f06a, 0xff5a2e, 0x7fe0c0, 0xffd84a],
    [0x5a5aff, 0xe8d8ff, 0xff7ae0, 0x2a2ab0, 0xa8c8ff],
    [0xc03a2a, 0xffb08a, 0xff5ab4, 0x1a1410, 0xff3a2e],
];
/// Where each colour blob sits in the blurred layer at rest (`--x1..--y4`) and its size.
const BLOBS: [(f32, f32, f32, f32); 4] = [(0.28, 0.30, 0.45, 0.55), (0.74, 0.26, 0.50, 0.60), (0.70, 0.78, 0.55, 0.65), (0.22, 0.78, 0.45, 0.55)];
/// Front starts at 28 % of the height; corners 30 at 155 px (front radius 18).
const FRONT_TOP: f32 = 0.28;
const CORNER: f32 = 30.;
const GAP: f32 = 23.;
const SIDE: f32 = 27.;
/// From this window width the Vault shows its folder list beside the grid.
pub const WIDE: f32 = 980.;
const TREE_W: f32 = 232.;
const HOLD: Duration = Duration::from_millis(480);

/// A file type: its line icon and colour (DESIGN.md type colours).
pub fn type_of(ext: &str) -> (&'static str, u32) {
    match MediaType::of_extension(ext) {
        Some(MediaType::Video) => ("t-video", TYPE_VIDEO),
        Some(MediaType::Audio) => ("t-audio", TYPE_AUDIO),
        Some(MediaType::Photo) => ("t-photo", TYPE_PHOTO),
        Some(MediaType::Gif) => ("t-gif", TYPE_GIF),
        Some(MediaType::Playlist) => ("t-playlist", TYPE_PLAYLIST),
        Some(MediaType::Captions) => ("t-captions", TYPE_CAPTIONS),
        None => ("t-file", T2),
    }
}

fn type_word(m: Option<MediaType>) -> &'static str {
    match m {
        Some(MediaType::Video) => "Video",
        Some(MediaType::Audio) => "Audio",
        Some(MediaType::Photo) => "Photo",
        Some(MediaType::Gif) => "GIF",
        Some(MediaType::Playlist) => "Playlist",
        Some(MediaType::Captions) => "Captions",
        None => "File",
    }
}

/// The palette index for a folder: its stored colour (`poster-N`) or one taken from its name.
pub fn palette(colour: Option<&str>, name: &str) -> usize {
    if let Some(n) = colour.and_then(|c| c.strip_prefix("poster-")).and_then(|n| n.parse::<usize>().ok()) {
        return n % 6;
    }
    (name.bytes().fold(7u32 * 977 + 1, |a, c| a.wrapping_mul(31).wrapping_add(c as u32)) % 6) as usize
}

fn name_hash(name: &str) -> u32 {
    name.bytes().fold(7u32 * 977 + 1, |a, c| a.wrapping_mul(31).wrapping_add(c as u32))
}

/// What a rule pill says: the site without `.com`, or the type.
pub fn rule_pill(r: &Rule) -> String {
    r.label()
}

/// The sentence the rule sheet and New folder show.
pub fn rule_sentence(r: Option<&Rule>, name: &str) -> String {
    match r {
        Some(Rule { host: Some(h), media: Some(m), .. }) => format!("Every {} from {h} saves here.", m.word()),
        Some(Rule { host: Some(h), .. }) => format!("Links from {h} save here."),
        Some(Rule { media: Some(m), .. }) => format!("Every {} download saves here.", m.word()),
        _ if name.is_empty() => "Type a name. A site or a type sets the rule.".into(),
        _ => "No rule. It holds only what you move into it.".into(),
    }
}

pub fn fmt_size(n: u64) -> (String, String) {
    let s = crate::queue::bytes(n);
    let mut it = s.splitn(2, ' ');
    (it.next().unwrap_or("0").to_string(), it.next().unwrap_or("").to_string())
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    All,
    Video,
    Audio,
    Gif,
    Playlist,
}

#[derive(Clone)]
pub enum Sheet {
    Rule { id: u64, name: String, kind: u8, site: String, media: Option<MediaType> },
    NewFolder { colour: Option<usize> },
    Rename { id: u64, path: String },
    Colour { id: u64, name: String, pick: usize },
}

pub struct Menu {
    pub path: String,
    pub name: String,
    pub rule: Option<Rule>,
    pub at: Point<Pixels>,
    pub opened: Instant,
}

pub struct VaultUi {
    /// The folder shown, below the base folder (`""` is the Vault itself).
    pub rel: String,
    pub listing: Result<Listing, String>,
    pub root: Listing,
    /// Kinds of file inside each folder ("Video · Audio"), by its path.
    pub kinds: std::collections::HashMap<String, String>,
    pub tree: Tree,
    pub appear: Option<Instant>,
    pub opened: Option<Instant>,
    pub hover: Option<(String, Instant, bool)>,
    pub press: Option<(String, Instant)>,
    hold: Option<Task<()>>,
    pub menu: Option<Menu>,
    pub sheet: Option<(Sheet, Instant)>,
    pub field: Option<Field>,
    pub filter: Filter,
}

impl Default for VaultUi {
    fn default() -> Self {
        VaultUi {
            rel: String::new(),
            listing: Ok(Listing::default()),
            root: Listing::default(),
            kinds: Default::default(),
            tree: Tree::default(),
            appear: None,
            opened: None,
            hover: None,
            press: None,
            hold: None,
            menu: None,
            sheet: None,
            field: None,
            filter: Filter::All,
        }
    }
}

impl VaultUi {
    pub fn close_overlays(&mut self) {
        self.menu = None;
        self.sheet = None;
        self.field = None;
        self.press = None;
        self.hold = None;
    }

    /// A folder's colour as one tint (its palette's `c2`), for small folder icons elsewhere.
    pub fn folder_tint(&self, rel: &str) -> u32 {
        if rel == "Vault" || rel.is_empty() {
            return T2;
        }
        let f = self.tree.folders.iter().find(|f| self.tree.path(f.id).is_some_and(|p| p.eq_ignore_ascii_case(rel)));
        let name = rel.rsplit('/').next().unwrap_or(rel);
        POSTER[palette(f.and_then(|f| f.colour.as_deref()), name)][2]
    }
}

/// Kinds of file directly inside `dir`, most common first, at most two ("Video · Audio").
fn kinds_in(dir: &std::path::Path) -> String {
    let mut n: Vec<(MediaType, usize)> = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten().take(400) {
            let p = e.path();
            if let Some(m) = p.extension().and_then(|x| MediaType::of_extension(&x.to_string_lossy())) {
                match n.iter_mut().find(|(k, _)| *k == m) {
                    Some((_, c)) => *c += 1,
                    None => n.push((m, 1)),
                }
            }
        }
    }
    n.sort_by(|a, b| b.1.cmp(&a.1));
    n.iter().take(2).map(|(m, _)| type_word(Some(*m))).collect::<Vec<_>>().join(" · ")
}

impl StashApp {
    // shortcut: lists on the UI thread; move to background_spawn if very large folders stutter.
    pub fn refresh_vault(&mut self, cx: &mut Context<Self>) {
        let (Ok(core), Some(base)) = (self.core.clone(), self.out_dir()) else { return };
        let tree = core.engine.folders();
        let listing = download_engine::vault::list(&base, &self.vault.rel, &tree);
        self.vault.root = download_engine::vault::list(&base, "", &tree).unwrap_or_default();
        let mut kinds = std::collections::HashMap::new();
        for f in self.vault.root.folders.iter().chain(listing.iter().flat_map(|l| l.folders.iter())) {
            kinds.insert(f.path.clone(), kinds_in(&base.join(&f.path)));
        }
        self.vault.kinds = kinds;
        if listing.is_err() && !self.vault.rel.is_empty() {
            self.vault.rel.clear();
            return self.refresh_vault(cx);
        }
        self.vault.listing = listing;
        self.vault.tree = tree;
        cx.notify();
    }

    fn open_folder(&mut self, rel: String, cx: &mut Context<Self>) {
        self.vault.rel = rel;
        self.vault.opened = Some(Instant::now());
        self.vault.appear = Some(Instant::now());
        self.vault.close_overlays();
        self.refresh_vault(cx);
    }

    /// The `vault.json` folder for a directory, made (with its parents) when it has none yet, so a
    /// folder made outside the app can still get a rule or a colour.
    fn ensure_folder(&mut self, rel: &str) -> Result<u64, String> {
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

    fn folder_mouse_down(&mut self, f: &FolderEntry, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let path = f.path.clone();
        self.vault.press = Some((path.clone(), Instant::now()));
        let entry = f.clone();
        let at = e.position;
        // Hold 480 ms: the front stays open and the menu pops in.
        self.vault.hold = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = this.update(cx, |app, cx| {
                if app.vault.press.as_ref().is_some_and(|(p, _)| *p == path) {
                    app.open_menu(&entry, at);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn open_menu(&mut self, f: &FolderEntry, at: Point<Pixels>) {
        self.vault.menu = Some(Menu { path: f.path.clone(), name: f.name.clone(), rule: f.rule.clone(), at, opened: Instant::now() });
    }

    fn open_sheet(&mut self, sheet: Sheet, field: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.vault.menu = None;
        self.vault.press = None;
        self.vault.field = field.map(|t| {
            let mut f = Field::new(cx.focus_handle());
            f.set(t);
            f.focus.focus(window, cx);
            f
        });
        self.vault.sheet = Some((sheet, Instant::now()));
        cx.notify();
    }

    fn sheet_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = &mut self.vault.field else { return };
        match f.key(e) {
            Key::Submit => self.sheet_save(window, cx),
            Key::Escape => {
                self.vault.close_overlays();
                cx.notify();
            }
            Key::Ignored => {}
            _ => cx.notify(),
        }
    }

    fn sheet_save(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some((sheet, _)) = self.vault.sheet.take() else { return };
        let text = self.vault.field.as_ref().map(|f| f.text.trim().to_string()).unwrap_or_default();
        let Ok(core) = self.core.clone() else { return };
        let result: Result<String, String> = match sheet {
            Sheet::Rule { id, kind, site, media, .. } => {
                let site = if kind == 0 { if text.is_empty() { site } else { text.clone() } } else { String::new() };
                let choice = match kind {
                    0 if !site.is_empty() => RuleChoice::Set { site: Some(site), media: None },
                    1 if media.is_some() => RuleChoice::Set { site: None, media },
                    _ => RuleChoice::None,
                };
                core.engine.edit_folders(|t| t.set_rule(id, &choice)).map(|_| "Rule saved".into())
            }
            Sheet::NewFolder { colour } => {
                if text.is_empty() {
                    Err("A folder needs a name".into())
                } else {
                    let parent = if self.vault.rel.is_empty() { Ok(None) } else { self.ensure_folder(&self.vault.rel.clone()).map(Some) };
                    let pick = colour.unwrap_or((name_hash(&text) as usize + Instant::now().elapsed().subsec_nanos() as usize) % 6);
                    parent.and_then(|p| core.engine.edit_folders(|t| t.create(p, &text, &RuleChoice::Auto, Some(format!("poster-{pick}"))))).map(|_| format!("Made “{text}”"))
                }
            }
            Sheet::Rename { id, path } => {
                let base = self.out_dir().unwrap_or_default();
                let old = base.join(&path);
                let new_path = match path.rsplit_once('/') {
                    Some((parent, _)) => format!("{parent}/{text}"),
                    None => text.clone(),
                };
                core.engine.edit_folders(|t| t.rename(id, &text)).and_then(|_| {
                    if old.is_dir() {
                        std::fs::rename(&old, base.join(&new_path)).map_err(|e| format!("Renamed in stash, but the folder on disk could not be renamed: {e}"))?;
                    }
                    Ok(format!("Renamed to “{text}”"))
                })
            }
            Sheet::Colour { id, pick, .. } => core.engine.edit_folders(|t| t.set_colour(id, Some(format!("poster-{pick}")))).map(|_| "Colour saved".into()),
        };
        self.vault.field = None;
        match result {
            Ok(m) => self.say(m, false),
            Err(e) => self.say(e, true),
        }
        self.refresh_vault(cx);
    }

    pub fn page_vault(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let still = self.reduce_motion();
        let wide = w >= WIDE;
        let left = if wide { 80. + TREE_W + 12. } else { 72. };
        let pane_w = w - left - 12.;
        let inner = pane_w - 2. * SIDE;
        let cols = ((inner + GAP) / (150. + GAP)).floor().clamp(2., 8.);
        let fw = ((inner - (cols - 1.) * GAP) / cols).min(200.);
        let listing = match &self.vault.listing {
            Ok(l) => l.clone(),
            Err(e) => return div().size_full().pl(px(left + SIDE)).pt(px(40.)).text_color(rgb(RED_SOFT)).child(e.clone()),
        };
        let files: Vec<FileEntry> = listing
            .files
            .iter()
            .filter(|f| match self.vault.filter {
                Filter::All => true,
                Filter::Video => f.media == Some(MediaType::Video),
                Filter::Audio => f.media == Some(MediaType::Audio),
                Filter::Gif => f.media == Some(MediaType::Gif),
                Filter::Playlist => f.media == Some(MediaType::Playlist),
            })
            .cloned()
            .collect();
        let total_items: usize = listing.folders.iter().map(|f| f.items).sum::<usize>() + listing.files.len();
        let total_size: u64 = listing.folders.iter().map(|f| f.size).sum::<u64>() + listing.files.iter().map(|f| f.size).sum::<u64>();
        let here = self.vault.rel.clone();
        let title = if here.is_empty() { "Vault".to_string() } else { here.rsplit('/').next().unwrap_or(&here).to_string() };
        let up = here.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
        let header = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .mt(px(4.))
            .mb(px(12.))
            .when(!here.is_empty(), |d| {
                d.child(round("vault-up", "back", "Back", 40.).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_folder(up.clone(), cx))))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).truncate().child(title))
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .text_color(rgb(T3))
                            .truncate()
                            .child(format!("{} folders · {} items · {}", listing.folders.len(), total_items, crate::queue::bytes(total_size))),
                    ),
            )
            .child(round("vault-new", "plus", "New folder", 40.).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_sheet(Sheet::NewFolder { colour: None }, Some(String::new()), window, cx))))
            .child(round("vault-reveal", "open", "Show in the file manager", 40.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(base) = this.out_dir() {
                    let p = base.join(&this.vault.rel);
                    let _ = std::fs::create_dir_all(&p);
                    cx.open_with_system(&p);
                }
            })));
        let chips = div().flex().gap(px(6.)).mb(px(16.)).children(
            [(Filter::All, "All"), (Filter::Video, "Video"), (Filter::Audio, "Audio"), (Filter::Gif, "GIF"), (Filter::Playlist, "Playlists")].into_iter().map(|(f, l)| {
                let on = self.vault.filter == f;
                div()
                    .id(l)
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(99.))
                    .bg(rgb(if on { TEXT } else { 0x1a1a1a }))
                    .text_color(rgb(if on { 0x111111 } else { T2 }))
                    .text_size(px(12.5))
                    .cursor_pointer()
                    .child(l)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.vault.filter = f;
                        cx.notify();
                    }))
            }),
        );
        let appear = self.vault.appear.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        let opened = self.vault.opened.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        if !still {
            window.request_animation_frame(); // flow and the appear / press motion
        }
        let t = self.started_secs();
        let mut grid = div().flex().flex_wrap().gap(px(GAP));
        let mut i = 0usize;
        let folders: Vec<FolderEntry> = listing.folders.clone();
        for f in &folders {
            let (a, dy) = if still { (1., 0.) } else { (ease_out_css(((appear - i as f32 * 0.05) / 0.5).clamp(0., 1.)), 12. * (1. - ease_in(((appear - i as f32 * 0.05) / 0.5).clamp(0., 1.)))) };
            let cell = self.folder_cell(f, fw, t, still, cx);
            grid = grid.child(div().w(px(fw)).mt(px(dy)).opacity(a).child(cell));
            i += 1;
        }
        for f in &files {
            let (a, dy) = if still { (1., 0.) } else { (ease_out_css(((appear - i as f32 * 0.05) / 0.5).clamp(0., 1.)), 12. * (1. - ease_in(((appear - i as f32 * 0.05) / 0.5).clamp(0., 1.)))) };
            grid = grid.child(div().w(px(fw)).mt(px(dy)).opacity(a).child(self.file_card(f, fw, cx)));
            i += 1;
        }
        let empty = folders.is_empty() && files.is_empty();
        let content = if empty && here.is_empty() {
            div()
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .pt(px(44.))
                .child(img(self.art.empty.clone()).w(px(172.)).h(px(192.)).opacity(0.82))
                .child(div().mt(px(20.)).text_size(px(18.)).font_weight(FontWeight::SEMIBOLD).child("Nothing stashed yet"))
                .child(div().mt(px(6.)).max_w(px(250.)).text_size(px(13.5)).text_color(rgb(T2)).child("Paste a link on Home. It lands here, sorted by your rules."))
                .child(crate::ui::white("vault-paste", "Paste a link", 40.).mt(px(22.)).text_size(px(14.)).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.show(crate::ui::Tab::Home, window, cx);
                    this.paste(window, cx);
                })))
        } else if empty {
            let rule = self.vault.tree.folders.iter().find(|f| self.vault.tree.path(f.id).is_some_and(|p| p.eq_ignore_ascii_case(&here))).and_then(|f| f.rule.clone());
            div()
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .pt(px(36.))
                .child(img(self.art.empty.clone()).w(px(104.)).h(px(116.)).opacity(0.82))
                .child(div().mt(px(14.)).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).child("Empty"))
                .child(div().mt(px(4.)).max_w(px(230.)).text_size(px(12.5)).text_color(rgb(T2)).child(match &rule {
                    Some(r) => rule_sentence(Some(r), ""),
                    None => "Files you save or drop here show up in this folder.".into(),
                }))
        } else {
            grid
        };
        let (oa, ox) = if still || opened > 0.34 { (1., 0.) } else { (ease_out_css(opened / 0.34), 28. * (1. - ease_in(opened / 0.34))) };
        let page = div()
            .id("vault-scroll")
            .h_full()
            .w(px(pane_w))
            .overflow_y_scroll()
            .px(px(SIDE))
            .pt(px(28. + 21.))
            .pb(px(40. + 21.))
            .child(div().ml(px(ox)).opacity(oa).child(header).child(chips).child(content));
        let mut root = div().size_full().flex().pl(px(left));
        if wide {
            root = div().size_full().flex().pl(px(80.)).child(self.folder_tree(cx)).child(div().w(px(1.)).h_full().bg(rgb(0x1c1c1c)).mr(px(12.)));
        }
        let _ = h;
        root.child(page)
    }

    fn started_secs(&self) -> f32 {
        self.queue.started.elapsed().as_secs_f32()
    }

    /// The folder list beside the grid on wide windows: the Vault, its folders, and the open
    /// folder's subfolders under it.
    fn folder_tree(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let here = self.vault.rel.clone();
        let item = |id: SharedId, name: String, rel: String, depth: usize, count: usize, swatch: Option<[u32; 5]>, on: bool, cx: &mut Context<Self>| {
            let target = rel.clone();
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(40.))
                .pl(px(10. + depth as f32 * 18.))
                .pr(px(10.))
                .rounded(px(14.))
                .cursor_pointer()
                .when(on, |d| d.bg(rgb(0x1a1a1a)))
                .hover(|s| s.bg(rgb(0x161616)))
                .child(match swatch {
                    Some(p) => div()
                        .size(px(20.))
                        .rounded(px(10.))
                        .flex_none()
                        .bg(gpui::linear_gradient(135., gpui::linear_color_stop(rgb(p[1]), 0.), gpui::linear_color_stop(rgb(p[2]), 1.)))
                        .shadow(vec![hairline(rgba_a(0xffffff, 0.08))]),
                    None => div().size(px(20.)).flex().items_center().justify_center().child(icon("vault", 16., T2)),
                })
                .child(div().flex_1().min_w_0().truncate().text_size(px(13.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(if on { TEXT } else { T2 })).child(name))
                .child(div().font_family(MONO).text_size(px(10.5)).text_color(rgb(T3)).child(count.to_string()))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_folder(target.clone(), cx)))
        };
        let root_items: usize = self.vault.root.folders.len() + self.vault.root.files.len();
        let mut list = div().flex().flex_col().gap(px(2.)).child(item(SharedId::from("tree-root"), "Vault".into(), String::new(), 0, root_items, None, here.is_empty(), cx));
        let folders = self.vault.root.folders.clone();
        let subs: Vec<FolderEntry> = self.vault.listing.as_ref().map(|l| l.folders.clone()).unwrap_or_default();
        for (i, f) in folders.iter().enumerate() {
            let p = POSTER[palette(f.colour.as_deref(), &f.name)];
            let on = here.eq_ignore_ascii_case(&f.path);
            list = list.child(item(SharedId::from(format!("tree-{i}")), f.name.clone(), f.path.clone(), 1, f.items, Some(p), on, cx));
            let inside = here.eq_ignore_ascii_case(&f.path) || here.to_lowercase().starts_with(&format!("{}/", f.path.to_lowercase()));
            if inside && !here.is_empty() {
                for (k, s) in subs.iter().enumerate() {
                    let ps = POSTER[palette(s.colour.as_deref(), &s.name)];
                    list = list.child(item(SharedId::from(format!("tree-{i}-{k}")), s.name.clone(), s.path.clone(), 2, s.items, Some(ps), false, cx));
                }
            }
        }
        div()
            .id("vault-tree")
            .w(px(TREE_W))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .pt(px(28. + 21. + 10.))
            .pr(px(8.))
            .child(div().mb(px(10.)).ml(px(10.)).child(sec_label("Folders")))
            .child(list)
    }

    fn folder_cell(&mut self, f: &FolderEntry, fw: f32, t: f32, still: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let k = fw / 155.;
        let fh = (fw * 0.86).round();
        let pal = POSTER[palette(f.colour.as_deref(), &f.name)];
        let blobs: Vec<_> = pal[1..].iter().map(|c| self.art.blob(*c)).collect();
        let grain = self.art.grain.clone();
        let path = f.path.clone();
        let held = self.vault.menu.as_ref().is_some_and(|m| m.path == path);
        // Press, hover or hold: the front swings open 16° on its bottom edge and the card rises 4 px (350 ms).
        let swing = {
            let pressed = self.vault.press.as_ref().filter(|(p, _)| *p == path).map(|(_, at)| at.elapsed().as_secs_f32());
            let hover = self.vault.hover.as_ref().filter(|(p, _, _)| *p == path).map(|(_, at, on)| (at.elapsed().as_secs_f32(), *on));
            let k = match (pressed, hover) {
                _ if held => 1.,
                (Some(e), _) => ease_in((e / 0.35).min(1.)),
                (None, Some((e, true))) => ease_in((e / 0.35).min(1.)),
                (None, Some((e, false))) => 1. - ease_in((e / 0.35).min(1.)),
                _ => 0.,
            };
            if still { if pressed.is_some() || held { 1. } else { 0. } } else { k }
        };
        let hash = name_hash(&f.name);
        let base_angle = (hash % 360) as f32;
        let delay = (hash % 16) as f32;
        let flow_t = if still { 0. } else { t + delay };
        let art = canvas(
            move |_, _, _| (),
            move |b, _, window, _| paint_folder(b, k, &pal, &blobs, &grain, base_angle, flow_t, swing, window),
        )
        .absolute().top_0().left_0()
        .size_full();
        let ft = fh * FRONT_TOP;
        let px_ = 12. * k;
        let fs = |v: f32| px(v * k);
        let kind = self.vault.kinds.get(&f.path).cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| match f.rule.as_ref().and_then(|r| r.media) {
            Some(m) => type_word(Some(m)).to_string(),
            None => "Folder".into(),
        });
        let (num, _) = (format!("{:02}", f.items), ());
        let lift = swing * 2.; // the label rides with the swinging front a little
        let pill = f.rule.as_ref().map(|r| {
            div()
                .absolute()
                .right(px(9. * k))
                .top(px(ft + 9. * k - lift))
                .h(px(16. * k))
                .px(px(6. * k))
                .max_w(px(fw * 0.34))
                .rounded(px(8. * k))
                .bg(rgba_a(0xffffff, 0.063))
                .flex()
                .items_center()
                .gap(px(3. * k))
                .font_family(MONO)
                .text_size(fs(8.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(0xb5b5b0))
                .child(icon("auto", 8.5 * k, 0xb5b5b0))
                .child(div().truncate().child(rule_pill(r)))
        });
        let entry = f.clone();
        let entry2 = f.clone();
        let open = f.path.clone();
        let hover_path = f.path.clone();
        div()
            .id(SharedId::from(format!("folder-{}", f.path)))
            .relative()
            .w(px(fw))
            .h(px(fh))
            .cursor_pointer()
            .child(art)
            .child(div().absolute().left(px(px_)).top(px(ft + 8. * k - lift)).max_w(px(fw * 0.62)).truncate().text_size(fs(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(0xecebe6)).child(f.name.clone()))
            .child(div().absolute().left(px(px_)).top(px(ft + 24. * k - lift)).max_w(px(fw * 0.62)).truncate().text_size(fs(9.)).text_color(rgb(0x9a9a96)).child(kind))
            .child(
                div()
                    .absolute()
                    .left(px(px_))
                    .bottom(px(10. * k))
                    .flex()
                    .items_end()
                    .gap(px(3. * k))
                    .child(div().text_size(fs(20.)).line_height(fs(22.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(num))
                    .child(div().text_size(fs(9.)).mb(px(3. * k)).text_color(rgb(0xb5b5b0)).child("items")),
            )
            .child(div().absolute().right(px(px_)).bottom(px(12. * k)).font_family(MONO).text_size(fs(9.)).font_weight(FontWeight::MEDIUM).text_color(rgb(0xb5b5b0)).child(crate::queue::bytes(f.size)))
            .children(pill)
            .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                this.vault.hover = Some((hover_path.clone(), Instant::now(), *on));
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| this.folder_mouse_down(&entry, e, cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                this.vault.press = Some((entry2.path.clone(), Instant::now()));
                this.open_menu(&entry2, e.position);
                cx.notify();
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let held = this.vault.menu.is_some();
                this.vault.hold = None;
                if !held {
                    this.vault.press = None;
                    this.open_folder(open.clone(), cx);
                }
            }))
    }

    /// A file as a Line card at folder size; a photo shows itself.
    fn file_card(&mut self, f: &FileEntry, fw: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let k = fw / 155.;
        let fh = (fw * 0.86).round();
        let fs = |v: f32| px(v * k);
        let r = CORNER * k * 0.6;
        let (glyph, tc) = type_of(&f.ext);
        let (n, unit) = fmt_size(f.size);
        let base = self.out_dir().unwrap_or_default();
        let full = base.join(&f.path);
        let photo = matches!(f.media, Some(MediaType::Photo) | Some(MediaType::Gif)) && matches!(f.ext.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp");
        let px_ = 12. * k;
        let mut card = div()
            .id(SharedId::from(format!("file-{}", f.path)))
            .relative()
            .w(px(fw))
            .h(px(fh))
            .rounded(px(r))
            .overflow_hidden()
            .cursor_pointer()
            .bg(gpui::linear_gradient(180., gpui::linear_color_stop(rgb(0x1d1d1d), 0.), gpui::linear_color_stop(rgb(0x161616), 1.)))
            .shadow(vec![hairline(rgba_a(0xffffff, 0.07))]);
        if photo {
            card = card.child(img(full.clone()).absolute().top_0().left_0().size_full().rounded(px(r)).object_fit(ObjectFit::Cover)).child(
                div().absolute().top_0().left_0().size_full().rounded(px(r)).bg(gpui::linear_gradient(180., gpui::linear_color_stop(rgba_a(0, 0.55), 0.), gpui::linear_color_stop(rgba_a(0, 0.), 0.45))),
            );
        }
        card = card
            .child(div().absolute().top(px(0.)).left(px(fw * 0.24)).right(px(fw * 0.24)).h(px(2.)).rounded_b(px(2.)).bg(rgba_a(tc, 0.85)))
            .child(
                div()
                    .absolute()
                    .left(px(px_))
                    .top(px(12. * k))
                    .right(px(44. * k))
                    .child(div().text_size(fs(12.5)).font_weight(FontWeight::MEDIUM).truncate().child(f.name.clone()))
                    .child(div().text_size(fs(9.)).text_color(rgb(0x9a9a96)).child(type_word(f.media))),
            )
            .child(div().absolute().right(px(px_)).top(px(12. * k)).child(icon(glyph, 22. * k, tc)))
            .child(
                div()
                    .absolute()
                    .left(px(px_))
                    .bottom(px(10. * k))
                    .flex()
                    .items_end()
                    .gap(px(3. * k))
                    .child(div().text_size(fs(20.)).line_height(fs(22.)).font_weight(FontWeight::SEMIBOLD).child(n))
                    .child(div().text_size(fs(9.)).mb(px(3. * k)).text_color(rgb(0xb5b5b0)).child(unit)),
            )
            .child(div().absolute().right(px(px_)).bottom(px(12. * k)).font_family(MONO).text_size(fs(9.)).font_weight(FontWeight::SEMIBOLD).text_color(rgba_a(tc, 0.9)).child(short(&f.ext.to_uppercase(), 5)));
        card.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if full.exists() {
                cx.open_with_system(&full)
            } else {
                this.say("The file is no longer there", true)
            }
        }))
    }

    /// The hold menu and the sheets, over a dim, above everything else.
    pub fn vault_overlay(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        if self.tab != crate::ui::Tab::Vault {
            return None;
        }
        let still = self.reduce_motion();
        if let Some(m) = &self.vault.menu {
            let e = if still { 1. } else { (m.opened.elapsed().as_secs_f32() / 0.24).min(1.) };
            let (mx, my) = ((f32::from(m.at.x) - 20.).clamp(12., w - 212.), (f32::from(m.at.y) + 12.).min(h - 200.));
            let has_rule = m.rule.is_some();
            let rule_sub = m.rule.as_ref().map(|r| if r.host.is_some() { rule_pill(r) } else { format!("every {}", rule_pill(r)) }).unwrap_or_else(|| "Let it fill itself".into());
            let path = m.path.clone();
            let name = m.name.clone();
            let (p1, p2, p3) = (path.clone(), path.clone(), path.clone());
            let (n1, n3) = (name.clone(), name.clone());
            let rule0 = m.rule.clone();
            let item = |id: &'static str, ic: &str, label: &str, sub: Option<String>| {
                div()
                    .id(id)
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .p(px(10.))
                    .rounded(px(12.))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba_a(0xffffff, 0.05)))
                    .child(icon(ic, 16., T2))
                    .child(div().text_size(px(13.5)).child(label.to_string()).children(sub.map(|s| div().text_size(px(11.)).text_color(rgb(T3)).child(s))))
            };
            let menu = div()
                .absolute()
                .left(px(mx))
                .top(px(my))
                .w(px(200.))
                .p(px(6.))
                .rounded(px(18.))
                .bg(rgb(0x1b1b1b))
                .border_1()
                .border_color(rgb(0x2a2a2a))
                .shadow(vec![drop_shadow(rgba_a(0, 0.67), 20., 40., 0.)])
                .opacity(ease_out_css(e))
                .child(item("m-rule", "auto", if has_rule { "Edit rule" } else { "Add rule" }, Some(rule_sub)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    match this.ensure_folder(&p1) {
                        Ok(id) => {
                            let (kind, site, media) = match &rule0 {
                                Some(Rule { host: Some(h), .. }) => (0, h.clone(), None),
                                Some(Rule { media: Some(m), .. }) => (1, String::new(), Some(*m)),
                                _ => (0, String::new(), None),
                            };
                            let field = if kind == 0 { Some(site.clone()) } else { None };
                            this.open_sheet(Sheet::Rule { id, name: n1.clone(), kind, site, media }, field, window, cx);
                        }
                        Err(e) => this.say(e, true),
                    }
                })))
                .child(item("m-rename", "pencil", "Rename", None).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| match this.ensure_folder(&p2) {
                    Ok(id) => {
                        let current = p2.rsplit('/').next().unwrap_or(&p2).to_string();
                        this.open_sheet(Sheet::Rename { id, path: p2.clone() }, Some(current), window, cx)
                    }
                    Err(e) => this.say(e, true),
                })))
                .child(item("m-colour", "palette", "Colour", None).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| match this.ensure_folder(&p3) {
                    Ok(id) => {
                        let current = this.vault.tree.get(id).and_then(|f| f.colour.clone());
                        let pick = palette(current.as_deref(), &n3);
                        this.open_sheet(Sheet::Colour { id, name: n3.clone(), pick }, None, window, cx)
                    }
                    Err(e) => this.say(e, true),
                })));
            return Some(
                div()
                    .id("menu-dim")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(rgba_a(0, 0.53 * ease_out_css(e)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.vault.menu = None;
                        this.vault.press = None;
                        cx.notify();
                    }))
                    .child(menu.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())),
            );
        }
        let (sheet, opened) = self.vault.sheet.as_ref().map(|(s, o)| (s.clone(), *o))?;
        let e = if still { 1. } else { (opened.elapsed().as_secs_f32() / 0.34).min(1.) };
        let dim = if still { 1. } else { (opened.elapsed().as_secs_f32() / 0.22).min(1.) };
        if e < 1. {
            window.request_animation_frame();
        }
        let focused = self.vault.field.as_ref().is_some_and(|f| f.focus.is_focused(window));
        let field_text = self.vault.field.as_ref().map(|f| f.text.clone()).unwrap_or_default();
        let field_view = |this: &StashApp, placeholder: &str, cx: &mut Context<StashApp>| -> Option<Stateful<Div>> {
            let f = this.vault.field.as_ref()?;
            Some(
                div()
                    .id("sheet-field")
                    .track_focus(&f.focus)
                    .on_key_down(cx.listener(Self::sheet_key))
                    .h(px(40.))
                    .px(px(11.))
                    .rounded(px(12.))
                    .bg(rgb(0x0e0e0e))
                    .border_1()
                    .border_color(rgb(if focused { 0x555555 } else { 0x2a2a2a }))
                    .flex()
                    .items_center()
                    .cursor_text()
                    .child(f.view(focused, placeholder, |d| d.text_size(px(15.)).font_weight(FontWeight::MEDIUM), |d| d.text_size(px(15.)).text_color(rgb(T3)), rgb(TEXT))),
            )
        };
        let (title, body): (&str, Div) = match &sheet {
            Sheet::Rule { name, kind, site, media, .. } => {
                let kind = *kind;
                let site_now = if field_text.is_empty() { site.clone() } else { field_text.clone() };
                let preview = match kind {
                    0 if !site_now.trim().is_empty() => download_engine::rules::canonical_host(site_now.trim()).map(|h| Rule { host: Some(h), media: None, origin: Origin::Explicit }),
                    1 => media.map(|m| Rule { host: None, media: Some(m), origin: Origin::Explicit }),
                    _ => None,
                };
                let seg = div().flex().gap(px(6.)).mb(px(12.)).children(["From a site", "By type", "No rule"].into_iter().enumerate().map(|(i, l)| {
                    let on = kind == i as u8;
                    chip(("seg", i), l, on).flex_1().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        if let Some((Sheet::Rule { kind, .. }, _)) = &mut this.vault.sheet {
                            *kind = i as u8;
                        }
                        if i == 0 && this.vault.field.is_none() {
                            let f = Field::new(cx.focus_handle());
                            f.focus.focus(window, cx);
                            this.vault.field = Some(f);
                        }
                        cx.notify();
                    }))
                }));
                let mut b = div().child(div().mb(px(14.)).text_size(px(12.5)).text_color(rgb(T2)).child(format!("Downloads that match go straight into {name}."))).child(seg);
                if kind == 0 {
                    b = b.children(field_view(self, "example.com", cx)).child(div().flex().flex_wrap().gap(px(6.)).mt(px(10.)).mb(px(14.)).children(
                        ["youtube.com", "x.com", "instagram.com", "reddit.com", "tiktok.com", "soundcloud.com"].into_iter().enumerate().map(|(i, s)| {
                            chip(("site", i), s, site_now == s).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(f) = &mut this.vault.field {
                                    f.set(s);
                                }
                                cx.notify();
                            }))
                        }),
                    ));
                } else if kind == 1 {
                    b = b.child(div().flex().flex_wrap().gap(px(6.)).mb(px(14.)).children(MediaType::ALL.into_iter().enumerate().map(|(i, m)| {
                        chip(("type", i), type_word(Some(m)), *media == Some(m)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some((Sheet::Rule { media, .. }, _)) = &mut this.vault.sheet {
                                *media = Some(m);
                            }
                            cx.notify();
                        }))
                    })));
                }
                ("Rule", b.child(sentence(&rule_sentence(preview.as_ref(), if kind == 2 { "x" } else { "" }), preview.is_some(), "Set by hand: it stays when you rename the folder.")))
            }
            Sheet::NewFolder { colour } => {
                let name = field_text.trim().to_string();
                let inferred = match infer(&name) {
                    Inferred::Rule { host, media } => Some(Rule { host, media, origin: Origin::Inferred }),
                    _ => None,
                };
                let pick = colour.unwrap_or((name_hash(&name) % 6) as usize);
                let preview = FolderEntry { name: if name.is_empty() { "New folder".into() } else { name.clone() }, path: String::new(), items: 0, size: 0, id: None, rule: inferred.clone(), colour: Some(format!("poster-{pick}")) };
                let t = self.started_secs();
                let cell = self.folder_cell(&preview, 128., t, still, cx);
                let c = *colour;
                let b = div()
                    .child(div().flex().justify_center().mb(px(4.)).child(cell))
                    .child(field_label("NAME"))
                    .children(field_view(self, "Folder name", cx))
                    .child(field_label("RULE"))
                    .child(sentence(&rule_sentence(inferred.as_ref(), &name), inferred.is_some(), if inferred.is_some() { "Set by the name. Hold the folder later to change it." } else { "Name it after a site or a type, or hold the folder later to add one." }))
                    .child(field_label("COLOUR"))
                    .child(swatches(c, cx, |this, i| {
                        if let Some((Sheet::NewFolder { colour }, _)) = &mut this.vault.sheet {
                            *colour = i;
                        }
                    }));
                ("New folder", b)
            }
            Sheet::Rename { path, .. } => {
                let old = path.rsplit('/').next().unwrap_or(path).to_string();
                ("Rename", div().child(div().mb(px(12.)).text_size(px(12.5)).text_color(rgb(T2)).child(format!("Rename “{old}”. A rule read from the name follows the new name; a rule set by hand stays."))).children(field_view(self, "Folder name", cx)))
            }
            Sheet::Colour { name, pick, .. } => {
                let p = *pick;
                ("Colour", div().child(div().mb(px(12.)).text_size(px(12.5)).text_color(rgb(T2)).child(format!("A Poster colour for {name}."))).child(swatches(Some(p), cx, |this, i| {
                    if let (Some((Sheet::Colour { pick, .. }, _)), Some(i)) = (&mut this.vault.sheet, i) {
                        *pick = i;
                    }
                })))
            }
        };
        let sheet_w = 480f32.min(w - 120.);
        let panel = div()
            .id("sheet")
            .w(px(sheet_w))
            .mt(px(30. * (1. - ease_in(e))))
            .opacity(ease_out_css(e))
            .p(px(18.))
            .pt(px(10.))
            .rounded(px(30.))
            .bg(rgb(0x151515))
            .shadow(vec![hairline(rgba_a(0xffffff, 0.07)), drop_shadow(rgba_a(0, 0.6), 30., 60., 0.)])
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(div().w(px(36.)).h(px(4.)).rounded(px(2.)).bg(rgb(0x333333)).mx_auto().mb(px(12.)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .mb(px(14.))
                    .child(chip("sheet-cancel", "Cancel", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.vault.close_overlays();
                        cx.notify();
                    })))
                    .child(div().flex_1().text_center().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(title))
                    .child(chip("sheet-save", if title == "New folder" { "Make" } else { "Save" }, true).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.sheet_save(window, cx)))),
            )
            .child(body);
        Some(
            div()
                .id("sheet-dim")
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .bg(rgba_a(0, 0.67 * ease_out_css(dim)))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.vault.close_overlays();
                    cx.notify();
                }))
                .child(panel),
        )
    }
}

type SharedId = gpui::SharedString;

fn chip(id: impl Into<gpui::ElementId>, label: &str, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(6.))
        .rounded(px(99.))
        .border_1()
        .border_color(rgb(if on { TEXT } else { 0x262626 }))
        .bg(rgb(if on { TEXT } else { 0x161616 }))
        .text_color(rgb(if on { 0x111111 } else { TEXT }))
        .text_size(px(12.5))
        .flex()
        .justify_center()
        .cursor_pointer()
        .child(label.to_string())
}

fn field_label(s: &str) -> Div {
    div().mt(px(16.)).mb(px(7.)).font_family(MONO).text_size(px(9.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(T3)).child(s.to_string())
}

fn sentence(text: &str, on: bool, small: &str) -> Div {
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
        .child(div().text_size(px(12.5)).text_color(rgb(T2)).child(text.to_string()).child(div().mt(px(2.)).text_size(px(10.5)).text_color(rgb(T3)).child(small.to_string())))
}

fn swatches(pick: Option<usize>, cx: &mut Context<StashApp>, set: fn(&mut StashApp, Option<usize>)) -> Div {
    let mut row = div().flex().items_center().gap(px(7.));
    row = row.child(chip("sw-random", "Random", pick.is_none()).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        set(this, None);
        cx.notify();
    })));
    for (i, p) in POSTER.iter().enumerate() {
        let on = pick == Some(i);
        row = row.child(
            div()
                .id(("sw", i))
                .size(px(28.))
                .rounded(px(14.))
                .bg(gpui::linear_gradient(135., gpui::linear_color_stop(rgb(p[1]), 0.), gpui::linear_color_stop(rgb(p[2]), 0.6)))
                .when(on, |d| d.shadow(vec![drop_shadow(rgb(0x151515), 0., 0., 2.), drop_shadow(rgb(TEXT), 0., 0., 3.5)]))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    set(this, Some(i));
                    cx.notify();
                })),
        );
    }
    row
}

/// One folder: the Poster sleeve (clipped to the classic back shape), grain, and the solid front.
/// `swing` 0..1 opens the front 16° on its bottom edge (perspective 420 px) and lifts the card 4 px.
#[allow(clippy::too_many_arguments)]
fn paint_folder(b: Bounds<Pixels>, k: f32, pal: &[u32; 5], blobs: &[std::sync::Arc<gpui::RenderImage>], grain: &std::sync::Arc<gpui::RenderImage>, angle0: f32, t: f32, swing: f32, window: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let r = CORNER * k * 0.6;
    let step = 12. * k;
    let ft = h * FRONT_TOP;
    let back_h = ft + r + 10.;
    let lift = 4. * swing;
    let by = y0 - lift;
    let back = Bounds { origin: point(px(x0), px(by)), size: size(px(w), px(back_h)) };
    window.with_content_mask(Some(ContentMask { bounds: back }), |window| {
        window.paint_quad(fill(back, rgb(pal[0])));
        // Flow: the blurred layer turns 0 → 60°, scales 1 → 1.16 and drifts, 16 s ÷ 3, back and forth.
        let dur = 16. / 3.;
        let ph = (t / dur).rem_euclid(2.);
        let u = if ph > 1. { 2. - ph } else { ph };
        let u = 0.5 - 0.5 * (u * std::f32::consts::PI).cos();
        let (rot, sc, dx, dy) = if u < 0.5 {
            let v = u * 2.;
            (30. * v, 1. + 0.16 * v, 0.05 * v, -0.04 * v)
        } else {
            let v = (u - 0.5) * 2.;
            (30. + 30. * v, 1.16 - 0.1 * v, 0.05 - 0.09 * v, -0.04 + 0.09 * v)
        };
        let ang = (angle0 + rot).to_radians();
        // The layer is the card inset by −25 % on every side.
        let (lw, lh) = (w * 1.5 * sc, h * 1.5 * sc);
        let (lcx, lcy) = (x0 + w / 2. + dx * w, by + h / 2. + dy * h);
        for (i, (bx, byy, rx, ry)) in BLOBS.iter().enumerate() {
            let Some(img_) = blobs.get(i) else { continue };
            let (ox, oy) = ((bx - 0.5) * lw, (byy - 0.5) * lh);
            let (cx, cy) = (lcx + ox * ang.cos() - oy * ang.sin(), lcy + ox * ang.sin() + oy * ang.cos());
            // blur(7k) softens the blob edge a little further.
            let (ex, ey) = (rx * lw + 7. * k, ry * lh + 7. * k);
            let bb = Bounds { origin: point(px(cx - ex), px(cy - ey)), size: size(px(ex * 2.), px(ey * 2.)) };
            let _ = window.paint_image(bb, bb, Default::default(), img_.clone(), 0, false);
        }
        // Grain at 80 %, tiled at 140 px.
        let gs = 140. * k;
        let mut gy = by;
        while gy < by + back_h {
            let mut gx = x0;
            while gx < x0 + w {
                let gb = Bounds { origin: point(px(gx), px(gy)), size: size(px(gs), px(gs)) };
                let _ = window.paint_image(gb, gb, Default::default(), grain.clone(), 0, false);
                gx += gs;
            }
            gy += gs;
        }
        // Cut the back to its classic shape: round top-left corner, the tab, the step, the top-right corner.
        let bg = rgb(S1);
        let p = |x: f32, y: f32| point(px(x0 + x), px(by + y));
        let mut corner = PathBuilder::fill();
        corner.move_to(p(-1., -1.));
        corner.line_to(p(r, -1.));
        corner.line_to(p(r, 0.));
        corner.curve_to(p(0., r), p(0., 0.));
        corner.line_to(p(-1., r));
        corner.close();
        if let Ok(path) = corner.build() {
            window.paint_path(path, bg);
        }
        let mut tab = PathBuilder::fill();
        tab.move_to(p(w * 0.36, -1.));
        tab.line_to(p(w * 0.36, 0.));
        tab.curve_to(p(w * 0.44, step * 0.5), p(w * 0.41, 0.));
        tab.line_to(p(w * 0.47, step * 0.85));
        tab.curve_to(p(w * 0.54, step), p(w * 0.49, step));
        tab.line_to(p(w - r, step));
        tab.curve_to(p(w, step + r), p(w, step));
        tab.line_to(p(w + 1., step + r));
        tab.line_to(p(w + 1., -1.));
        tab.close();
        if let Ok(path) = tab.build() {
            window.paint_path(path, bg);
        }
    });
    // The front: a solid dark rounded rectangle from 28 %; swung, its top edge comes toward you.
    let theta = (16f32 * swing).to_radians();
    let hf = h - ft;
    let z = hf * theta.sin();
    let s = 420. / (420. - z);
    let top_y = y0 + h - hf * theta.cos() * s;
    let half_top = w / 2. * s;
    let (cxm, bottom) = (x0 + w / 2., y0 + h);
    let rt = r * s;
    let mut f = PathBuilder::fill();
    let pt = |x: f32, y: f32| point(px(x), px(y));
    let (tl, tr) = (cxm - half_top, cxm + half_top);
    let (bl, br) = (x0, x0 + w);
    f.move_to(pt(tl + rt, top_y));
    f.line_to(pt(tr - rt, top_y));
    f.curve_to(pt(tr, top_y + rt), pt(tr, top_y));
    f.line_to(pt(br, bottom - r));
    f.curve_to(pt(br - r, bottom), pt(br, bottom));
    f.line_to(pt(bl + r, bottom));
    f.curve_to(pt(bl, bottom - r), pt(bl, bottom));
    f.line_to(pt(tl, top_y + rt));
    f.curve_to(pt(tl + rt, top_y), pt(tl, top_y));
    f.close();
    if let Ok(path) = f.build() {
        window.paint_path(path, rgb(0x1c1c1c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_come_from_the_stored_colour_or_the_name() {
        assert_eq!(palette(Some("poster-4"), "x"), 4);
        assert_eq!(palette(Some("poster-10"), "x"), 4);
        assert_eq!(palette(None, "YouTube"), palette(None, "YouTube"));
        assert!(palette(None, "Music") < 6);
    }

    #[test]
    fn rule_sentences_read_like_the_sheet() {
        let site = Rule { host: Some("youtube.com".into()), media: None, origin: Origin::Inferred };
        assert_eq!(rule_sentence(Some(&site), ""), "Links from youtube.com save here.");
        let ty = Rule { host: None, media: Some(MediaType::Audio), origin: Origin::Explicit };
        assert_eq!(rule_sentence(Some(&ty), ""), "Every audio download saves here.");
        assert_eq!(rule_pill(&site), "youtube");
        assert!(rule_sentence(None, "").starts_with("Type a name"));
    }

    #[test]
    fn types_map_to_their_colours() {
        assert_eq!(type_of("mp4"), ("t-video", TYPE_VIDEO));
        assert_eq!(type_of("m4a").1, TYPE_AUDIO);
        assert_eq!(type_of("srt").1, TYPE_CAPTIONS);
        assert_eq!(type_of("pdf").0, "t-file");
        assert_eq!(fmt_size(47_300_000), ("47.3".into(), "MB".into()));
    }

    #[test]
    fn kinds_count_what_is_inside() {
        let d = std::env::temp_dir().join(format!("stash-kinds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for n in ["a.mp4", "b.mp4", "c.m4a", "d.txt"] {
            std::fs::write(d.join(n), b"x").unwrap();
        }
        assert_eq!(kinds_in(&d), "Video · Audio");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
