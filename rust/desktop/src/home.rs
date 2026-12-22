//! Home: the arrow with its travelling ripple over a dot grid, and one bar at the bottom. No name
//! on the page. A link typed or pasted into the bar is read in place (the card above it); `stash`
//! queues every link and opens the Queue. Values: docs/BUILD-REQUIREMENTS.md "Home" and
//! docs/UX-GUIDE.md sections 2 and 3.

use crate::field::{Field, Key};
use crate::grow::Grow;
use crate::queue::trouble;
use crate::theme::*;
use crate::timing::{
    StopPreset, apply_timing, can_choose_part, estimate_part_bytes, fmt_bytes_short,
    format_part_range, format_timing_clock, is_part_active, is_youtube_url, parse_timing_seconds,
    part_summary_text, range_step, youtube_url_at,
};
use crate::ui::{Tap, StashApp, Tab, icon, picture};
use stash_engine::{ErrorCode, Mode, Options};
use stash_engine::links::{extract_links, other_links, without_links};
use stash_engine::rules::MediaType;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, FocusHandle, FontWeight, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, Task, Window, canvas,
    div, fill, img, point, prelude::*, px, size,
};
use std::cell::Cell;
use std::rc::Rc;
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
/// The card's strip and one of its choices.
const STRIP_H: f32 = 54.;
const CHOICE_H: f32 = 34.;

pub enum Probe {
    Idle,
    Loading(String),
    Ready(String, Box<stash_engine::Probe>),
    Failed(String, String),
}

/// A column of the card's strip: what can be chosen before stashing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Col {
    Format,
    Quality,
    Subtitles,
    Part,
    StopAfter,
}

impl Col {
    fn name(self) -> &'static str {
        match self {
            Col::Format => "Format",
            Col::Quality => "Quality",
            Col::Subtitles => "Subtitles",
            Col::Part => "Part",
            Col::StopAfter => "Stop after",
        }
    }

    /// Its words for `o`.
    fn value(self, o: &Options) -> String {
        match self {
            Col::Format => if o.mode == Mode::Audio { "Audio" } else { "Video" }.into(),
            Col::Quality => o.max_height.map_or("Best".into(), |h| format!("{h}p")),
            Col::Subtitles => if o.subtitles { "On" } else { "Off" }.into(),
            Col::Part => "Whole".into(),
            Col::StopAfter => StopPreset::from_options(o).strip_value().into(),
        }
    }

    /// Every choice, as the options it would leave.
    fn choices(self, o: &Options) -> Vec<Options> {
        let with = |f: &dyn Fn(&mut Options)| {
            let mut n = o.clone();
            f(&mut n);
            n
        };
        match self {
            Col::Format => [Mode::Video, Mode::Audio].map(|m| with(&|n| n.mode = m)).into(),
            Col::Quality => [None, Some(2160), Some(1440), Some(1080), Some(720), Some(480)].map(|h| with(&|n| n.max_height = h)).into(),
            Col::Subtitles => [true, false].map(|s| with(&|n| n.subtitles = s)).into(),
            Col::Part => vec![],
            Col::StopAfter => vec![],
        }
    }
}

/// What applies to a link of this `kind` (None: not read yet, or several links).
pub fn columns(kind: Option<&str>, audio: bool) -> &'static [Col] {
    match kind {
        Some("gif" | "photo" | "file" | "audio") => &[],
        Some("live") => &[Col::StopAfter],
        _ if audio => &[Col::Format],
        _ => &[Col::Format, Col::Quality, Col::Subtitles],
    }
}

/// Columns including `Part` when this single video/audio has a known positive duration.
pub fn columns_for(kind: Option<&str>, audio: bool, duration: Option<u64>, whole_playlist: bool) -> Vec<Col> {
    if whole_playlist || kind == Some("playlist") {
        return vec![];
    }
    let mut cols = columns(kind, audio).to_vec();
    if can_choose_part(kind, whole_playlist, duration) {
        cols.push(Col::Part);
    }
    cols
}

pub struct Home {
    /// Options for the next stash: the remembered preferences, the words typed around the links, and
    /// the strip's choices.
    pub draft: Options,
    /// What the preferences and those words ask for, to tell when the words change.
    words: Options,
    /// The strip column whose choices are open, and since when.
    pub picker: Option<(Col, Instant)>,
    /// The card's height on its way to the content's.
    grow: Grow,
    column_focus: [FocusHandle; 5],
    choice_focus: [FocusHandle; 6],
    /// Inline "Part of the video" panel on the link card.
    pub part_open: bool,
    pub part_start: Option<f64>,
    pub part_end: Option<f64>,
    pub part_error: Option<String>,
    pub start_field: Field,
    pub end_field: Field,
    start_handle_focus: FocusHandle,
    end_handle_focus: FocusHandle,
    part_back_focus: FocusHandle,
    /// Last painted track bounds `(left, width)` for dragging the two-handle bar.
    track_bounds: Rc<Cell<(f32, f32)>>,
    dragging_start: Option<bool>,
    /// Selected stop preset for a live recording.
    pub stop_preset: StopPreset,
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
    pub fn new(draft: Options, cx: &mut App) -> Home {
        // Every other launch starts at rest: the bloom belongs to the first run.
        Home {
            words: draft.clone(),
            picker: None,
            grow: Grow::default(),
            column_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            choice_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            part_open: false,
            part_start: None,
            part_end: None,
            part_error: None,
            start_field: Field::new(cx.focus_handle()),
            end_field: Field::new(cx.focus_handle()),
            start_handle_focus: cx.focus_handle().tab_stop(true),
            end_handle_focus: cx.focus_handle().tab_stop(true),
            part_back_focus: cx.focus_handle().tab_stop(true),
            track_bounds: Rc::new(Cell::new((0., 1.))),
            dragging_start: None,
            stop_preset: StopPreset::None,
            draft,
            bloom: Instant::now() - Duration::from_secs(60),
            from: None,
            clip: vec![],
            clip_seen: vec![],
            whole: false,
            note: None,
            probe: Probe::Idle,
            since: Instant::now(),
            probe_task: None,
            thumb_task: None,
        }
    }

    pub fn clear_timing(&mut self) {
        self.part_open = false;
        self.part_start = None;
        self.part_end = None;
        self.part_error = None;
        self.dragging_start = None;
        self.stop_preset = StopPreset::None;
    }

    /// Back to the preferences: nothing typed, nothing chosen.
    pub fn reset(&mut self, prefs: Options) {
        (self.draft, self.words) = (prefs.clone(), prefs);
        self.whole = false;
        self.picker = None;
        self.clear_timing();
    }

    /// A word typed around the links moves what it names; a choice on the strip stays until one does.
    fn follow(&mut self, words: Options) {
        if words.mode != self.words.mode {
            self.draft.mode = words.mode;
        }
        if words.max_height != self.words.max_height {
            self.draft.max_height = words.max_height;
        }
        if words.subtitles != self.words.subtitles {
            self.draft.subtitles = words.subtitles;
        }
        if words.playlist != self.words.playlist {
            self.whole = words.playlist == Some(true);
        }
        (self.draft.compat, self.draft.playlist) = (words.compat, words.playlist);
        self.words = words;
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
    // A soft disc, never a grid: the wave dissolves at its edge, and no dot is drawn beyond it.
    let edge = reach * 1.35;
    let n = (edge / PITCH).ceil() as i32;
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
            if d > edge {
                continue;
            }
            let mut mask = 1. - sm(reach * 0.35, reach, d);
            let glow = if ti < 0. {
                let front = (t - if from.is_some() { OPEN_S * 0.5 } else { 0. }).max(0.) * 230. - WIDTH;
                mask *= 1. - sm(front - 30. - WIDTH * 2., front + WIDTH * 0.5, d);
                if front > -WIDTH { (-(d - front).powi(2) / (2. * WIDTH * WIDTH)).exp() * (1. - sm(0.7, 1.8, t)) * sm(0., 0.4, t) * BRIGHT } else { 0. }
            } else {
                light(d, &now)
            } * (1. - sm(reach * 0.45, edge, d));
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
        self.home.picker = None;
        if let Ok(core) = &self.core {
            if self.link.text.is_empty() {
                self.home.reset(core.engine.prefs());
            } else if without_links(&self.link.text).trim().is_empty() {
                // No words beside the links: nothing to read, on every keystroke of a long address.
                self.home.follow(core.engine.prefs());
            } else if let Ok(l) = core.engine.links(&self.link.text) {
                self.home.follow(l.options);
            }
        }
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
                self.home.clear_timing();
                self.home.probe = Probe::Idle;
                self.home.probe_task = None;
            }
            Some(url) if probing.as_ref() == Some(&url) => {}
            Some(url) => {
                self.home.since = Instant::now();
                self.home.whole = self.home.words.playlist == Some(true);
                self.home.clear_timing();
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
        // `draft` holds the strip's choices and the words beside the links; copied links take the preferences.
        let mut options = if typed { self.home.draft.clone() } else { core.engine.prefs() };
        if links.len() == 1 && video_in_list(&links[0]) {
            options.playlist = Some(self.home.whole);
        }
        if typed && links.len() == 1 {
            if let Some(err) = self.home.part_error.clone() {
                self.home.note = Some(err);
                cx.notify();
                return;
            }
            let (kind, duration, _) = self.probe_meta(&links[0]);
            let now = jiff::Timestamp::now().as_second();
            let tz = jiff::tz::TimeZone::system();
            options = apply_timing(
                &options,
                kind,
                duration,
                self.home.whole,
                self.home.part_start,
                self.home.part_end,
                self.home.stop_preset,
                now,
                &tz,
            );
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
                self.home.reset(core.engine.prefs());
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

    /// `(kind, duration, size)` from a ready probe matching `url`.
    fn probe_meta(&self, url: &str) -> (Option<&'static str>, Option<u64>, Option<u64>) {
        match &self.home.probe {
            Probe::Ready(u, p) if u == url => (Some(p.kind), p.duration, p.size),
            _ => (None, None, None),
        }
    }

    pub fn open_part(&mut self, duration: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.home.picker = None;
        self.home.part_open = true;
        self.home.part_error = None;
        let s = self.home.part_start.unwrap_or(0.0).clamp(0.0, duration as f64).round() as u64;
        let e = self.home.part_end.unwrap_or(duration as f64).clamp(0.0, duration as f64).round() as u64;
        self.home.start_field.set(format_timing_clock(s));
        self.home.end_field.set(format_timing_clock(e));
        self.home.start_field.focus.focus(window, cx);
        cx.notify();
    }

    pub fn close_part(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.home.part_open {
            self.home.part_open = false;
            self.home.dragging_start = None;
            self.home.column_focus[Col::Part as usize].focus(window, cx);
            cx.notify();
        }
    }

    fn apply_part_fields(&mut self, duration: u64) {
        let df = duration as f64;
        let start = match parse_timing_seconds(&self.home.start_field.text) {
            Some(v) => v,
            None => {
                self.home.part_error = Some("Enter start as 90, 1:30 or 1:02:03".into());
                return;
            }
        };
        let end = match parse_timing_seconds(&self.home.end_field.text) {
            Some(v) => v,
            None => {
                self.home.part_error = Some("Enter end as 90, 1:30 or 1:02:03".into());
                return;
            }
        };
        if start >= df {
            self.home.part_error = Some(format!("Start must be before {}", format_timing_clock(duration)));
            return;
        }
        let end = end.min(df);
        if end - start < 0.1 {
            self.home.part_error = Some("End must come after start".into());
            return;
        }
        self.home.part_error = None;
        self.home.part_start = (start > 0.0).then_some(start);
        self.home.part_end = (end < df).then_some(end);
    }

    fn set_part_range(&mut self, start: u64, end: u64, duration: u64) {
        let d = duration.max(1);
        let ns = start.min(d.saturating_sub(1));
        let ne = end.clamp(ns + 1, d);
        self.home.part_start = (ns > 0).then_some(ns as f64);
        self.home.part_end = (ne < d).then_some(ne as f64);
        self.home.start_field.set(format_timing_clock(ns));
        self.home.end_field.set(format_timing_clock(ne));
        self.home.part_error = None;
    }

    fn use_whole_video(&mut self, duration: u64, cx: &mut Context<Self>) {
        self.home.part_start = None;
        self.home.part_end = None;
        self.home.part_error = None;
        self.home.start_field.set("0:00");
        self.home.end_field.set(format_timing_clock(duration));
        cx.notify();
    }

    fn part_range_drag(&mut self, x: f32, duration: u64, cx: &mut Context<Self>) {
        let Some(is_start) = self.home.dragging_start else { return };
        let (left, width) = self.home.track_bounds.get();
        let frac = ((x - left) / width.max(1.)).clamp(0., 1.);
        let sec = (frac * duration as f32).round() as u64;
        let cur_s = self.home.part_start.unwrap_or(0.0).round() as u64;
        let cur_e = self.home.part_end.unwrap_or(duration as f64).round() as u64;
        if is_start {
            self.set_part_range(sec.min(cur_e.saturating_sub(1)), cur_e, duration);
        } else {
            self.set_part_range(cur_s, sec.max(cur_s + 1).min(duration), duration);
        }
        cx.notify();
    }

    /// Inline "Part of the video" panel inside the link card, sized strictly to its content.
    fn part_panel(&self, url: &str, duration: u64, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let line = rgb(0x303030);
        let df = duration as f64;
        let start_s = self.home.part_start.unwrap_or(0.0).clamp(0.0, df);
        let end_s = self.home.part_end.unwrap_or(df).clamp(start_s, df);
        let start_frac = (start_s / df.max(1.0)) as f32;
        let end_frac = (end_s / df.max(1.0)) as f32;
        let summary = part_summary_text(self.home.part_start, self.home.part_end, Some(duration));
        let yt = is_youtube_url(url);
        let url_for_yt = url.to_string();
        let step = range_step(duration);
        let bounds_cell = self.home.track_bounds.clone();
        let bounds_drag = self.home.track_bounds.clone();

        let field_box = |id: &'static str, label: &'static str, field: &Field, is_start: bool, cx: &mut Context<Self>| {
            let focused = field.focus.is_focused(window);
            let bad = self.home.part_error.is_some();
            div()
                .id(id)
                .track_focus(&field.focus)
                .tab_index(0)
                .flex_1()
                .min_w_0()
                .px(px(12.))
                .py(px(8.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .cursor_text()
                .when(!is_start, |d| d.border_l_1().border_color(line))
                .when(focused, |d| d.bg(rgb(0x262626)))
                .child(div().font_family(MONO).text_size(px(10.)).text_color(rgb(if bad { RED_SOFT } else { T3 })).child(label))
                .child(div().font_family(MONO).text_size(px(16.)).font_weight(FontWeight::MEDIUM).child(field.view(
                    focused,
                    "0:00",
                    |d| d.text_color(rgb(TEXT)),
                    |d| d.text_color(rgb(T3)),
                    rgb(ACCENT),
                )))
                .on_tap(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    if is_start {
                        this.home.start_field.focus.focus(window, cx);
                    } else {
                        this.home.end_field.focus.focus(window, cx);
                    }
                    cx.notify();
                }))
                .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                    let f = if is_start { &mut this.home.start_field } else { &mut this.home.end_field };
                    match f.key(e) {
                        Key::Changed => {
                            this.apply_part_fields(duration);
                            cx.notify();
                        }
                        Key::Moved => cx.notify(),
                        Key::Submit => {
                            this.apply_part_fields(duration);
                            if this.home.part_error.is_none() {
                                this.stash(window, cx);
                            } else {
                                cx.notify();
                            }
                        }
                        Key::Escape => this.close_part(window, cx),
                        Key::Ignored => {}
                    }
                }))
        };

        let track = div()
            .id("part-track")
            .relative()
            .h(px(28.))
            .w_full()
            .cursor_pointer()
            .child(
                canvas(
                    move |bounds, _, _| {
                        let pad = 9.0f32;
                        let left = f32::from(bounds.origin.x) + pad;
                        let width = (f32::from(bounds.size.width) - pad * 2.0).max(1.0);
                        bounds_cell.set((left, width));
                        (left, f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.0, width)
                    },
                    move |_, (left, cy, width), window, _| {
                        let h = 4.0f32;
                        let bg = Bounds { origin: point(px(left), px(cy - h / 2.0)), size: size(px(width), px(h)) };
                        window.paint_quad(fill(bg, rgb(0x3a3a3a)).corner_radii(px(2.0)));
                        let sx = left + width * start_frac;
                        let ex = left + width * end_frac;
                        let active = Bounds { origin: point(px(sx), px(cy - h / 2.0)), size: size(px((ex - sx).max(2.0)), px(h)) };
                        window.paint_quad(fill(active, rgb(TEXT)).corner_radii(px(2.0)));
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                let (left, width) = bounds_drag.get();
                let x = f32::from(e.position.x);
                let sx = left + width * start_frac;
                let ex = left + width * end_frac;
                let ds = (x - sx).abs();
                let de = (x - ex).abs();
                let is_start = if ds <= de { !(ds == de && x > ex) } else { false };
                this.home.dragging_start = Some(is_start);
                this.part_range_drag(x, duration, cx);
            }))
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                if this.home.dragging_start.is_some() {
                    this.part_range_drag(f32::from(e.position.x), duration, cx);
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, _| {
                this.home.dragging_start = None;
            }))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, _| {
                this.home.dragging_start = None;
            }));

        let handle = |id: &'static str, label: &'static str, focus: &FocusHandle, frac: f32, is_start: bool, cx: &mut Context<Self>| {
            let focused = focus.is_focused(window);
            let left_pct = (frac * 100.0).clamp(0.0, 100.0);
            div()
                .id(id)
                .role(gpui::Role::Slider)
                .aria_label(label)
                .track_focus(focus)
                .tab_index(0)
                .absolute()
                .top(px(5.))
                .left(gpui::relative(left_pct / 100.0))
                .ml(px(-9.))
                .w(px(18.))
                .h(px(18.))
                .rounded(px(9.))
                .bg(rgb(TEXT))
                .border_2()
                .border_color(rgb(if focused { ACCENT } else { 0x1d1d1d }))
                .cursor_pointer()
                .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                    let s = this.home.part_start.unwrap_or(0.0).round() as u64;
                    let en = this.home.part_end.unwrap_or(duration as f64).round() as u64;
                    let delta = if e.keystroke.modifiers.shift { 1 } else { step };
                    match e.keystroke.key.as_str() {
                        "left" | "down" => {
                            if is_start {
                                this.set_part_range(s.saturating_sub(delta), en, duration);
                            } else {
                                this.set_part_range(s, en.saturating_sub(delta).max(s + 1), duration);
                            }
                            cx.notify();
                        }
                        "right" | "up" => {
                            if is_start {
                                this.set_part_range((s + delta).min(en.saturating_sub(1)), en, duration);
                            } else {
                                this.set_part_range(s, (en + delta).min(duration), duration);
                            }
                            cx.notify();
                        }
                        "home" => {
                            if is_start {
                                this.set_part_range(0, en, duration);
                            } else {
                                this.set_part_range(s, s + 1, duration);
                            }
                            cx.notify();
                        }
                        "end" => {
                            if is_start {
                                this.set_part_range(en.saturating_sub(1), en, duration);
                            } else {
                                this.set_part_range(s, duration, duration);
                            }
                            cx.notify();
                        }
                        _ => {}
                    }
                }))
        };

        let track = track
            .child(handle("part-start-handle", "Start time", &self.home.start_handle_focus, start_frac, true, cx))
            .child(handle("part-end-handle", "End time", &self.home.end_handle_focus, end_frac, false, cx));

        let actions = div()
            .rounded(px(14.))
            .border_1()
            .border_color(line)
            .overflow_hidden()
            .flex()
            .flex_col()
            .when(yt, |d| {
                d.child(
                    div()
                        .id("part-find-yt")
                        .role(gpui::Role::Button)
                        .aria_label("Find the time on YouTube")
                        .tab_index(0)
                        .h(px(38.))
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(13.5))
                        .cursor_pointer()
                        .border_b_1()
                        .border_color(line)
                        .hover(|s| s.bg(rgb(0x242424)))
                        .focus_visible(|s| s.bg(rgb(0x2a2a2a)))
                        .child("Find the time on YouTube")
                        .child(icon("open", 13., T3))
                        .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            let target = youtube_url_at(&url_for_yt, this.home.part_start);
                            cx.open_url(&target);
                        })),
                )
            })
            .child(
                div()
                    .id("part-whole")
                    .role(gpui::Role::Button)
                    .aria_label("Use the whole video")
                    .tab_index(0)
                    .h(px(38.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .text_size(px(13.5))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x242424)))
                    .focus_visible(|s| s.bg(rgb(0x2a2a2a)))
                    .child("Use the whole video")
                    .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.use_whole_video(duration, cx))),
            );

        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .id("part-back")
                            .role(gpui::Role::Button)
                            .aria_label("Back")
                            .track_focus(&self.home.part_back_focus)
                            .tab_index(0)
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(13.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x2a2a2a)))
                            .focus_visible(|s| s.bg(rgb(0x2a2a2a)))
                            .child(icon("back", 15., TEXT))
                            .on_tap(cx.listener(|this, _: &ClickEvent, window, cx| this.close_part(window, cx))),
                    )
                    .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child("Part of the video"))
                    .child(div().flex_1())
                    .child(div().font_family(MONO).text_size(px(10.)).text_color(rgb(T3)).child("FROM AND TO")),
            )
            .child(
                div()
                    .flex()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(if self.home.part_error.is_some() { rgb(RED_SOFT) } else { line })
                    .overflow_hidden()
                    .child(field_box("part-start", "START", &self.home.start_field, true, cx))
                    .child(field_box("part-end", "END", &self.home.end_field, false, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(track)
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .text_color(rgb(T3))
                            .child("0:00")
                            .child(format_timing_clock(duration)),
                    ),
            )
            .child(match &self.home.part_error {
                Some(err) => div().text_size(px(12.5)).text_color(rgb(RED_SOFT)).child(err.clone()),
                None => div().text_size(px(12.5)).text_color(rgb(T2)).child(summary),
            })
            .child(actions)
    }

    /// The card above the bar: one link with its picture, or the list of several.
    fn preview(&self, links: &[String], window: &mut Window, cx: &mut Context<Self>) -> Div {
        // What goes inside the card; the card itself is drawn by the page, as tall as this.
        let card = div().flex().flex_col().gap(px(10.)).p(px(10.));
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
                })))
                .children(self.strip(None, None, false, cx));
        }
        let url = &links[0];
        let host = host_of(url);
        let audio = self.home.draft.mode == Mode::Audio;
        let listed = video_in_list(url);
        let (mut title, mut length, mut duration, mut playlist, mut failed, mut kind) = (url.clone(), None, None, false, None, None);
        match &self.home.probe {
            Probe::Ready(u, p) if u == url => {
                title = p.title.clone();
                duration = p.duration;
                length = p.duration.map(fmt_duration);
                playlist = p.kind == "playlist";
                kind = Some(p.kind);
            }
            Probe::Failed(u, e) if u == url => failed = Some(trouble(Some(ErrorCode::of(e))).row),
            _ => {}
        }
        let playlist = playlist || (listed && self.home.whole);
        let part_eligible = can_choose_part(kind, playlist, duration);
        let chosen_part = part_eligible
            .then(|| format_part_range(self.home.part_start, self.home.part_end, duration))
            .flatten();
        let media = if playlist { MediaType::Playlist } else if audio { MediaType::Audio } else { MediaType::Video };
        let line = if kind == Some("live") {
            format!("Live now, {host}, goes to {}", self.goes_to(url, media))
        } else {
            format!("{}{host}, goes to {}", if playlist { "Playlist, " } else { "" }, self.goes_to(url, media))
        };
        let tile = div().relative().w(px(128.)).h(px(72.)).rounded(px(14.)).flex_none().overflow_hidden().bg(rgb(0x2a2a2a));
        let tile = match self.thumbs.get(url) {
            Some(i) => tile.child(img(i.clone()).size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)),
            None => tile.flex().items_center().justify_center().child(icon("link", 22., T3)),
        };
        let tile = tile.when_some(length.clone(), |d, l| match &chosen_part {
            Some(range) => {
                let range_size = if range.len() > 11 { 9.5 } else { 10.5 };
                d.child(
                    div()
                        .absolute()
                        .right(px(6.))
                        .bottom(px(6.))
                        .max_w(px(116.))
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(6.))
                        .bg(rgba_a(0x000000, 0.72))
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(0.5))
                        .child(div().font_family(MONO).text_size(px(8.)).text_color(rgba_a(0xffffff, 0.68)).child("PART"))
                        .child(div().font_family(MONO).text_size(px(range_size)).font_weight(FontWeight::MEDIUM).whitespace_nowrap().text_color(rgb(0xffffff)).child(range.clone()))
                        .child(div().font_family(MONO).text_size(px(9.)).whitespace_nowrap().text_color(rgba_a(0xffffff, 0.68)).child(format!("of {l}"))),
                )
            }
            None => d.child(div().absolute().right(px(6.)).bottom(px(6.)).px(px(6.)).py(px(1.)).rounded(px(6.)).bg(rgba_a(0x000000, 0.66)).font_family(MONO).text_size(px(11.)).child(l)),
        });
        let tile = tile.when(kind == Some("live"), |d| {
            d.child(div().absolute().right(px(6.)).top(px(6.)).px(px(6.)).py(px(1.)).rounded(px(6.)).bg(rgba_a(RED, 0.9)).font_family(MONO).text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).child("LIVE"))
        });
        let body = if self.home.part_open && part_eligible {
            Some(self.part_panel(url, duration.unwrap_or(0), window, cx))
        } else {
            self.strip(kind.filter(|_| !playlist), duration, playlist, cx)
        };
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
                    .focus_visible(|s| s.border_2().border_color(rgb(ACCENT)))
                    .child(label)
                    .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.home.whole = whole;
                        if whole {
                            this.home.part_open = false;
                        }
                        cx.notify();
                    }))
            };
            card.child(div().flex().h(px(40.)).p(px(4.)).rounded(px(20.)).bg(rgb(S3)).child(half("pv-one", "Just this video", false, cx)).child(half("pv-all", "Whole playlist", true, cx)))
        })
        .children(body)
    }

    /// Format, Quality, Subtitles, Part and Stop after, on the card; each opens its choices.
    fn strip(&self, kind: Option<&str>, duration: Option<u64>, whole_playlist: bool, cx: &mut Context<Self>) -> Option<Div> {
        let cols = columns_for(kind, self.home.draft.mode == Mode::Audio, duration, whole_playlist);
        let line = rgb(0x303030);
        (!cols.is_empty()).then(|| {
            div().flex_none().flex().h(px(STRIP_H)).rounded(px(14.)).border_1().border_color(line).children(cols.iter().enumerate().map(|(i, &col)| {
                let value = match col {
                    Col::Part => format_part_range(self.home.part_start, self.home.part_end, duration)
                        .unwrap_or_else(|| "Whole".into()),
                    Col::StopAfter => self.home.stop_preset.strip_value().into(),
                    _ => col.value(&self.home.draft),
                };
                div()
                    .id(("strip", col as usize))
                    .role(gpui::Role::Button)
                    .aria_label(format!("{}: {value}", col.name()))
                    .track_focus(&self.home.column_focus[col as usize])
                    .tab_index(0)
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .px(px(12.))
                    .when(i > 0, |d| d.border_l_1().border_color(line))
                    // Round only where the strip is, so the dividers stay straight.
                    .when(i == 0, |d| d.rounded_l(px(13.)))
                    .when(i + 1 == cols.len(), |d| d.rounded_r(px(13.)))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x222222)))
                    .focus_visible(|s| s.bg(rgb(0x2a2a2a)))
                    .child(div().font_family(MONO).text_size(px(10.)).text_color(rgb(T3)).child(col.name().to_uppercase()))
                    .child(div().flex().items_center().gap(px(4.)).font_weight(FontWeight::MEDIUM).truncate().child(value).child(icon("down", 12., T3)))
                    .on_tap(cx.listener(move |this, _: &ClickEvent, window, cx| match col {
                        Col::Part => {
                            if let Some(d) = duration.filter(|&d| d > 0) {
                                this.open_part(d, window, cx);
                            }
                        }
                        _ => this.open_picker(col, window, cx),
                    }))
            }))
        })
    }

    fn open_picker(&mut self, col: Col, window: &mut Window, cx: &mut Context<Self>) {
        self.home.part_open = false;
        self.home.picker = Some((col, Instant::now()));
        let at = if col == Col::StopAfter {
            StopPreset::ALL.iter().position(|&p| p == self.home.stop_preset).unwrap_or(0)
        } else {
            let now = col.value(&self.home.draft);
            col.choices(&self.home.draft).iter().position(|o| col.value(o) == now).unwrap_or(0)
        };
        self.home.choice_focus[at].focus(window, cx);
        cx.notify();
    }

    /// Close the choices and give the column its focus back.
    pub fn close_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((col, _)) = self.home.picker.take() {
            self.home.column_focus[col as usize].focus(window, cx);
            cx.notify();
        }
    }

    /// The open column's choices, above it.
    fn picker_menu(&mut self, cols: &[Col], dock_left: f32, dock_w: f32, h: f32, above: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (col, opened) = self.home.picker?;
        let i = cols.iter().position(|&c| c == col)?;
        let (rows, n): (Vec<AnyElement>, usize) = if col == Col::StopAfter {
            let n = StopPreset::ALL.len();
            let now = self.home.stop_preset;
            let rows = StopPreset::ALL
                .into_iter()
                .enumerate()
                .map(|(k, preset)| {
                    let on = preset == now;
                    div()
                        .id(("choice", k))
                        .role(gpui::Role::Button)
                        .aria_label(format!("{}: {}", col.name(), preset.row_label()))
                        .track_focus(&self.home.choice_focus[k])
                        .tab_index(0)
                        .h(px(CHOICE_H))
                        .px(px(10.))
                        .rounded(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(13.5))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgba_a(0xffffff, 0.05)))
                        .focus_visible(|s| s.bg(rgba_a(0xffffff, 0.09)))
                        .child(preset.row_label())
                        .when(on, |d| d.child(icon("check", 14., TEXT)))
                        .on_tap(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.home.stop_preset = preset;
                            this.close_picker(window, cx);
                        }))
                        .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                            let next = match e.keystroke.key.as_str() {
                                "down" => (k + 1) % n,
                                "up" => (k + n - 1) % n,
                                _ => return,
                            };
                            this.home.choice_focus[next].focus(window, cx);
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .collect();
            (rows, n)
        } else {
            let choices = col.choices(&self.home.draft);
            let (now, n) = (col.value(&self.home.draft), choices.len());
            let rows = choices
                .into_iter()
                .enumerate()
                .map(|(k, options)| {
                    let value = col.value(&options);
                    let on = value == now;
                    div()
                        .id(("choice", k))
                        .role(gpui::Role::Button)
                        .aria_label(format!("{}: {value}", col.name()))
                        .track_focus(&self.home.choice_focus[k])
                        .tab_index(0)
                        .h(px(CHOICE_H))
                        .px(px(10.))
                        .rounded(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(13.5))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgba_a(0xffffff, 0.05)))
                        .focus_visible(|s| s.bg(rgba_a(0xffffff, 0.09)))
                        .child(value)
                        .when(on, |d| d.child(icon("check", 14., TEXT)))
                        .on_tap(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.home.draft = options.clone();
                            this.close_picker(window, cx);
                        }))
                        .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                            let next = match e.keystroke.key.as_str() {
                                "down" => (k + 1) % n,
                                "up" => (k + n - 1) % n,
                                _ => return,
                            };
                            this.home.choice_focus[next].focus(window, cx);
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .collect();
            (rows, n)
        };
        let x = dock_left + 10. + i as f32 * (dock_w - 20.) / cols.len() as f32;
        // The strip is the card's last child, 10 inside it.
        let y = h - (above + 10. + STRIP_H + 6.) - (n as f32 * CHOICE_H + 14.);
        Some(self.menu_box(x, y.max(8.), opened, 0., window, cx, rows))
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
                .focus_visible(|s| s.border_2().border_color(rgb(ACCENT)))
                .child(icon("link", 17., ACCENT))
                .child(text)
        };
        let copied = (clip > 0).then(|| {
            let text = if clip > 1 { format!("{clip} copied links") } else { crate::ui::short(&bare(&self.home.clip[0]), 24) };
            chip("clip", text).tab_index(0).on_tap(cx.listener(|this, _: &ClickEvent, window, cx| {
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
                .on_tap(cx.listener(|this, _: &ClickEvent, window, cx| {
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
        let (probe_kind, probe_dur, probe_size) = if typed && links.len() == 1 {
            self.probe_meta(&links[0])
        } else {
            (None, None, None)
        };
        let is_live = probe_kind == Some("live");
        let part_active = can_choose_part(probe_kind, self.home.whole, probe_dur)
            && is_part_active(self.home.part_start, self.home.part_end, probe_dur);
        let (label, detail): (String, Option<String>) = if is_live {
            ("Record live".into(), self.home.stop_preset.button_detail().map(String::from))
        } else if part_active {
            let est = estimate_part_bytes(probe_size, self.home.part_start, self.home.part_end, probe_dur)
                .map(fmt_bytes_short);
            ("stash this part".into(), est)
        } else {
            (button_label(count), None)
        };
        let aria = match &detail {
            Some(d) => format!("{label} {d}"),
            None => label.clone(),
        };
        let go = div()
            .id("go")
            .role(gpui::Role::Button)
            .aria_label(aria)
            .tab_index(0)
            .flex_none()
            .h(px(44.))
            .px(px(if count > 1 || detail.is_some() { 18. } else { 26. }))
            .rounded(px(22.))
            .bg(rgb(TEXT))
            .text_color(rgb(0x0e0e0e))
            .text_size(px(15.5))
            .font_weight(FontWeight::SEMIBOLD)
            .flex()
            .items_center()
            .gap(px(6.))
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0xffffff)))
            .focus_visible(|s| s.border_2().border_color(rgb(ACCENT)))
            .when(is_live, |d| d.child(div().w(px(7.)).h(px(7.)).rounded(px(4.)).bg(rgb(RED))))
            .child(label)
            .when_some(detail, |d, det| d.child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(rgb(0x5a5a5a)).child(det)))
            .on_tap(cx.listener(|this, _: &ClickEvent, window, cx| this.stash(window, cx)));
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
        let card = (typed && !links.is_empty()).then(|| {
            let content = self.preview(&links, window, cx);
            let card = self.home.grow.wrap(div().rounded(px(22.)).bg(rgb(0x1d1d1d)), 0., content, still, window);
            dock().bottom(px(above - 14. * (1. - e))).opacity(e).child(card)
        });
        if card.is_none() {
            self.home.grow = Grow::default();
        }
        let menu = card.is_some().then(|| {
            let (kind, dur, _) = if links.len() == 1 { self.probe_meta(&links[0]) } else { (None, None, None) };
            let cols = columns_for(kind.filter(|&k| k != "playlist"), self.home.draft.mode == Mode::Audio, dur, self.home.whole);
            self.picker_menu(&cols, dock_left, dock_w, h, above, window, cx)
        });
        let tip = if typed || self.home.note.is_some() { None } else { self.coffee_card(cx).map(|c| dock().bottom(px(above)).child(c)) };
        let note = self.home.note.clone().filter(|_| card.is_none()).map(|n| dock().bottom(px(above)).flex().justify_center().text_size(px(13.)).text_color(rgb(T2)).child(n));

        div().size_full().relative().child(field).children(card).children(tip).children(note).child(bar).children(menu.flatten())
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
    fn no_dot_leaves_the_disc_even_during_a_wave() {
        let (w, h, cx, cy) = (2560., 1400., 1316., 674.);
        let edge = REACH * 1.35;
        let coin = From { x: 1600., y: 700., r: 90., cell: 16. };
        let mut farthest = 0f32;
        for i in 0..1200 {
            let t = i as f32 * 0.01;
            for from in [None, Some(&coin)] {
                // The coin's own disc is the one large round dot; it is the picture it opens from.
                for d in dots(w, h, cx, cy, t, false, from).iter().filter(|d| !d.square && d.r < 3.) {
                    let out = (d.x - cx).hypot(d.y - cy);
                    assert!(out <= edge, "{out} at {t}");
                    farthest = farthest.max(out);
                }
            }
        }
        assert!(farthest > REACH, "a wave still carries past the resting dots");
    }

    #[test]
    fn the_strip_follows_the_link_and_the_words() {
        assert_eq!(columns(Some("video"), false), [Col::Format, Col::Quality, Col::Subtitles]);
        assert_eq!(columns(None, false).len(), 3, "several links, or not read yet");
        assert_eq!(columns(Some("video"), true), [Col::Format]);
        for kind in ["gif", "photo", "file", "audio"] {
            assert!(columns(Some(kind), false).is_empty(), "{kind}");
        }
        let o = Options::default();
        for col in [Col::Format, Col::Quality, Col::Subtitles] {
            assert!(col.choices(&o).iter().any(|c| *c == o), "{col:?}: what is set is one of the choices");
            assert!(col.choices(&o).iter().all(|c| c.validate().is_ok()));
        }
        assert_eq!(Col::Quality.value(&Options { max_height: Some(360), ..o.clone() }), "360p");
        assert_eq!(columns_for(Some("video"), false, Some(2530), false), vec![Col::Format, Col::Quality, Col::Subtitles, Col::Part]);
        assert_eq!(columns_for(Some("video"), true, Some(2530), false), vec![Col::Format, Col::Part]);
        assert_eq!(columns_for(Some("audio"), false, Some(180), false), vec![Col::Part]);
        assert_eq!(columns_for(Some("live"), false, None, false), vec![Col::StopAfter]);
        assert!(columns_for(Some("video"), false, None, false).iter().all(|c| *c != Col::Part));
        assert!(columns_for(Some("video"), false, Some(2530), true).is_empty());
        assert!(columns_for(Some("playlist"), false, Some(2530), false).is_empty());
        for kind in ["gif", "photo", "file"] {
            assert!(columns_for(Some(kind), false, Some(10), false).is_empty(), "{kind}");
        }
    }

    #[test]
    fn bar_words_and_link_shapes() {
        assert_eq!((button_label(0), button_label(1), button_label(4), button_label(100)), ("stash".into(), "stash".into(), "stash 4 links".into(), "stash 100 links".into()));
        assert!(video_in_list("https://www.youtube.com/watch?v=a&list=b"));
        assert!(!video_in_list("https://www.youtube.com/playlist?list=b"));
        assert_eq!(host_of("https://www.youtube.com/watch?v=1"), "youtube.com");
        assert_eq!(bare("https://www.youtu.be/dQw4"), "youtu.be/dQw4");
        assert_eq!(base_name(std::path::Path::new("/home/a/Downloads/stash")), "Downloads/stash");
    }
}
