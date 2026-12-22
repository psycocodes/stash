//! Home: the arrow with its travelling ripple over a dot grid, and one bar at the bottom. No name
//! on the page. A link typed or pasted into the bar is read in place (the card above it); `stash`
//! queues every link and opens the Queue. Values: docs/BUILD-REQUIREMENTS.md "Home" and
//! docs/UX-GUIDE.md sections 2 and 3.

use crate::field::Key;
use crate::queue::trouble;
use crate::theme::*;
use crate::ui::{StashApp, Tab, icon, picture};
use download_engine::{ErrorCode, Options};
use download_engine::links::{extract_links, other_links};
use download_engine::rules::MediaType;
use gpui::{
    Bounds, ClickEvent, Context, Div, FontWeight, KeyDownEvent, ObjectFit, Task, Window, canvas, div, fill, img, point,
    prelude::*, px, size,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The arrow on Home's 5 x 6 grid of squares, `[column, row]`.
pub const ARROW: [(i32, i32); 10] = [(2, 0), (2, 1), (2, 2), (0, 3), (2, 3), (4, 3), (1, 4), (2, 4), (3, 4), (2, 5)];
/// Dot pitch, the arrow's squares (150 % of 95 % of a pitch) and how far the resting dots reach.
pub const PITCH: f32 = 16.;
const CELL: f32 = PITCH * 0.95 * 1.5;
const REACH: f32 = 260.;
const BLOOM_S: f32 = 1.8;
/// The coin opening into Home.
const OPEN_S: f32 = 0.78;
// The picked ripple (`rD=10 rI=47 rW=52 rB=150 rR=460 rT=3.8 rE=2 rG=50`).
const REST: f32 = 0.10;
const BRIGHT: f32 = 0.47;
const WIDTH: f32 = 52.;
const BEHIND: f32 = 1.5;
const TRAVEL: f32 = 460.;
const LIFE: f32 = 3.8;
const EVERY: f32 = 2.;
const GROW: f32 = 0.5;
/// One run of light down the arrow, and when it reaches the tip.
const LAP: f32 = 1. / 0.45;
const TIP: f32 = 0.3 / 0.45;
/// The bar: 61 high, 620 wide at most, 44 above the bottom, centred right of the rail.
const BAR_H: f32 = 61.;
const BAR_UP: f32 = 44.;

pub enum Probe {
    Idle,
    Loading(String),
    Ready(String, Box<download_engine::Probe>),
    Failed(String, String),
}

pub struct Home {
    /// Options for the next stash: the remembered preferences.
    pub draft: Options,
    /// When the bloom began (it plays once, straight out of onboarding).
    pub bloom: Instant,
    /// The coin it grows out of then.
    pub from: Option<From>,
    /// Links on the clipboard, offered in the bar.
    pub clip: Vec<String>,
    /// The clipboard links already used, so they are not offered again.
    pub clip_seen: Vec<String>,
    /// "Whole playlist" chosen for a `watch?v=..&list=..` link.
    pub whole: bool,
    /// A sentence by the bar, when pressing `stash` could not do anything.
    pub note: Option<String>,
    pub probe: Probe,
    /// When the preview card appeared.
    since: Instant,
    probe_task: Option<Task<()>>,
    thumb_task: Option<Task<()>>,
}

impl Home {
    pub fn new(draft: Options) -> Home {
        // Every other launch starts at rest: the bloom belongs to the first run.
        Home { draft, bloom: Instant::now() - Duration::from_secs(60), from: None, clip: vec![], clip_seen: vec![], whole: false, note: None, probe: Probe::Idle, since: Instant::now(), probe_task: None, thumb_task: None }
    }
}

pub fn button_label(links: usize) -> String {
    if links > 1 { format!("stash {links} links") } else { "stash".into() }
}

/// A single link that is both one video and a list, so the person can pick.
pub fn video_in_list(url: &str) -> bool {
    url.contains("list=") && (url.contains("watch?v=") || url.contains("&v=") || url.contains("youtu.be/"))
}

/// One dot of the field, or one square of the arrow.
pub struct Dot {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub c: [f32; 3],
    pub a: f32,
    pub square: bool,
}

/// The waves on screen `t` seconds into the idle: distance from the arrow and strength. One leaves
/// each time the light reaches the tip, every `EVERY` runs.
pub fn waves(t: f32) -> Vec<(f32, f32)> {
    let mut out = vec![];
    let mut b = ((t - TIP) / (EVERY * LAP)).floor();
    while b >= 0. {
        let k = (t - TIP - b * EVERY * LAP) / LIFE;
        if k >= 1. {
            break;
        }
        out.push((TRAVEL * (1. - (1. - k).powf(1.6)), sm(0., 0.12, k) * (1. - k).powf(1.3) * BRIGHT));
        b -= 1.;
    }
    out
}

/// How strongly the waves light a dot `d` from the arrow.
pub fn light(d: f32, waves: &[(f32, f32)]) -> f32 {
    waves.iter().fold(0., |best: f32, &(at, amp)| {
        let e = if d > at { WIDTH } else { WIDTH * BEHIND };
        best.max(amp * (-(d - at).powi(2) / (2. * e * e)).exp())
    })
}

/// The arrow's own light at row `r`, `k` seconds into the idle: how lit, and how popped.
fn run_down(r: i32, k: f32, still: bool) -> (f32, f32) {
    if k <= 0. || still {
        return (1., 1.);
    }
    let u = (k * 0.45 - r as f32 * 0.09 + 0.3).rem_euclid(1.) - 0.15;
    let l = if u < -0.06 {
        0.
    } else if u < 0. {
        (1. + u / 0.06).max(0.)
    } else {
        (1. - u / 0.25).max(0.)
    };
    let back = |x: f32| 1. + 2.2 * (x - 1.).powi(3) + 1.2 * (x - 1.).powi(2);
    let w = sm(0., 0.9, k);
    (1. + (l - 1.) * w, 1. + 0.15 * if u < 0. { back(l) } else { l } * w)
}

/// The onboarding coin Home grows out of: its centre, radius and the side of one arrow cell.
#[derive(Clone, Copy)]
pub struct From {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub cell: f32,
}

/// Home's picture at `t` seconds after the bloom began, on a `w` x `h` window with the arrow at
/// `(cx, cy)`. `still` is Less motion: every square lit, the dots at rest, no waves.
pub fn dots(w: f32, h: f32, cx: f32, cy: f32, t: f32, still: bool, from: Option<&From>) -> Vec<Dot> {
    let from = from.filter(|_| !still);
    let t = if still { 99. } else { t };
    let ti = t - BLOOM_S;
    // Out of the coin the field is already going as the arrow arrives.
    let lead = if from.is_some() { 0.6 } else { 0. };
    let now = if still || (ti < 0. && from.is_none()) { vec![] } else { waves(ti + lead) };
    let rest = if still { 0.4 } else { REST };
    let reach = REACH.min(h * 0.5);
    let near = CELL * 0.42 + 2.;
    let n = (w.max(h) / PITCH).ceil() as i32;
    let mut out = Vec::new();
    for gx in -n..=n {
        for gy in -n..=n {
            let (dx, dy) = (gx as f32 * PITCH, (gy as f32 + 0.5) * PITCH);
            let (x, y) = (cx + dx, cy + dy);
            if x < 0. || y < 0. || x > w || y > h {
                continue;
            }
            // Dots under the arrow's squares give way.
            if ARROW.iter().any(|&(c, r)| ((c - 2) as f32 * CELL - dx).abs() < near && ((r as f32 - 2.5) * CELL - dy).abs() < near) {
                continue;
            }
            let d = dx.hypot(dy);
            let mut mask = 1. - sm(reach * 0.35, reach, d);
            let glow = if ti < 0. {
                let front = (t - if from.is_some() { OPEN_S * 0.5 } else { 0. }).max(0.) * 230. - WIDTH;
                mask *= 1. - sm(front - 30. - WIDTH * 2., front + WIDTH * 0.5, d);
                if front > -WIDTH { (-(d - front).powi(2) / (2. * WIDTH * WIDTH)).exp() * (1. - sm(0.7, 1.8, t)) * sm(0., 0.4, t) * BRIGHT } else { 0. }
            } else {
                light(d, &now)
            };
            let a = (mask * rest + glow).min(1.);
            if a > 0.02 {
                out.push(Dot { x, y, r: 1.5 * (1. + glow * GROW), c: mix3(TEAL_F, TEAL_ON, (glow * 1.3).min(1.)), a, square: false });
            }
        }
    }
    // The coin opens into the window while its arrow travels to the middle and turns down.
    let open = from.map_or(1., |_| sm(0., OPEN_S, t));
    if let Some(f) = from.filter(|_| open < 1.) {
        let k = sm(0., 0.8, t / OPEN_S);
        let r = lerp(f.r, w.hypot(h), k * k);
        out.push(Dot { x: lerp(f.x, cx, open), y: lerp(f.y, cy, open), r, c: [30.; 3], a: 1. - sm(0.45, 1., t / OPEN_S), square: false });
    }
    let (ax, ay) = from.map_or((cx, cy), |f| (lerp(f.x, cx, open), lerp(f.y, cy, open)));
    let cell = from.map_or(CELL, |f| lerp(f.cell, CELL, open));
    let (sin, cos) = from.map_or(0., |_| -std::f32::consts::FRAC_PI_2 * (1. - open)).sin_cos();
    let idle = sm(0., 0.9, ti + lead);
    for (c, r) in ARROW {
        let m = ((c - 2) as f32).hypot(r as f32 - 2.5);
        let born = if ti < 0. && from.is_none() { sm(m * 0.16, m * 0.16 + 0.45, t) } else { 1. };
        if born <= 0. {
            continue;
        }
        let (l, pop) = run_down(r, ti + lead, still);
        let on = born * (1. - 0.55 * idle * (1. - l));
        let side = cell * (0.34 + 0.4 * born) * lerp(1., (0.7 + 0.3 * l) * pop, idle);
        let (dx, dy) = ((c - 2) as f32 * cell, (r as f32 - 2.5) * cell);
        // The coin's arrow is white; it takes the accent on the way.
        let mut c = mix3(TEAL_F, TEAL_ON, on);
        if from.is_some() {
            c = mix3([242., 242., 240.], c, sm(0.2, 1., open));
        }
        out.push(Dot { x: ax + dx * cos - dy * sin, y: ay + dx * sin + dy * cos, r: side / 2., c, a: (0.35 * (on * 4.).min(1.)).max(on), square: true });
    }
    out
}

pub fn paint_dots(dots: &[Dot], window: &mut Window) {
    for d in dots {
        let b = Bounds { origin: point(px(d.x - d.r), px(d.y - d.r)), size: size(px(d.r * 2.), px(d.r * 2.)) };
        let radius = if d.square { d.r * 0.4 } else { d.r };
        window.paint_quad(fill(b, rgb3(d.c, d.a)).corner_radii(px(radius)));
    }
}

pub fn fmt_duration(s: u64) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub fn host_of(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.trim_start_matches("www.").to_string()
}

impl StashApp {
    pub fn check_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let links = extract_links(&text);
        if !links.is_empty() && links != self.home.clip_seen && self.link.text.is_empty() {
            self.home.clip = links;
            cx.notify();
        }
    }

    /// Paste at the caret (Ctrl+V anywhere).
    pub fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        if self.onboarding.is_some() {
            return;
        }
        if self.tab != Tab::Home {
            self.show(Tab::Home, window, cx);
        }
        let seen = extract_links(&text);
        if !seen.is_empty() {
            self.home.clip_seen = seen;
        }
        self.home.clip.clear();
        self.link.paste(&text);
        self.link_changed(cx);
    }

    fn link_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // While the bar shows "4 links" there is no text to edit: Backspace takes the lot.
        let several = extract_links(&self.link.text).len() > 1;
        match self.link.key(e) {
            _ if several && matches!(e.keystroke.key.as_str(), "backspace" | "delete" | "escape") => self.clear_link(cx),
            Key::Changed => self.link_changed(cx),
            Key::Moved => cx.notify(),
            Key::Submit => self.stash(window, cx),
            Key::Escape => self.clear_link(cx),
            Key::Ignored => {}
        }
    }

    fn clear_link(&mut self, cx: &mut Context<Self>) {
        self.link.clear();
        self.link_changed(cx);
    }

    /// The field changed: read a single link with the same extractor the download will use, so the
    /// card shows what the site really returned.
    pub fn link_changed(&mut self, cx: &mut Context<Self>) {
        self.home.note = None;
        let links = extract_links(&self.link.text);
        let one = (links.len() == 1).then(|| links[0].clone());
        let probing = match &self.home.probe {
            Probe::Loading(u) | Probe::Ready(u, _) | Probe::Failed(u, _) => Some(u.clone()),
            Probe::Idle => None,
        };
        match one {
            None => {
                if links.is_empty() {
                    self.home.since = Instant::now();
                }
                self.home.probe = Probe::Idle;
                self.home.probe_task = None;
            }
            Some(url) if probing.as_ref() == Some(&url) => {}
            Some(url) => {
                self.home.since = Instant::now();
                self.home.whole = false;
                self.home.probe = Probe::Loading(url.clone());
                let Ok(core) = self.core.clone() else { return };
                self.home.probe_task = Some(cx.spawn(async move |this, cx| {
                    let u = url.clone();
                    let engine = core.engine.clone();
                    let r = cx.background_spawn(async move { engine.probe(&u) }).await;
                    let _ = this.update(cx, |app, cx| {
                        if matches!(&app.home.probe, Probe::Loading(x) if *x == url) {
                            if let Some(t) = r.as_ref().ok().and_then(|p| p.thumbnail.clone()) {
                                app.load_thumb(url.clone(), t, cx);
                            }
                            app.home.probe = match r {
                                Ok(x) => Probe::Ready(url, Box::new(x)),
                                Err(e) => Probe::Failed(url, e),
                            };
                            cx.notify();
                        }
                    });
                }));
            }
        }
        cx.notify();
    }

    /// A link's picture, from the engine's cache, off the UI thread.
    fn load_thumb(&mut self, link: String, url: String, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        self.home.thumb_task = Some(cx.spawn(async move |this, cx| {
            let image = cx.background_spawn(async move { core.engine.thumb_url(&url, core.ffmpeg.as_deref()).and_then(picture) }).await;
            if let Some(i) = image {
                let _ = this.update(cx, |app, cx| {
                    app.thumbs.insert(link, Arc::new(i));
                    cx.notify();
                });
            }
        }));
    }

    /// Queue every link in the bar (or the copied ones) and open the Queue.
    pub fn stash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        let typed = !self.link.text.trim().is_empty();
        let text = if typed { self.link.text.clone() } else { self.home.clip.join(" ") };
        if text.is_empty() {
            self.link.focus.focus(window, cx);
            return;
        }
        let links = extract_links(&text);
        if links.is_empty() && other_links(&text).is_empty() {
            self.home.note = Some("There is no link in that text.".into());
            cx.notify();
            return;
        }
        // Words beside the links ("as mp3", "720p") still count; `stash` itself does not read them.
        let mut options = core.engine.links(&text).map(|l| l.options).unwrap_or_else(|_| self.home.draft.clone());
        if links.len() == 1 && video_in_list(&links[0]) {
            options.playlist = Some(self.home.whole);
        }
        match core.engine.stash(&text, &options, None) {
            Ok(done) if done.jobs.is_empty() => {
                self.home.note = Some(format!("stash does not support {}.", if done.skipped.len() > 1 { "these links" } else { "this link" }));
            }
            Ok(done) => {
                core.runner.kick();
                let tap = self.news.stash(Instant::now());
                self.sound(tap);
                self.skipped = done.skipped.into_iter().map(|s| s.url).collect();
                self.skipped_all = false;
                self.home.clip_seen = links;
                self.home.clip.clear();
                self.link.clear();
                self.home.probe = Probe::Idle;
                self.home.probe_task = None;
                self.show(Tab::Queue, window, cx);
            }
            Err(e) => self.home.note = Some(e),
        }
        cx.notify();
    }

    /// "goes to YouTube": the folder the Vault rules choose, or the base folder.
    fn goes_to(&self, url: &str, media: MediaType) -> String {
        let Ok(core) = &self.core else { return String::new() };
        core.engine.route(url, media).unwrap_or_else(|| base_name(&core.settings.lock().unwrap().out_dir))
    }

    /// The card above the bar: one link with its picture, or the list of several.
    fn preview(&self, links: &[String], cx: &mut Context<Self>) -> Div {
        let card = div().flex().flex_col().gap(px(10.)).p(px(10.)).rounded(px(22.)).bg(rgb(0x1d1d1d));
        if links.len() > 1 {
            return card
                .child(div().px(px(6.)).pt(px(4.)).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).child(format!("{} links", links.len())))
                .child(div().id("pv-rows").max_h(px(198.)).overflow_y_scroll().flex().flex_col().children(links.iter().map(|l| {
                    div()
                        .flex_none()
                        .h(px(44.))
                        .px(px(6.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(div().flex_none().font_weight(FontWeight::MEDIUM).child(host_of(l)))
                        .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).text_color(rgb(T2)).child(l.clone()))
                })));
        }
        let url = &links[0];
        let host = host_of(url);
        let audio = self.home.draft.mode == download_engine::Mode::Audio;
        let listed = video_in_list(url);
        let (mut title, mut length, mut playlist, mut failed) = (url.clone(), None, false, None);
        match &self.home.probe {
            Probe::Ready(u, p) if u == url => {
                title = p.title.clone();
                length = p.duration.map(fmt_duration);
                playlist = p.kind == "playlist";
            }
            Probe::Failed(u, e) if u == url => failed = Some(trouble(Some(ErrorCode::of(e))).row),
            _ => {}
        }
        let playlist = playlist || (listed && self.home.whole);
        let media = if playlist { MediaType::Playlist } else if audio { MediaType::Audio } else { MediaType::Video };
        let line = format!("{}{host}, goes to {}", if playlist { "Playlist, " } else { "" }, self.goes_to(url, media));
        let tile = div().relative().w(px(128.)).h(px(72.)).rounded(px(14.)).flex_none().overflow_hidden().bg(rgb(0x2a2a2a));
        let tile = match self.thumbs.get(url) {
            Some(i) => tile.child(img(i.clone()).size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)),
            None => tile.flex().items_center().justify_center().child(icon("link", 22., T3)),
        };
        let tile = tile.when_some(length, |d, l| {
            d.child(div().absolute().right(px(6.)).bottom(px(6.)).px(px(6.)).py(px(1.)).rounded(px(6.)).bg(rgba_a(0x000000, 0.66)).font_family(MONO).text_size(px(11.)).child(l))
        });
        card.child(
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .child(tile)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).truncate().child(title))
                        .child(match failed {
                            Some(e) => div().text_size(px(13.5)).text_color(rgb(RED_SOFT)).child(e),
                            None => div().text_size(px(13.5)).text_color(rgb(T2)).truncate().child(line),
                        }),
                ),
        )
        .when(listed, |card| {
            let half = |id: &'static str, label: &'static str, whole: bool, cx: &mut Context<Self>| {
                let on = self.home.whole == whole;
                div()
                    .id(id)
                    .role(gpui::Role::Button)
                    .aria_label(label)
                    .tab_index(0)
                    .flex_1()
                    .h_full()
                    .rounded(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if on { TEXT } else { T2 }))
                    .when(on, |d| d.bg(rgb(0x343434)))
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.home.whole = whole;
                        cx.notify();
                    }))
            };
            card.child(div().flex().h(px(40.)).p(px(4.)).rounded(px(20.)).bg(rgb(S3)).child(half("pv-one", "Just this video", false, cx)).child(half("pv-all", "Whole playlist", true, cx)))
        })
    }

    pub fn page_home(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let still = self.reduce_motion();
        let t = self.home.bloom.elapsed().as_secs_f32();
        if !still {
            window.request_animation_frame(); // the arrow's light keeps running
        }
        let (cx_, cy) = (36. + w / 2., h / 2. - 26.);
        let from = self.home.from;
        let field = canvas(move |_, _, _| (), move |_, _, window, _| paint_dots(&dots(w, h, cx_, cy, t, still, from.as_ref()), window)).absolute().top_0().left_0().size_full();
        let dock_w = 620f32.min(w - 180.);
        let dock_left = w / 2. + 36. - dock_w / 2.;
        let dock = move || div().absolute().left(px(dock_left)).w(px(dock_w));

        let links = extract_links(&self.link.text);
        let typed = !self.link.text.is_empty();
        let clip = if typed { 0 } else { self.home.clip.len() };
        let count = if typed { links.len() } else { clip };
        let focused = self.link.focus.is_focused(window);

        let chip = |id: &'static str, text: String| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .aria_label(text.clone())
                .flex_none()
                .h(px(44.))
                .pl(px(14.))
                .pr(px(16.))
                .rounded(px(22.))
                .bg(rgb(0x343434))
                .flex()
                .items_center()
                .gap(px(8.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(0x3c3c3c)))
                .child(icon("link", 17., ACCENT))
                .child(text)
        };
        let copied = (clip > 0).then(|| {
            let text = if clip > 1 { format!("{clip} copied links") } else { crate::ui::short(&bare(&self.home.clip[0]), 24) };
            chip("clip", text).tab_index(0).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                // One link goes into the field to be read; several are stashed as they are.
                if this.home.clip.len() > 1 {
                    return this.stash(window, cx);
                }
                let link = this.home.clip.remove(0);
                this.home.clip_seen = vec![link.clone()];
                this.link.set(link);
                this.link.focus.focus(window, cx);
                this.link_changed(cx);
            }))
        });
        let many = (typed && links.len() > 1).then(|| {
            chip("many", format!("{} links", links.len()))
                .aria_label("Clear")
                .tab_index(0)
                .child(icon("x", 14., T2))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.link.focus.focus(window, cx);
                    this.clear_link(cx);
                }))
        });
        let hide_text = many.is_some();
        let field_box = div()
            .id("link-field")
            .track_focus(&self.link.focus)
            .tab_index(0)
            .on_key_down(cx.listener(Self::link_key))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.link.focus.focus(window, cx)))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .pl(px(16.))
            .pr(px(14.))
            .cursor_text()
            .text_size(px(16.))
            .when(!hide_text, |d| {
                d.child(self.link.view(focused, if clip > 0 { "or type a link" } else { "Paste a link" }, |d| d.text_color(rgb(TEXT)), |d| d.text_color(rgb(0xa0a09c)), rgb(TEXT)))
            });
        let label = button_label(count);
        let go = div()
            .id("go")
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .tab_index(0)
            .flex_none()
            .h(px(44.))
            .px(px(if count > 1 { 18. } else { 26. }))
            .rounded(px(22.))
            .bg(rgb(ACCENT))
            .text_color(rgb(0x0b1413))
            .text_size(px(15.5))
            .font_weight(FontWeight::SEMIBOLD)
            .flex()
            .items_center()
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0xb4f7ec)))
            .child(label)
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.stash(window, cx)));
        // Out of onboarding the bar rises into place once the coin has opened.
        let rise = if from.is_some() { ease_in(prog(t, 0.56, 0.56)) } else { 1. };
        let bar = dock()
            .bottom(px(BAR_UP - 16. * (1. - rise)))
            .opacity(rise)
            .h(px(BAR_H))
            .rounded(px(BAR_H / 2.))
            .bg(rgb(S3))
            .px(px(8.))
            .flex()
            .items_center()
            .when(focused, |d| d.shadow(vec![hairline(rgba_a(ACCENT, 0.33))]))
            .children(copied)
            .children(many)
            .child(field_box)
            .child(go);

        let above = BAR_UP + BAR_H + 12.;
        // The card slides up 14 as it fades in.
        let e = if still { 1. } else { ease_in(prog(self.home.since.elapsed().as_secs_f32(), 0., 0.38)) };
        let card = (typed && !links.is_empty()).then(|| dock().bottom(px(above - 14. * (1. - e))).opacity(e).child(self.preview(&links, cx)));
        let note = self.home.note.clone().filter(|_| card.is_none()).map(|n| dock().bottom(px(above)).flex().justify_center().text_size(px(13.)).text_color(rgb(T2)).child(n));

        div().size_full().relative().child(field).children(card).children(note).child(bar)
    }
}

/// A link without its scheme and `www.`, as the chip shows it.
fn bare(url: &str) -> String {
    url.split("://").last().unwrap_or(url).trim_start_matches("www.").to_string()
}

/// `Downloads/Stash`: the last two parts of the base folder.
pub fn base_name(dir: &std::path::Path) -> String {
    let parts: Vec<_> = dir.components().filter_map(|c| c.as_os_str().to_str()).filter(|p| *p != "/").collect();
    parts[parts.len().saturating_sub(2)..].join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_leaves_when_the_light_reaches_the_tip_and_dies() {
        assert!(waves(0.3).is_empty(), "nothing before the tip");
        let (at, amp) = waves(TIP + 0.12 * LIFE)[0];
        assert!(at > 80. && at < 90. && (amp - 0.47 * 0.88f32.powf(1.3)).abs() < 1e-3, "{at} {amp}");
        assert_eq!(waves(TIP + 3.9).len(), 0, "gone after 3.8 s, the next is at 4.44 s");
        assert_eq!(waves(TIP + 2. * LAP + 0.1).len(), 1);
        // Softer front, longer tail.
        let w = [(200., 0.4)];
        assert!(light(150., &w) > light(250., &w));
        assert_eq!(light(200., &w), 0.4);
    }

    #[test]
    fn the_bloom_lights_the_arrow_and_less_motion_holds_it_still() {
        let (w, h) = (1280., 766.);
        let early = dots(w, h, 676., 357., 0.05, false, None);
        let rest = dots(w, h, 676., 357., 0., true, None);
        assert_eq!(rest.iter().filter(|d| d.square).count(), 10);
        assert!(rest.iter().filter(|d| d.square).all(|d| d.c == TEAL_ON && d.a == 1.));
        assert!(early.len() < rest.len(), "the field opens out from the middle");
        assert!(rest.iter().all(|d| d.square || ((d.x - 676.).hypot(d.y - 357.) <= REACH)), "resting dots stay within reach");
        assert!(rest.iter().filter(|d| !d.square).all(|d| d.a <= 0.4 && d.r == 1.5));
    }

    #[test]
    fn bar_words_and_link_shapes() {
        assert_eq!((button_label(0), button_label(1), button_label(4), button_label(100)), ("stash".into(), "stash".into(), "stash 4 links".into(), "stash 100 links".into()));
        assert!(video_in_list("https://www.youtube.com/watch?v=a&list=b"));
        assert!(!video_in_list("https://www.youtube.com/playlist?list=b"));
        assert_eq!(host_of("https://www.youtube.com/watch?v=1"), "youtube.com");
        assert_eq!(bare("https://www.youtu.be/dQw4"), "youtu.be/dQw4");
        assert_eq!(base_name(std::path::Path::new("/home/a/Downloads/Stash")), "Downloads/Stash");
    }
}
