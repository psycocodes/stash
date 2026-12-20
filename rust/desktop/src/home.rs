//! Home (artifact `home`, "Final render", and the desktop frame of the onboarding artifact): the
//! arrow mark centred on a halo of dots (Bloom start, Ripple idle, Android teal, spacing "Yours"),
//! the name and one line under it, and the Paste field with the three examples. Home shows only
//! Home on every size. A pasted link is read in place (the embed card); Download queues it and
//! opens its Download page.

use crate::field::Key;
use crate::theme::*;
use crate::ui::{StashApp, Tab, icon};
use download_engine::command::Command;
use download_engine::http::Http;
use download_engine::model::Extracted;
use download_engine::{Options, extract};
use gpui::{
    Bounds, ClickEvent, Context, Div, FontWeight, Image, ImageFormat, KeyDownEvent, ObjectFit, Pixels, Task, Window, canvas, div, fill, img, point,
    prelude::*, px, size,
};
use std::io::Read;
use std::sync::Arc;
use std::time::Instant;

/// The arrow on Home's 5 × 6 dot grid, `[column, row]` (home.html `ARW`).
pub const ARROW: [(i32, i32); 10] = [(2, 0), (2, 1), (2, 2), (0, 3), (2, 3), (4, 3), (1, 4), (2, 4), (3, 4), (2, 5)];
/// Dot pitch, halo radius and the Bloom start's length (home.html).
pub const PITCH: f32 = 16.;
pub const HALO: f32 = 170.;
pub const BLOOM_S: f32 = 1.8;
/// Desktop frame: Home's column, its padding, and the space under the Paste block.
pub const COL_W: f32 = 420.;
const VIEW_TOP: f32 = 40.;
/// The three examples under the Paste box (home.html `EXS`).
pub const EXAMPLES: [(&str, &str); 3] = [("YouTube video", "youtube.com/watch?v=dQw4w9WgXcQ"), ("Instagram reel", "instagram.com/reel/C1x2y3"), ("X post", "x.com/stash/status/1820")];

pub enum Probe {
    Idle,
    Loading(String),
    Ready(String, Box<Extracted>),
    Failed(String, String),
}

pub struct Home {
    /// Options for the next Stash: the remembered preferences.
    pub draft: Options,
    /// When the Bloom start began (it plays once per launch).
    pub bloom: Instant,
    pub clip: Option<String>,
    pub clip_seen: Option<String>,
    pub command: Option<Result<Command, String>>,
    pub probe: Probe,
    probe_task: Option<Task<()>>,
    thumb_task: Option<Task<()>>,
}

impl Home {
    pub fn new(draft: Options) -> Home {
        Home { draft, bloom: Instant::now(), clip: None, clip_seen: None, command: None, probe: Probe::Idle, probe_task: None, thumb_task: None }
    }
}

/// Where Home's pieces sit in a window `w`×`h` (the desktop frame's numbers: column 420, top 40,
/// field 64 px with its middle 146 px above the bottom). `extra` is the embed card's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub left: f32,
    pub stage_top: f32,
    pub stage_h: f32,
    /// Centre of the arrow (window coordinates).
    pub cx: f32,
    pub cy: f32,
    pub field_top: f32,
    pub hint_top: f32,
}

pub fn layout(w: f32, h: f32, extra: f32) -> Layout {
    let left = ((w - COL_W) / 2.).max(72.);
    let field_top = h - 178.;
    let hint_top = field_top - 28.;
    let stage_h = (hint_top - 26. - extra - VIEW_TOP).max(160.);
    let (_, cy) = arrow_anchor(h, VIEW_TOP, stage_h);
    Layout { left, stage_top: VIEW_TOP, stage_h, cx: left + COL_W / 2., cy, field_top, hint_top }
}

/// home.html's formula: the arrow's row `ar` sits a little above the middle of the frame (halo
/// −72), snapped to the grid. Returns (rows, centre y) for a stage at `top` of height `stage_h`.
pub fn arrow_anchor(frame_h: f32, top: f32, stage_h: f32) -> (i32, f32) {
    let rows = (stage_h / PITCH).floor() as i32;
    let oy = (stage_h - (rows - 1) as f32 * PITCH) / 2.;
    // JS Math.round(-72 / 16) is -4 (it rounds .5 up).
    let ar = ((frame_h / 2. - top - 75. - oy) / PITCH).round() as i32 + (-72f32 / PITCH + 0.5).floor() as i32;
    let ar = ar.clamp(1, (rows - 9).max(1));
    (ar, top + oy + (ar as f32 + 2.5) * PITCH)
}

/// One dot of the field: position, radius, colour, alpha. Arrow squares come back with `square`.
pub struct Dot {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub c: [f32; 3],
    pub a: f32,
    pub square: bool,
}

/// Home's dot field at `t` seconds after the Bloom start began (home.html round 6 `grid`): Bloom
/// lights the arrow from its middle and opens one ring; then the Ripple idle sends a faint ring out
/// every 6.5 s. `still` draws the resting state (reduced motion).
pub fn dots(stage: Bounds<Pixels>, cy: f32, t: f32, still: bool) -> Vec<Dot> {
    let (x0, y0) = (f32::from(stage.origin.x), f32::from(stage.origin.y));
    let (w, h) = (f32::from(stage.size.width), f32::from(stage.size.height));
    let cols = (((w / PITCH).floor() as i32) - 1) | 1;
    let rows = (h / PITCH).floor() as i32;
    let ox = (w - (cols - 1) as f32 * PITCH) / 2.;
    let oy = (h - (rows - 1) as f32 * PITCH) / 2.;
    let ac = (cols - 5) / 2;
    let ar = (((cy - y0 - oy) / PITCH) - 2.5).round() as i32;
    let (cx, cyy) = (x0 + ox + (ac + 2) as f32 * PITCH, y0 + oy + (ar as f32 + 2.5) * PITCH);
    let t = if still { 99. } else { t };
    let ti = t - BLOOM_S;
    let blend = sm(0., 0.9, ti);
    let mut out = Vec::with_capacity((cols * rows) as usize);
    for r in 0..rows {
        for c in 0..cols {
            let (px_, py_) = (x0 + ox + c as f32 * PITCH, y0 + oy + r as f32 * PITCH);
            let d = ((px_ - cx).powi(2) + (py_ - cyy).powi(2)).sqrt();
            let arrow = ARROW.iter().find(|(ac2, ar2)| ac + ac2 == c && ar + ar2 == r);
            let mut mask = 1. - sm(HALO * 0.35, HALO, d);
            let (mut sf, mut glow, mut on) = (1f32, 0f32, 0f32);
            if ti < 0. {
                let rr = t * 230.;
                if let Some((a, b)) = arrow {
                    let a2 = ((*a as f32 - 2.).powi(2) + (*b as f32 - 2.5).powi(2)).sqrt();
                    on = sm(a2 * 0.16, a2 * 0.16 + 0.45, t);
                }
                sf = 1. - sm(rr - 30., rr, d);
                glow = (-((d - rr).powi(2)) / 300.).exp() * (1. - sm(1.2, 1.8, t));
            } else if arrow.is_some() {
                on = 1.;
            } else if !still {
                let rr = (ti % 6.5) * 36. + 18.;
                glow = (-((d - rr).powi(2)) / 220.).exp() * (1. - rr / 220.).max(0.) * 0.42 * blend;
            }
            mask *= sf;
            if mask <= 0.02 && on <= 0. {
                continue;
            }
            if arrow.is_some() && on > 0. {
                let s = PITCH * (0.34 + 0.4 * on);
                let a = (0.35 * (on * 4.).min(1.)).max(on) * mask.max(0.6);
                out.push(Dot { x: px_, y: py_, r: s / 2., c: mix3(TEAL_F, TEAL_ON, on), a, square: true });
            } else {
                out.push(Dot { x: px_, y: py_, r: 1.5 + glow * 0.9, c: mix3(TEAL_F, TEAL_ON, glow.min(1.)), a: (mask * (0.75 + glow * 0.9)).min(1.), square: false });
            }
        }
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

/// Read an image from the web (at most 8 MB) and tell GPUI its format from its first bytes.
pub fn fetch_image(url: &str) -> Option<Image> {
    let stream = Http::new().open(url, &[], None).ok().filter(|s| (200..300).contains(&s.status))?;
    let mut bytes = Vec::new();
    stream.reader.take(8 << 20).read_to_end(&mut bytes).ok()?;
    let format = match bytes.as_slice() {
        [0xFF, 0xD8, ..] => ImageFormat::Jpeg,
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [b'G', b'I', b'F', ..] => ImageFormat::Gif,
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => ImageFormat::Webp,
        _ => return None, // AVIF and others: keep the generic tile rather than a broken picture
    };
    Some(Image::from_bytes(format, bytes))
}

pub fn fmt_duration(s: u64) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn host_of(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.trim_start_matches("www.").to_string()
}

impl StashApp {
    pub fn check_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let link = download_engine::links::extract_links(&text).into_iter().next();
        if link.is_some() && link != self.home.clip_seen && self.link.text.is_empty() {
            self.home.clip = link;
            cx.notify();
        }
    }

    /// Paste at the caret (Ctrl+V anywhere, or the paste button).
    pub fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        if self.onboarding.is_some() {
            return;
        }
        if self.tab != Tab::Home {
            self.show(Tab::Home, window, cx);
        }
        self.home.clip_seen = self.home.clip.take().or(Some(text.trim().to_string()));
        self.link.paste(&text);
        self.link_changed(cx);
    }

    fn link_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match self.link.key(e) {
            Key::Changed => self.link_changed(cx),
            Key::Moved => cx.notify(),
            Key::Submit => self.stash(window, cx),
            Key::Escape => {
                self.link.clear();
                self.link_changed(cx);
            }
            Key::Ignored => {}
        }
    }

    /// The field changed: parse it (no network) and read the first link with the same extractor
    /// the download will use, so the embed card shows what the site really returned.
    pub fn link_changed(&mut self, cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        let text = self.link.text.clone();
        let cmd = (!text.trim().is_empty()).then(|| core.engine.preview(&text, &self.home.draft));
        let first = cmd.as_ref().and_then(|c| c.as_ref().ok()).and_then(|c| c.urls.first().cloned().zip(Some(c.options.clone())));
        let probing = match &self.home.probe {
            Probe::Loading(u) | Probe::Ready(u, _) | Probe::Failed(u, _) => Some(u.clone()),
            Probe::Idle => None,
        };
        self.home.command = cmd;
        match first {
            None => {
                self.home.probe = Probe::Idle;
                self.home.probe_task = None;
            }
            Some((url, _)) if probing.as_ref() == Some(&url) => {}
            Some((url, options)) => {
                self.home.probe = Probe::Loading(url.clone());
                self.home.probe_task = Some(cx.spawn(async move |this, cx| {
                    let u = url.clone();
                    let r = cx.background_spawn(async move { extract::extract(&Http::new(), &u, &options) }).await;
                    let _ = this.update(cx, |app, cx| {
                        if matches!(&app.home.probe, Probe::Loading(x) if *x == url) {
                            if let Ok(Extracted::Media(m)) = &r
                                && let Some(t) = m.thumbnail.clone()
                            {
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

    /// Fetch a link's thumbnail off the UI thread, with the engine's own HTTP client.
    fn load_thumb(&mut self, link: String, url: String, cx: &mut Context<Self>) {
        self.home.thumb_task = Some(cx.spawn(async move |this, cx| {
            let image = cx.background_spawn(async move { fetch_image(&url) }).await;
            if let Some(i) = image {
                let _ = this.update(cx, |app, cx| {
                    app.thumbs.insert(link, Arc::new(i));
                    cx.notify();
                });
            }
        }));
    }

    /// Queue what is in the field and open its Download page.
    pub fn stash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        if self.link.text.trim().is_empty() {
            return;
        }
        match core.engine.submit(&self.link.text, &self.home.draft) {
            Ok(jobs) => {
                core.runner.kick();
                self.home.clip_seen = self.home.clip.take().or_else(|| jobs.first().map(|j| j.url.clone()));
                self.link.clear();
                self.home.command = None;
                self.home.probe = Probe::Idle;
                self.home.probe_task = None;
                let n = jobs.len();
                if let Some(j) = jobs.first() {
                    self.queue.open(j.id);
                }
                self.show(Tab::Queue, window, cx);
                self.say(if n == 1 { "Added to Queue".to_string() } else { format!("Added {n} links to Queue") }, false);
            }
            Err(e) => self.say(e, true),
        }
        cx.notify();
    }

    fn embed(&self, cx: &mut Context<Self>) -> Option<Div> {
        let cmd = self.home.command.as_ref()?;
        let cmd = match cmd {
            Ok(c) if !c.urls.is_empty() => c,
            Ok(_) => return Some(div().mb(px(10.)).text_size(px(12.5)).text_color(rgb(T3)).text_center().child("No link in that text yet.")),
            Err(e) => return Some(div().mb(px(10.)).text_size(px(12.5)).text_color(rgb(RED_SOFT)).text_center().child(e.clone())),
        };
        let url = &cmd.urls[0];
        let host = host_of(url);
        let audio = cmd.options.mode == download_engine::Mode::Audio;
        let (title, sub) = match &self.home.probe {
            Probe::Ready(_, x) => match x.as_ref() {
                Extracted::Media(m) => {
                    let kind = if m.filename.is_some() && m.duration.is_none() { "file" } else if audio { "audio" } else { "video" };
                    let mut sub = format!("{host} · {kind}");
                    if let Some(d) = m.duration {
                        sub.push_str(&format!(" · {}", fmt_duration(d)));
                    }
                    (m.title.clone(), sub)
                }
                Extracted::Playlist(p) => (p.title.clone(), format!("{host} · playlist · {} items", p.entries.len())),
            },
            Probe::Failed(_, e) => (host.clone(), crate::ui::short(e, 60)),
            _ => (host.clone(), format!("{host} · reading the link…")),
        };
        let many = cmd.urls.len();
        let thumb = self.thumbs.get(url).cloned();
        let tile = div().w(px(86.)).h(px(48.4)).rounded(px(14.)).flex_none().overflow_hidden();
        let tile = match thumb {
            Some(i) => tile.child(img(i).size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)),
            None => tile
                .bg(gpui::linear_gradient(150., gpui::linear_color_stop(rgb(0x1f6f6b), 0.), gpui::linear_color_stop(rgb(0x0f2e2c), 1.)))
                .flex()
                .items_center()
                .justify_center()
                .font_family(MONO)
                .font_weight(FontWeight::BOLD)
                .text_size(px(14.))
                .text_color(rgb(0xE9FFFC))
                .child(host.chars().take(2).collect::<String>().to_uppercase()),
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .p(px(8.))
                .mb(px(10.))
                .rounded(px(22.))
                .bg(rgb(0x171717))
                .shadow(vec![hairline(rgba_a(0xffffff, 0.07))])
                .child(tile)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(13.5)).font_weight(FontWeight::MEDIUM).truncate().child(title))
                        .child(div().font_family(MONO).text_size(px(10.5)).text_color(rgb(T3)).truncate().child(sub)),
                )
                .child(
                    div()
                        .id("embed-dl")
                        .flex_none()
                        .h(px(36.))
                        .px(px(14.))
                        .rounded(px(18.))
                        .bg(rgb(0xE9FFFC))
                        .text_color(rgb(INK))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(13.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .child(if many > 1 { format!("Download {many}") } else { "Download".into() })
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.stash(window, cx))),
                ),
        )
    }

    pub fn page_home(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let embed = self.embed(cx);
        let extra = if embed.is_some() { 74.4 } else { 0. };
        let l = layout(w, h, extra);
        let still = self.reduce_motion();
        let t = self.home.bloom.elapsed().as_secs_f32();
        if !still {
            window.request_animation_frame(); // Bloom, then the Ripple idle
        }
        let (stage_left, stage_top, stage_h, cy) = (l.left, l.stage_top, l.stage_h, l.cy);
        let field = canvas(
            move |_, _, _| (),
            move |_, _, window, _| {
                let stage = Bounds { origin: point(px(stage_left), px(stage_top)), size: size(px(COL_W), px(stage_h)) };
                paint_dots(&dots(stage, cy, t, still), window);
            },
        )
        .absolute().top_0().left_0()
        .size_full();
        // The name fades in with the Bloom: 0 until 55 % of 2.2 s, then up, ease-out.
        let name_alpha = if still { 1. } else { ease_out_css(((t / 2.2) - 0.55).max(0.) / 0.45) };
        let focused = self.link.focus.is_focused(window);
        let has_text = !self.link.text.is_empty();
        let col = |top: f32| div().absolute().left(px(l.left + 18.)).w(px(COL_W - 36.)).top(px(top));
        let hint = match (&self.home.clip, has_text) {
            (Some(link), false) => {
                let link = link.clone();
                let host = format!("{}/…", host_of(&link));
                Some(
                    div()
                        .id("clip-hint")
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.))
                        .h(px(18.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .text_color(rgb(T3))
                        .child(icon("link", 14., T3))
                        .child("Copied just now:")
                        .child(div().font_family(MONO).text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(rgb(T2)).child(host))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.home.clip = None;
                            this.home.clip_seen = Some(link.clone());
                            this.link.set(link.clone());
                            this.link_changed(cx);
                        })),
                )
            }
            _ => None,
        };
        let go_icon = if has_text { "dl" } else { "paste" };
        let field_box = div()
            .id("link-field")
            .track_focus(&self.link.focus)
            .on_key_down(cx.listener(Self::link_key))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.link.focus.focus(window, cx)))
            .h(px(64.))
            .rounded(px(32.))
            .bg(rgb(0x1a1a1a))
            .shadow(vec![hairline(rgba_a(0xffffff, if focused { 0.12 } else { 0.06 }))])
            .flex()
            .items_center()
            .gap(px(10.))
            .pl(px(20.))
            .pr(px(12.))
            .cursor_text()
            .child(self.link.view(
                focused,
                "Paste a link",
                |d| d.font_family(MONO).text_size(px(13.)).text_color(rgb(TEXT)),
                |d| d.text_size(px(16.)).text_color(rgb(T3)),
                rgb(TEXT),
            ))
            .child(
                div()
                    .id("go")
                    .role(gpui::Role::Button)
                    .aria_label(if has_text { "Download" } else { "Paste a link" })
                    .aria_keyshortcuts(crate::ui::KEYS[4])
                    .size(px(40.))
                    .flex_none()
                    .rounded(px(20.))
                    .bg(rgb(TEXT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(icon(go_icon, if has_text { 18. } else { 20. }, INK))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        if this.link.text.is_empty() {
                            this.paste(window, cx)
                        } else {
                            this.stash(window, cx)
                        }
                    })),
            );
        let examples = div()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(6.))
            .child(div().w_full().text_center().text_size(px(11.5)).text_color(rgb(T3)).child("Or try one"))
            .children(EXAMPLES.iter().enumerate().map(|(i, (label, url))| {
                let url = format!("https://{url}");
                div()
                    .id(("example", i))
                    .px(px(12.))
                    .py(px(7.))
                    .rounded(px(99.))
                    .bg(rgb(0x171717))
                    .shadow(vec![hairline(rgba_a(0xffffff, 0.07))])
                    .font_family(MONO)
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(T2))
                    .cursor_pointer()
                    .child(label.to_string())
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.link.set(url.clone());
                        this.link.focus.focus(window, cx);
                        this.link_changed(cx);
                    }))
            }));
        div()
            .size_full()
            .relative()
            .child(field)
            .child(
                div()
                    .absolute()
                    .left(px(l.left))
                    .w(px(COL_W))
                    .top(px(l.cy + 75.6))
                    .flex()
                    .flex_col()
                    .items_center()
                    .opacity(name_alpha)
                    .child(div().text_size(px(32.)).font_weight(FontWeight::SEMIBOLD).line_height(px(38.)).child("stash"))
                    .child(div().mt(px(2.)).text_size(px(14.)).text_color(rgb(T3)).child("Paste a link to save it")),
            )
            .when_some(embed, |d, e| d.child(col(l.hint_top - extra).child(e)))
            .when_some(hint, |d, hnt| d.child(col(l.hint_top).child(hnt)))
            .child(col(l.field_top).child(field_box))
            .child(col(l.field_top + 74.).child(examples))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_sits_where_the_desktop_frame_puts_it() {
        // Measured on the onboarding artifact's desktop frame (1440 × 900): --cy = 345.95.
        let l = layout(1440., 900., 0.);
        assert_eq!(l.stage_h, 628.);
        assert!((l.cy - 346.).abs() < 0.5, "{}", l.cy);
        assert_eq!(l.left, 510.);
        assert_eq!(l.field_top, 722.);
    }

    #[test]
    fn bloom_lights_the_arrow_and_settles_into_the_halo() {
        let stage = Bounds { origin: point(px(510.), px(40.)), size: size(px(420.), px(628.)) };
        let early = dots(stage, 346., 0.05, false);
        let rest = dots(stage, 346., 9., true);
        assert_eq!(rest.iter().filter(|d| d.square).count(), 10, "the whole arrow at rest");
        assert!(early.len() < rest.len(), "the field opens out from the middle");
        let sq = rest.iter().find(|d| d.square).unwrap();
        assert_eq!(sq.c, TEAL_ON);
        assert!(rest.iter().all(|d| ((d.x - 720.).powi(2) + (d.y - 346.).powi(2)).sqrt() <= HALO + 1.), "dots stay inside the halo");
    }

    #[test]
    fn hosts_drop_www() {
        assert_eq!(host_of("https://www.youtube.com/watch?v=1"), "youtube.com");
        assert_eq!(host_of("x.com/a"), "x.com");
    }
}
