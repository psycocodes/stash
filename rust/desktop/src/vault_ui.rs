//! Vault, as the desktop mock-up draws it: the real folders and files in the base folder, with each
//! folder's rule and colour from the engine (`vault.json`). Folders are the classic shape: a gradient
//! sleeve with grain behind a solid dark front. Files are Line cards at folder size in their type
//! colour, over their picture when they have one. Right-click opens a menu. From 980 wide the Vault
//! sits on the left and the open folder on the right. Menus, dialogs and search are in
//! `vault_sheets`; the Rules page is in `rules_ui`.

use crate::queue_ui::RAIL;
use crate::theme::*;
use crate::ui::{Tap, StashApp, icon, picture, round, short};
use stash_engine::rules::{MediaType, Rule, Tree};
use stash_engine::vault::{FileEntry, FolderEntry, Listing};
use gpui::{
    Bounds, ClickEvent, ContentMask, Context, Div, FontWeight, Image, MouseButton, MouseDownEvent, ObjectFit, PathBuilder, Pixels, Stateful,
    Window, canvas, div, fill, img, linear_color_stop, linear_gradient, point, prelude::*, px, size,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

/// The four colour sets a folder can wear, five colours each (the mock-up's `GS`).
pub const SETS: [[[u32; 5]; 6]; 4] = [
    // Poster
    [
        [0x5aa0e0, 0xeaf4ff, 0xb9a8ff, 0x2d6fd6, 0x9fd8ff],
        [0x10304a, 0xd8b86a, 0xff5ab4, 0x0a1a2a, 0x3a8a7a],
        [0xff5a1e, 0xffb02e, 0xff3a8c, 0x5a1a8a, 0xff8a3e],
        [0xf0b030, 0xb8f06a, 0xff5a2e, 0x7fe0c0, 0xffd84a],
        [0x5a5aff, 0xe8d8ff, 0xff7ae0, 0x2a2ab0, 0xa8c8ff],
        [0xc03a2a, 0xffb08a, 0xff5ab4, 0x1a1410, 0xff3a2e],
    ],
    // Mist
    [
        [0x8fa3b8, 0xdfe7ee, 0xc9c2dc, 0x7d93a8, 0xb8cdd8],
        [0xa89a8c, 0xece2d6, 0xd8b8b0, 0x8f8274, 0xc8c0a8],
        [0x9aa89a, 0xe2ebdf, 0xbcd0c4, 0x7f907f, 0xd4dcc0],
        [0xa598b0, 0xebe4f0, 0xc8b4c8, 0x8a7d98, 0xb8c0d8],
        [0xb0a090, 0xf0e6da, 0xd4c0a0, 0x948472, 0xc8b8b8],
        [0x8aa0a8, 0xdde8ea, 0xb0c4c8, 0x728890, 0xc4ccd8],
    ],
    // Muted
    [
        [0x3e5468, 0x9fb4c6, 0x8e86ad, 0x2c3e52, 0x7a9cb0],
        [0x2c3a44, 0xa8987a, 0xa07890, 0x1e2a32, 0x5a7a72],
        [0x6a4a3e, 0xb89a72, 0xa87080, 0x3e2e38, 0x9a7a64],
        [0x5a5a3e, 0x9aa884, 0xa8806a, 0x6a8a80, 0xb0a070],
        [0x4a4a6a, 0xa8a0c0, 0xa08aa8, 0x34345a, 0x8a98b0],
        [0x5a3a38, 0xb09080, 0xa07888, 0x2a2220, 0x8a5a50],
    ],
    // Deep
    [
        [0x14202e, 0x3a5a7a, 0x3e3a62, 0x0c141e, 0x2a4a5a],
        [0x1a1e1a, 0x4a5a3e, 0x5a3a4a, 0x101210, 0x2e4a42],
        [0x22161a, 0x6a4a32, 0x5a2e44, 0x140c10, 0x4a3a2a],
        [0x141a22, 0x2e4a5a, 0x4a3a5a, 0x0a0e14, 0x3a5a52],
        [0x1c1628, 0x4a3e6a, 0x5a3a5a, 0x100c18, 0x36486a],
        [0x1e1414, 0x5a3a2e, 0x5a2e3a, 0x120c0c, 0x4a2e2a],
    ],
];
/// The names the sets are saved under, `poster-3` and so on.
pub const SET_NAMES: [&str; 4] = ["poster", "mist", "muted", "deep"];
/// The "Tinted" row of the colour picker.
pub const TINTS: [u32; 6] = [0xff5a4e, 0x7fa8ff, 0xff7ad9, 0x5fd39a, 0xffc466, 0xb08cff];
/// The sort menu: its label, and the word in "Sorted by …".
pub const SORTS: [(&str, &str); 5] = [("Newest", "newest"), ("Oldest", "oldest"), ("Name A–Z", "name"), ("Largest", "largest"), ("Type", "type")];
const ROOT_CHIPS: [&str; 5] = ["All", "Video", "Audio", "GIF", "Playlists"];
const FOLDER_CHIPS: [&str; 4] = ["All", "Folders", "Video", "Audio"];

/// Where each colour blob sits in the blurred layer (`--x1..--y4`) and its size.
const BLOBS: [(f32, f32, f32, f32); 4] = [(0.28, 0.30, 0.45, 0.55), (0.74, 0.26, 0.50, 0.60), (0.70, 0.78, 0.55, 0.65), (0.22, 0.78, 0.45, 0.55)];
/// Front starts at 28 % of the height; corners 30 at 155 px (front radius 18).
const FRONT_TOP: f32 = 0.28;
const CORNER: f32 = 30.;
const GAP: f32 = 23.;
pub const SIDE: f32 = 27.;
pub const TOP: f32 = 22.;
/// From this window width the open folder sits beside the Vault, which is then this wide.
pub const SPLIT: f32 = 980.;
pub const LIST_W: f32 = 420.;

/// A file type: its line icon and colour (DESIGN.md type colours).
pub fn type_of(ext: &str) -> (&'static str, u32) {
    MediaType::of_extension(ext).map_or(("t-file", T2), media_look)
}

pub fn media_look(m: MediaType) -> (&'static str, u32) {
    match m {
        MediaType::Video => ("t-video", TYPE_VIDEO),
        MediaType::Audio => ("t-audio", TYPE_AUDIO),
        MediaType::Photo => ("t-photo", TYPE_PHOTO),
        MediaType::Gif => ("t-gif", TYPE_GIF),
        MediaType::Playlist => ("t-playlist", TYPE_PLAYLIST),
        MediaType::Captions => ("t-captions", TYPE_CAPTIONS),
    }
}

pub fn type_word(m: Option<MediaType>) -> &'static str {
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

pub fn name_hash(name: &str) -> u32 {
    name.bytes().fold(7u32 * 977 + 1, |a, c| a.wrapping_mul(31).wrapping_add(c as u32))
}

/// `b` moved `k` of the way to `a`.
fn mix(b: u32, a: u32, k: f32) -> u32 {
    let c = mix3(hex3(b), hex3(a), k);
    c.iter().fold(0, |n, &v| n << 8 | (v.round() as u32).min(255))
}

/// A folder's five colours: the stored one (`poster-3`, `tint-ff5a4e`, `kind-video`), or a Poster
/// set picked by its name.
pub fn colours(colour: Option<&str>, name: &str) -> [u32; 5] {
    let stored = colour.and_then(|c| c.split_once('-')).and_then(|(set, v)| match set {
        "tint" => u32::from_str_radix(v, 16).ok().filter(|_| v.len() == 6).map(|t| {
            [mix(0x1a1a1a, t, 0.45), mix(0xffffff, t, 0.55), mix(0x888888, t, 0.60), mix(0x000000, t, 0.50), mix(0xffffff, t, 0.75)]
        }),
        "kind" => MediaType::parse(v).map(|m| {
            let c = media_look(m).1;
            [mix(0x121212, c, 0.32), mix(0xffffff, c, 0.60), c, mix(0x000000, c, 0.55), mix(0xffb02e, c, 0.65)]
        }),
        _ => SET_NAMES.iter().position(|s| *s == set).map(|i| SETS[i][v.parse::<usize>().unwrap_or(0) % 6]),
    });
    stored.unwrap_or(SETS[0][(name_hash(name) % 6) as usize])
}

/// The sentence the rule dialog and New folder show.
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

/// One thing in the grid.
pub enum Cell<'a> {
    Folder(&'a FolderEntry),
    File(&'a FileEntry),
}

impl Cell<'_> {
    pub fn name(&self) -> &str {
        match self {
            Cell::Folder(f) => &f.name,
            Cell::File(f) => &f.name,
        }
    }
}

/// What the grid shows: filtered by the chip, then sorted. `kinds` says what each folder holds,
/// `times` when it last changed.
pub fn arrange<'a>(l: &'a Listing, chip: &str, sort: u8, folders_first: bool, kinds: &HashMap<String, String>, times: &HashMap<String, u64>) -> Vec<Cell<'a>> {
    let want = match chip {
        "Video" => Some(MediaType::Video),
        "Audio" => Some(MediaType::Audio),
        "GIF" => Some(MediaType::Gif),
        "Playlists" => Some(MediaType::Playlist),
        _ => None,
    };
    let folders = l.folders.iter().filter(|f| match want {
        None => true,
        Some(m) => f.rule.as_ref().and_then(|r| r.media) == Some(m) || kinds.get(&f.path).is_some_and(|k| k.contains(type_word(Some(m)))),
    });
    let files = l.files.iter().filter(|f| chip != "Folders" && (want.is_none() || f.media == want));
    let mut out: Vec<Cell> = folders.map(Cell::Folder).chain(files.map(Cell::File)).collect();
    let time = |c: &Cell| match c {
        Cell::Folder(f) => times.get(&f.path).copied().unwrap_or(0),
        Cell::File(f) => f.modified,
    };
    let bytes = |c: &Cell| match c {
        Cell::Folder(f) => f.size,
        Cell::File(f) => f.size,
    };
    let kind = |c: &Cell| match c {
        Cell::Folder(_) => "",
        Cell::File(f) => type_word(f.media),
    };
    let name = |c: &Cell| c.name().to_lowercase();
    out.sort_by(|a, b| {
        let first = if folders_first { matches!(b, Cell::Folder(_)).cmp(&matches!(a, Cell::Folder(_))) } else { std::cmp::Ordering::Equal };
        first.then_with(|| match sort {
            0 => time(b).cmp(&time(a)),
            1 => time(a).cmp(&time(b)),
            3 => bytes(b).cmp(&bytes(a)),
            4 => kind(a).cmp(kind(b)),
            _ => std::cmp::Ordering::Equal,
        })
        .then_with(|| name(a).cmp(&name(b)))
    });
    out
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

pub struct VaultUi {
    /// The folder shown, below the base folder (`""` is the Vault itself).
    pub rel: String,
    pub listing: Result<Listing, String>,
    pub root: Listing,
    /// Kinds of file inside each folder ("Video · Audio"), by its path.
    pub kinds: HashMap<String, String>,
    /// When each folder last changed, by its path.
    pub times: HashMap<String, u64>,
    /// Small pictures of files, by path and change time; `None` while it loads or when there is none.
    pub thumbs: HashMap<(String, u64), Option<Arc<Image>>>,
    pub tree: Tree,
    pub appear: Option<Instant>,
    /// When a folder was opened or left, and whether that was deeper.
    pub opened: Option<(Instant, bool)>,
    pub hover: Option<(String, Instant, bool)>,
    pub press: Option<(String, Instant)>,
    pub chip: &'static str,
    pub root_chip: &'static str,
    /// The empty Vault's drawing has been moving since this.
    pub empty_since: Instant,
    pub over: crate::vault_sheets::Over,
    pub rules: Option<crate::rules_ui::RulesUi>,
}

impl Default for VaultUi {
    fn default() -> Self {
        VaultUi {
            rel: String::new(),
            listing: Ok(Listing::default()),
            root: Listing::default(),
            kinds: Default::default(),
            times: Default::default(),
            thumbs: Default::default(),
            tree: Tree::default(),
            appear: None,
            opened: None,
            hover: None,
            press: None,
            chip: "All",
            root_chip: "All",
            empty_since: Instant::now(),
            over: Default::default(),
            rules: None,
        }
    }
}

impl VaultUi {
    pub fn close_overlays(&mut self) {
        self.over.clear();
        self.press = None;
    }

    /// Something on the page is still on its way.
    fn moving(&self) -> bool {
        let within = |t: Instant, s: f32| t.elapsed().as_secs_f32() < s;
        self.appear.is_some_and(|t| within(t, 0.85))
            || self.opened.is_some_and(|(t, _)| within(t, 0.36))
            || self.press.as_ref().is_some_and(|(_, t)| within(*t, 0.36))
            || self.hover.as_ref().is_some_and(|(_, t, _)| within(*t, 0.36))
    }
}

impl StashApp {
    // shortcut: lists on the UI thread; move to background_spawn if very large folders stutter.
    pub fn refresh_vault(&mut self, cx: &mut Context<Self>) {
        let (Ok(core), Some(base)) = (self.core.clone(), self.out_dir()) else { return };
        let tree = core.engine.folders();
        let listing = stash_engine::vault::list(&base, &self.vault.rel, &tree);
        if listing.is_err() && !self.vault.rel.is_empty() {
            self.vault.rel.clear();
            return self.refresh_vault(cx);
        }
        self.vault.root = stash_engine::vault::list(&base, "", &tree).unwrap_or_default();
        let (mut kinds, mut times, mut wanted) = (HashMap::new(), HashMap::new(), Vec::new());
        let lists = std::iter::once(&self.vault.root).chain(listing.iter());
        for l in lists {
            for f in &l.folders {
                let dir = base.join(&f.path);
                kinds.insert(f.path.clone(), kinds_in(&dir));
                let changed = std::fs::metadata(&dir).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
                times.insert(f.path.clone(), changed.map_or(0, |d| d.as_secs()));
            }
            for f in l.files.iter().filter(|f| f.media.is_some()) {
                let key = (f.path.clone(), f.modified);
                if !self.vault.thumbs.contains_key(&key) {
                    self.vault.thumbs.insert(key.clone(), None);
                    wanted.push(key);
                }
            }
        }
        (self.vault.kinds, self.vault.times) = (kinds, times);
        self.vault.listing = listing;
        self.vault.tree = tree;
        if !wanted.is_empty() {
            // One after another: a folder full of video would otherwise start an ffmpeg per file.
            cx.spawn(async move |this, cx| {
                for key in wanted {
                    let (core, path) = (core.clone(), base.join(&key.0));
                    let bytes = cx.background_spawn(async move { core.engine.thumb_file(&path, core.ffmpeg.as_deref()) }).await;
                    let Some(i) = bytes.and_then(picture) else { continue };
                    let kept = this.update(cx, |app, cx| {
                        app.vault.thumbs.insert(key, Some(Arc::new(i)));
                        cx.notify();
                    });
                    if kept.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        cx.notify();
    }

    pub fn open_folder(&mut self, rel: String, cx: &mut Context<Self>) {
        let deeper = rel.len() > self.vault.rel.len();
        self.vault.rel = rel;
        self.vault.chip = "All";
        self.vault.opened = Some((Instant::now(), deeper));
        self.vault.appear = Some(Instant::now());
        self.vault.close_overlays();
        self.refresh_vault(cx);
    }

    pub fn page_vault(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.vault.rules.is_some() {
            return self.page_rules(w, window, cx);
        }
        let still = self.reduce_motion();
        if let Err(e) = &self.vault.listing {
            return div().size_full().pl(px(RAIL + SIDE)).pt(px(40.)).text_color(rgb(RED_SOFT)).child(e.clone());
        }
        let empty = self.vault.root.folders.is_empty() && self.vault.root.files.is_empty() && self.vault.rel.is_empty();
        let bare = !self.vault.rel.is_empty() && self.vault.listing.as_ref().is_ok_and(|l| l.folders.is_empty() && l.files.is_empty());
        if !still && (self.vault.moving() || ((empty || bare) && window.is_visible())) {
            window.request_animation_frame();
        }
        let area = w - RAIL;
        if empty {
            let header = self.vault_header(true, true, area, cx);
            let glyph = crate::glyph::empty(crate::glyph::Glyph::Peek, self.vault.empty_since, still);
            return div()
                .size_full()
                .relative()
                .pl(px(RAIL))
                .child(div().absolute().top_0().left(px(RAIL)).right_0().bottom_0().child(glyph))
                .child(div().relative().px(px(SIDE)).pt(px(TOP)).child(header));
        }
        if w >= SPLIT {
            let list = self.vault_pane(true, LIST_W, S1, w, cx);
            let right = area - LIST_W;
            let pane = div().flex_1().h_full().bg(rgb(PANE)).rounded_tl(px(22.));
            let pane = match self.vault.rel.is_empty() {
                true => pane.flex().items_center().justify_center().child(line("Pick a folder to see it here.")),
                false => pane.child(self.vault_pane(false, right, PANE, w, cx)),
            };
            return div().size_full().flex().pl(px(RAIL)).child(div().w(px(LIST_W)).h_full().flex_none().child(list)).child(pane);
        }
        let _ = h;
        let root = self.vault.rel.is_empty();
        let page = self.vault_pane(root, area, S1, w, cx);
        // One pane: a folder slides in from the right, and the way back from the left.
        let (mut x, mut a) = (0., 1.);
        if let Some((at, deeper)) = self.vault.opened.filter(|_| !still) {
            let t = at.elapsed().as_secs_f32();
            if deeper {
                let k = (t / 0.34).min(1.);
                (x, a) = (28. * (1. - ease_in(k)), ease_in(k));
            } else {
                let k = (t / 0.26).min(1.);
                (x, a) = (-28. * (1. - leave(k)), leave(k));
            }
        }
        div().size_full().pl(px(RAIL)).child(div().size_full().relative().left(px(x)).opacity(a).child(page))
    }

    /// The title and its round buttons: the Vault's own, or the open folder's.
    fn vault_header(&mut self, root: bool, empty: bool, width: f32, cx: &mut Context<Self>) -> Div {
        let here = self.vault.rel.clone();
        // The right edge of this pane, where the sort menu hangs from.
        let btn = |id: &'static str, ic: &str, label: &str| round(id, ic, label, 42.);
        let right = move |this: &StashApp, window: &Window| {
            let w = f32::from(window.viewport_size().width);
            if this.vault.rel.is_empty() || w < SPLIT || !root { RAIL + width - SIDE + if !root && w >= SPLIT { LIST_W } else { 0. } } else { RAIL + LIST_W - SIDE }
        };
        let sort = btn(if root { "v-sort" } else { "f-sort" }, "sort", "Sort").on_tap(cx.listener(move |this, _: &ClickEvent, window, cx| {
            let x = right(this, window);
            this.open_sort_menu(x, cx);
        }));
        let search = btn(if root { "v-search" } else { "f-search" }, "search", "Search").on_tap(cx.listener(|this, _: &ClickEvent, window, cx| this.open_search(window, cx)));
        let bar = div().flex().items_center().gap(px(10.)).h(px(44.));
        if root {
            return bar
                .child(div().flex_1().text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).child("Vault"))
                .child(btn("v-new", "plus", "New folder").on_tap(cx.listener(|this, _: &ClickEvent, window, cx| this.open_folder_dialog(None, window, cx))))
                .child(btn("v-rules", "rules", "Rules").on_tap(cx.listener(|this, _: &ClickEvent, window, cx| this.open_rules(window, cx))))
                .when(!empty, |d| d.child(sort))
                .child(search);
        }
        let up = here.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
        let crumb = up.rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or("Vault").to_uppercase();
        bar.child(btn("f-back", "back", "Back").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_folder(up.clone(), cx))))
            .child(div().flex_1().min_w_0().truncate().font_family(MONO).text_size(px(11.)).text_color(rgb(T3)).child(format!("{crumb} ›")))
            .child(btn("f-more", "more", "Edit folder").on_tap(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_folder_dialog(Some(here.clone()), window, cx))))
            .child(sort)
            .child(search)
    }

    /// One scrolling side: header, what it holds, chips and the grid.
    fn vault_pane(&mut self, root: bool, width: f32, bg: u32, w: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let listing = match (root, &self.vault.listing) {
            (false, Ok(l)) => l.clone(),
            _ => self.vault.root.clone(),
        };
        let chip = if root { self.vault.root_chip } else { self.vault.chip };
        let (sort, folders_first) = self.core.as_ref().map(|c| c.settings.lock().unwrap()).map(|s| (s.vault_sort.min(4), s.folders_first)).unwrap_or((0, true));
        let header = self.vault_header(root, false, width, cx);
        let items: usize = listing.folders.iter().map(|f| f.items).sum::<usize>() + listing.files.len();
        let bytes: u64 = listing.folders.iter().map(|f| f.size).sum::<u64>() + listing.files.iter().map(|f| f.size).sum::<u64>();
        let plural = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
        let here = self.vault.rel.clone();
        let rule = (!root).then(|| self.vault.tree.folders.iter().find(|f| self.vault.tree.path(f.id).is_some_and(|p| p.eq_ignore_ascii_case(&here))).and_then(|f| f.rule.clone())).flatten();
        let summary = if root {
            format!("{} · {} · {}", plural(listing.folders.len(), "folder"), plural(items, "item"), crate::queue::bytes(bytes))
        } else {
            let how = match &rule {
                Some(Rule { host: Some(h), .. }) => format!("auto · {h}"),
                Some(Rule { media: Some(m), .. }) => format!("auto · every {}", m.word()),
                _ => "moved by hand".into(),
            };
            format!("{} · {how}", plural(items, "item"))
        };
        let summary = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .font_family(MONO)
            .text_color(rgb(T3))
            .child(div().flex_1().min_w_0().truncate().text_size(px(11.)).child(summary))
            .child(div().flex_none().text_size(px(10.)).child(format!("Sorted by {}", SORTS[sort as usize].1)));
        let title = (!root).then(|| div().mt(px(8.)).text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).truncate().child(here.rsplit('/').next().unwrap_or(&here).to_string()));
        let names: &[&str] = if root { &ROOT_CHIPS } else { &FOLDER_CHIPS };
        let bare = listing.folders.is_empty() && listing.files.is_empty();
        let chips = (!bare).then(|| {
            div().flex().gap(px(6.)).mt(px(12.)).children(names.iter().map(|&name| {
                let on = chip == name;
                div()
                    .id(SharedId::from(format!("chip-{}-{name}", root as u8)))
                    .role(gpui::Role::Button)
                    .h(px(30.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .rounded(px(15.))
                    .bg(rgb(if on { TEXT } else { 0x1a1a1a }))
                    .text_color(rgb(if on { 0x111111 } else { T2 }))
                    .text_size(px(12.5))
                    .cursor_pointer()
                    .child(name)
                    .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if root {
                            this.vault.root_chip = name;
                        } else {
                            this.vault.chip = name;
                        }
                        cx.notify();
                    }))
            }))
        });
        let cells = arrange(&listing, chip, sort, folders_first, &self.vault.kinds, &self.vault.times);
        let cols = ((width - 2. * SIDE + GAP) / (155. + GAP)).floor().clamp(2., 6.);
        let fw = ((width - 2. * SIDE - GAP * (cols - 1.)) / cols).floor();
        let still = self.reduce_motion();
        let appear = self.vault.appear.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        let content = if bare {
            div().h(px(420.)).child(crate::glyph::empty(crate::glyph::Glyph::Folder, self.vault.empty_since, self.reduce_motion()))
        } else if cells.is_empty() {
            let what = match chip {
                "Folders" => "folders",
                "Video" => "video",
                "Audio" => "audio",
                "GIF" => "GIFs",
                _ => "playlists",
            };
            div().pt(px(48.)).flex().justify_center().child(line(&format!("No {what} here.")))
        } else {
            let mut grid = div().flex().flex_wrap().gap(px(GAP));
            for (i, c) in cells.iter().enumerate() {
                // Each comes 50 ms after the one before, at most six steps.
                let k = if still { 1. } else { ((appear - i.min(6) as f32 * 0.05) / 0.5).clamp(0., 1.) };
                let cell = match c {
                    Cell::Folder(f) => self.folder_cell(f, fw, bg, cx),
                    Cell::File(f) => self.file_card(f, fw, cx),
                };
                grid = grid.child(div().w(px(fw)).relative().top(px(12. * (1. - ease_in(k)))).opacity(ease_in(k)).child(cell));
            }
            grid
        };
        let _ = w;
        div()
            .id(if root { "vault-root" } else { "vault-folder" })
            .size_full()
            .overflow_y_scroll()
            .px(px(SIDE))
            .pt(px(TOP))
            .pb(px(32.))
            .child(header)
            .children(title)
            .child(summary.mt(px(if root { 10. } else { 2. })))
            .children(chips)
            .child(content.mt(px(14.)))
    }

    /// A folder as it looks: the sleeve, the front and its words. The New folder dialog shows one too.
    pub fn folder_face(&mut self, f: &FolderEntry, fw: f32, bg: u32) -> Div {
        let k = fw / 155.;
        let fh = (fw * 0.86).round();
        let pal = colours(f.colour.as_deref(), &f.name);
        let blobs: Vec<_> = pal[1..].iter().map(|c| self.art.blob(*c)).collect();
        let grain = self.art.grain.clone();
        let path = f.path.clone();
        let held = self.vault.over.menu_on(&path);
        let still = self.reduce_motion();
        // Press, hover or menu: the front swings open 16° on its bottom edge and the card rises 4 px (350 ms).
        let swing = {
            let pressed = self.vault.press.as_ref().filter(|(p, _)| *p == path).map(|(_, at)| at.elapsed().as_secs_f32());
            let hover = self.vault.hover.as_ref().filter(|(p, _, _)| *p == path).map(|(_, at, on)| (at.elapsed().as_secs_f32(), *on));
            match (pressed, hover) {
                _ if still => (held || pressed.is_some()) as u8 as f32,
                _ if held => 1.,
                (Some(e), _) => ease_in((e / 0.35).min(1.)),
                (None, Some((e, true))) => ease_in((e / 0.35).min(1.)),
                (None, Some((e, false))) => 1. - ease_in((e / 0.35).min(1.)),
                _ => 0.,
            }
        };
        let hash = name_hash(&f.name);
        let (angle, phase) = ((hash % 360) as f32, (hash % 16) as f32);
        let art = canvas(move |_, _, _| (), move |b, _, window, _| paint_folder(b, k, &pal, &blobs, &grain, angle, phase, swing, bg, window))
            .absolute()
            .top_0()
            .left_0()
            .size_full();
        let ft = fh * FRONT_TOP;
        let side = 12. * k;
        let fs = |v: f32| px(v * k);
        let kind = self.vault.kinds.get(&f.path).cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| match f.rule.as_ref().and_then(|r| r.media) {
            Some(m) => type_word(Some(m)).to_string(),
            None => "Folder".into(),
        });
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
                .child(div().truncate().child(r.label()))
        });
        div()
            .relative()
            .w(px(fw))
            .h(px(fh))
            .child(art)
            .child(div().absolute().left(px(side)).top(px(ft + 8. * k - lift)).max_w(px(fw * 0.62)).truncate().text_size(fs(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(0xecebe6)).child(f.name.clone()))
            .child(div().absolute().left(px(side)).top(px(ft + 24. * k - lift)).max_w(px(fw * 0.62)).truncate().text_size(fs(9.)).text_color(rgb(0x9a9a96)).child(kind))
            .child(
                div()
                    .absolute()
                    .left(px(side))
                    .bottom(px(10. * k))
                    .flex()
                    .items_end()
                    .gap(px(3. * k))
                    .child(div().text_size(fs(20.)).line_height(fs(22.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(format!("{:02}", f.items)))
                    .child(div().text_size(fs(9.)).mb(px(3. * k)).text_color(rgb(0xb5b5b0)).child("items")),
            )
            .child(div().absolute().right(px(side)).bottom(px(12. * k)).font_family(MONO).text_size(fs(9.)).font_weight(FontWeight::MEDIUM).text_color(rgb(0xb5b5b0)).child(crate::queue::bytes(f.size)))
            .children(pill)
    }

    pub fn folder_cell(&mut self, f: &FolderEntry, fw: f32, bg: u32, cx: &mut Context<Self>) -> Stateful<Div> {
        let entry = f.clone();
        let (pressed, open, hovered) = (f.path.clone(), f.path.clone(), f.path.clone());
        self.folder_face(f, fw, bg)
            .id(SharedId::from(format!("folder-{}", f.path)))
            .role(gpui::Role::Button)
            .aria_label(format!("{}, folder, {} items", f.name, f.items))
            .cursor_pointer()
            .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                this.vault.hover = Some((hovered.clone(), Instant::now(), *on));
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                this.vault.press = Some((pressed.clone(), Instant::now()));
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| this.open_folder_menu(&entry, e.position, cx)))
            .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_folder(open.clone(), cx)))
    }

    /// A file as a Line card at folder size, over its picture when it has one.
    fn file_card(&mut self, f: &FileEntry, fw: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let k = fw / 155.;
        let fh = (fw * 0.86).round();
        let fs = |v: f32| px(v * k);
        let r = px(CORNER * k * 0.6);
        let (glyph, tc) = type_of(&f.ext);
        let (n, unit) = fmt_size(f.size);
        let full = self.out_dir().unwrap_or_default().join(&f.path);
        let thumb = self.vault.thumbs.get(&(f.path.clone(), f.modified)).cloned().flatten();
        let side = 12. * k;
        let mut card = div()
            .id(SharedId::from(format!("file-{}", f.path)))
            .role(gpui::Role::Button)
            .aria_label(f.name.clone())
            .relative()
            .w(px(fw))
            .h(px(fh))
            .rounded(r)
            .overflow_hidden()
            .cursor_pointer()
            .bg(linear_gradient(180., linear_color_stop(rgb(0x1d1d1d), 0.), linear_color_stop(rgb(0x161616), 1.)))
            .shadow(vec![hairline(rgba_a(0xffffff, 0.07))]);
        let pictured = thumb.is_some();
        if let Some(t) = thumb {
            // Dark at the top and the bottom, so the words read on any picture.
            let shade = |from: f32, to: f32| linear_gradient(180., linear_color_stop(rgba_a(0, from), 0.), linear_color_stop(rgba_a(0, to), 1.));
            // Whole pixels, or a bright line shows where the two halves meet.
            let half = (fh / 2.).round();
            card = card
                .child(img(t).absolute().top_0().left_0().size_full().rounded(r).object_fit(ObjectFit::Cover))
                .child(div().absolute().top_0().left_0().w_full().h(px(half)).rounded_t(r).bg(shade(0.87, 0.27)))
                .child(div().absolute().bottom_0().left_0().w_full().h(px(fh.round() - half)).rounded_b(r).bg(shade(0.27, 0.87)));
        }
        card = card
            .child(div().absolute().top_0().left(px(fw * 0.24)).right(px(fw * 0.24)).h(px(2.)).rounded_b(px(2.)).bg(rgba_a(tc, 0.85)))
            .child(
                div()
                    .absolute()
                    .left(px(side))
                    .top(px(12. * k))
                    .right(px(44. * k))
                    .child(div().text_size(fs(12.5)).font_weight(FontWeight::MEDIUM).truncate().child(f.name.clone()))
                    .when(!pictured, |d| d.child(div().text_size(fs(9.)).text_color(rgb(0x9a9a96)).child(type_word(f.media)))),
            )
            .child(div().absolute().right(px(side)).top(px(12. * k)).child(icon(glyph, 22. * k, tc)))
            .child(
                div()
                    .absolute()
                    .left(px(side))
                    .bottom(px(10. * k))
                    .flex()
                    .items_end()
                    .gap(px(3. * k))
                    .child(div().text_size(fs(20.)).line_height(fs(22.)).font_weight(FontWeight::SEMIBOLD).child(n))
                    .child(div().text_size(fs(9.)).mb(px(3. * k)).text_color(rgb(0xb5b5b0)).child(unit)),
            )
            .child(div().absolute().right(px(side)).bottom(px(12. * k)).font_family(MONO).text_size(fs(9.)).font_weight(FontWeight::SEMIBOLD).text_color(rgba_a(tc, 0.9)).child(short(&f.ext.to_uppercase(), 5)));
        let (rel, name) = (f.path.clone(), f.name.clone());
        card.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| this.open_file_menu(rel.clone(), name.clone(), e.position, cx)))
            .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_file(&full, cx)))
    }

    pub fn open_file(&mut self, full: &std::path::Path, cx: &mut Context<Self>) {
        if full.exists() {
            cx.open_with_system(full)
        } else {
            self.say("The file is no longer there", true)
        }
        cx.notify();
    }
}

pub type SharedId = gpui::SharedString;

/// A one-line note in the middle of an empty space.
pub fn line(text: &str) -> Div {
    div().text_size(px(14.)).text_color(rgb(T3)).child(text.to_string())
}

/// One folder: the sleeve (clipped to the classic back shape), grain, and the solid front.
/// `swing` 0..1 opens the front 16° on its bottom edge (perspective 420 px) and lifts the card 4 px.
/// `phase` places the colours; they do not drift, so an idle Vault asks for no frames.
#[allow(clippy::too_many_arguments)]
fn paint_folder(b: Bounds<Pixels>, k: f32, pal: &[u32; 5], blobs: &[Arc<gpui::RenderImage>], grain: &Arc<gpui::RenderImage>, angle0: f32, phase: f32, swing: f32, behind: u32, window: &mut Window) {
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
        // The blurred layer, turned, scaled and nudged by the folder's own phase.
        let u = (phase / (16. / 3.)).rem_euclid(2.);
        let u = if u > 1. { 2. - u } else { u };
        let (rot, sc, dx, dy) = (60. * u, 1. + 0.16 * (1. - (2. * u - 1.).abs()), 0.05 - 0.09 * u, -0.04 + 0.09 * u);
        let ang = (angle0 + rot).to_radians();
        // The layer is the card inset by −25 % on every side.
        let (lw, lh) = (w * 1.5 * sc, h * 1.5 * sc);
        let (lcx, lcy) = (x0 + w / 2. + dx * w, by + h / 2. + dy * h);
        for (i, (bx, byy, rx, ry)) in BLOBS.iter().enumerate() {
            let Some(blob) = blobs.get(i) else { continue };
            let (ox, oy) = ((bx - 0.5) * lw, (byy - 0.5) * lh);
            let (cx, cy) = (lcx + ox * ang.cos() - oy * ang.sin(), lcy + ox * ang.sin() + oy * ang.cos());
            // blur(7k) softens the blob edge a little further.
            let (ex, ey) = (rx * lw + 7. * k, ry * lh + 7. * k);
            let bb = Bounds { origin: point(px(cx - ex), px(cy - ey)), size: size(px(ex * 2.), px(ey * 2.)) };
            let _ = window.paint_image(bb, bb, Default::default(), blob.clone(), 0, false);
        }
        // Grain: the 140 px tile at half size, for the mock-up's fine specks.
        let gs = 70. * k;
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
        let bg = rgb(behind);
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
    fn colours_come_from_the_stored_name_or_the_folder() {
        assert_eq!(colours(Some("poster-4"), "x"), SETS[0][4]);
        assert_eq!(colours(Some("deep-10"), "x"), SETS[3][4]);
        assert_eq!(colours(Some("tint-ff0000"), "x")[0], mix(0x1a1a1a, 0xff0000, 0.45));
        assert_eq!(colours(Some("kind-audio"), "x")[2], TYPE_AUDIO);
        assert_eq!(colours(Some("nonsense-1"), "Music"), colours(None, "Music"));
        assert_eq!(mix(0x000000, 0xffffff, 0.5), 0x808080);
    }

    #[test]
    fn rule_sentences_read_like_the_dialog() {
        use stash_engine::rules::Origin;
        let site = Rule { host: Some("youtube.com".into()), media: None, origin: Origin::Inferred };
        assert_eq!(rule_sentence(Some(&site), ""), "Links from youtube.com save here.");
        let ty = Rule { host: None, media: Some(MediaType::Audio), origin: Origin::Explicit };
        assert_eq!(rule_sentence(Some(&ty), ""), "Every audio download saves here.");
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
    fn the_grid_filters_and_sorts() {
        let folder = |name: &str, size| FolderEntry { name: name.into(), path: name.into(), items: 1, size, id: None, rule: None, colour: None };
        let file = |name: &str, ext: &str, size, modified| FileEntry { name: name.into(), path: name.into(), ext: ext.into(), media: MediaType::of_extension(ext), size, modified };
        let l = Listing { path: String::new(), folders: vec![folder("Tunes", 5), folder("art", 9)], files: vec![file("b.mp4", "mp4", 7, 20), file("a.m4a", "m4a", 3, 30)] };
        let kinds = HashMap::from([("Tunes".to_string(), "Audio".to_string())]);
        let times = HashMap::from([("Tunes".to_string(), 1u64), ("art".to_string(), 40)]);
        let names = |chip, sort, first| arrange(&l, chip, sort, first, &kinds, &times).iter().map(|c| c.name().to_string()).collect::<Vec<_>>();
        assert_eq!(names("All", 0, true), ["art", "Tunes", "a.m4a", "b.mp4"]);
        assert_eq!(names("All", 0, false), ["art", "a.m4a", "b.mp4", "Tunes"]);
        assert_eq!(names("All", 2, false), ["a.m4a", "art", "b.mp4", "Tunes"]);
        assert_eq!(names("All", 3, false), ["art", "b.mp4", "Tunes", "a.m4a"]);
        assert_eq!(names("Audio", 0, true), ["Tunes", "a.m4a"]);
        assert_eq!(names("Folders", 1, true), ["Tunes", "art"]);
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
