//! The first run (desk mock-up `onb`, "First run size 145 %"): links drift behind; the arrow coin
//! is the button; on the tap it slides left and stays there, still pointing right, for the
//! notifications page and the folder page; then it opens into Home.

use crate::home::{ARROW, From, base_name};
use crate::theme::*;
use crate::ui::{Tap, StashApp, icon};
use gpui::{
    App, Bounds, ClickEvent, Context, Div, FontWeight, KeyDownEvent, PathBuilder, Pixels, Stateful, TextAlign, TextRun, Window, canvas, div, fill, font,
    linear_color_stop, linear_gradient, point, prelude::*, px, size,
};
use std::time::Instant;

const LINKS: [&str; 10] = [
    "youtube.com/watch?v=dQw4w9WgXcQ",
    "instagram.com/reel/C1x2y3",
    "x.com/i/status/1820",
    "soundcloud.com/night-drive/side-b",
    "reddit.com/r/earthporn",
    "vimeo.com/76979871",
    "archive.org/details/tour",
    "open the original upload",
    "tiktok.com/@coast/video/72",
    "pinterest.com/pin/5518",
];
const BG: u32 = 0x0e0e0e;
/// The coin's way to the left after the tap, and a page's words fading out.
const SLIDE: f32 = 0.72;
const FADE: f32 = 0.15;
/// After Grant: the tick, then the next page.
const TICK: f32 = 0.35;
const GRANTED: f32 = 1.1;

pub struct Onboarding {
    /// 1 Welcome, 2 notifications, 3 folder.
    step: u8,
    born: Instant,
    tapped: Option<Instant>,
    /// When this page's words began to arrive.
    stepped: Instant,
    /// The words are fading out on the way to this page; 0 is Home.
    leaving: Option<(u8, Instant)>,
    granted: Option<Instant>,
}

impl Onboarding {
    pub fn new(_still: bool) -> Onboarding {
        let now = Instant::now();
        Onboarding { step: 1, born: now, tapped: None, stepped: now - std::time::Duration::from_secs(9), leaving: None, granted: None }
    }

    fn go(&mut self, to: u8) {
        self.leaving.get_or_insert((to, Instant::now()));
    }

    fn tap(&mut self) {
        if self.step == 1 && self.tapped.is_none() {
            self.tapped = Some(Instant::now());
            self.go(2);
        }
    }
}

/// Where the words and the coin sit: (words' left, coin's centre x, coin's size, sizes' factor).
/// Welcome is words then coin; the other pages put the coin first. `words` is Welcome's text width.
fn layout(w: f32, step: u8, words: f32) -> (f32, f32, f32, f32) {
    let z = (w / 812.).min(1.45);
    if step == 1 {
        let (d, gap) = (124. * z, 44. * z);
        let left = (w - words - gap - d) / 2.;
        (left, left + words + gap + d / 2., d, z)
    } else {
        let (d, gap) = (170. * z, 56. * z);
        let left = (w - 386. * z - gap - d) / 2.;
        (left + d + gap, left + d / 2., d, z)
    }
}

/// How lit row `r` of the coin's arrow is, `t` seconds in: a head with a fading trail.
fn trail(r: f32, t: f32) -> f32 {
    let d = (t * 4.83).rem_euclid(11.) - r;
    if d < -0.5 {
        0.
    } else if d < 0. {
        1. + d * 2.
    } else {
        (-d * 0.75).exp()
    }
}

fn rnd(i: usize) -> f32 {
    let v = (i as f64 * 127.1 + 11.7).sin() * 43758.5453;
    (v - v.floor()) as f32
}

fn text_width(window: &mut Window, text: &str, family: &'static str, size_: f32, weight: FontWeight) -> f32 {
    let mut f = font(family);
    f.weight = weight;
    let run = TextRun { len: text.len(), font: f, color: rgb(TEXT), background_color: None, underline: None, strikethrough: None };
    f32::from(window.text_system().shape_line(text.to_string().into(), px(size_), &[run], None).width())
}

/// Rows of links drifting left and right, with a soft light running along each.
fn paint_links(w: f32, h: f32, t: f32, window: &mut Window, cx: &mut App) {
    let lh = 34. * 63. / 50.;
    let fs = (lh * 0.42_f32).round();
    let mut f = font(MONO);
    f.weight = FontWeight::MEDIUM;
    let run = |len: usize, c: u32| TextRun { len, font: f.clone(), color: rgb(c), background_color: None, underline: None, strikethrough: None };
    let mut i = 0;
    let mut y = lh / 2.;
    while y < h + lh {
        let s: String = (0..3).map(|j| LINKS[(i * 3 + j) % LINKS.len()]).collect::<Vec<_>>().join("     ") + "     ";
        let width = f32::from(window.text_system().shape_line(s.clone().into(), px(fs), &[run(s.len(), 0x333332)], None).width()).max(1.);
        let o = (t * (7. + rnd(i) * 9.)) % width;
        let mut q = if i % 2 == 1 { -o } else { o - width };
        let step = width / s.len() as f32;
        let glint = (t * 60. + i as f32 * 70.) % (w * 3.) - w;
        while q < w {
            // Every two letters take their grey from how near the light is; equal neighbours share a run.
            let mut runs: Vec<TextRun> = Vec::new();
            for (k, pair) in (0..s.len()).step_by(2).map(|a| (a, 2.min(s.len() - a))) {
                let v = (1. - (q + (k as f32 + 1.) * step - glint).abs() / 130.).clamp(0., 1.);
                let grey = 0x33 + ((0xa9 - 0x33) as f32 * (v * 16.).round() / 16.) as u32;
                let c = grey << 16 | grey << 8 | grey.saturating_sub(if grey > 0x33 { 4 } else { 1 });
                match runs.last_mut() {
                    Some(r) if r.color == rgb(c) => r.len += pair,
                    _ => runs.push(run(pair, c)),
                }
            }
            let line = window.text_system().shape_line(s.clone().into(), px(fs), &runs, None);
            let _ = line.paint(point(px(q), px(y - lh / 2.)), px(lh), TextAlign::Left, None, window, cx);
            q += width;
        }
        i += 1;
        y += lh;
    }
}

fn quad(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds { origin: point(px(x), px(y)), size: size(px(w.max(0.)), px(h.max(0.))) }
}

/// The darkness rising from below and the shade behind the group in the middle, `span` wide.
fn paint_shade(w: f32, h: f32, span: (f32, f32), window: &mut Window) {
    let dim = |a: f32| rgba_a(BG, a);
    let down = |a: f32, b: f32| linear_gradient(180., linear_color_stop(dim(a), 0.), linear_color_stop(dim(b), 1.));
    let across = |a: f32, b: f32| linear_gradient(90., linear_color_stop(dim(a), 0.), linear_color_stop(dim(b), 1.));
    let (top, mid, end) = (h * 0.51, h * 0.69, h * 0.87);
    window.paint_quad(fill(quad(0., top, w, mid - top), down(0., 0.5)));
    window.paint_quad(fill(quad(0., mid, w, end - mid), down(0.5, 1.)));
    window.paint_quad(fill(quad(0., end, w, h - end), dim(1.)));
    let (a, b) = span;
    window.paint_quad(fill(quad(a - 120., 0., 114., h), across(0., 0.93)));
    window.paint_quad(fill(quad(a - 6., 0., b - a + 12., h), dim(0.93)));
    window.paint_quad(fill(quad(b + 6., 0., 114., h), across(0.93, 0.)));
    window.paint_quad(fill(quad(0., 0., w, h), dim(0.13)));
}

/// The disc and its arrow, pointing right.
fn paint_coin(x: f32, y: f32, d: f32, light: Option<f32>, window: &mut Window) {
    let disc = |cx: f32, cy: f32, side: f32, r: f32, c: gpui::Hsla| fill(quad(cx - side / 2., cy - side / 2., side, side), c).corner_radii(px(r));
    window.paint_quad(disc(x, y, d, d / 2., rgb(0x1e1e1e)));
    let cell = d * 0.092;
    for (col, row) in ARROW {
        let b = light.map_or(0., |t| trail(row as f32, t));
        let q = cell * 0.8 * (1. + 0.14 * b);
        let (px_, py) = (x + (row as f32 - 2.5) * cell, y - (col - 2) as f32 * cell);
        if b > 0.3 {
            window.paint_quad(disc(px_, py, q * 1.7, q * 0.5, rgba_a(0xffffff, b * 0.16)));
        }
        window.paint_quad(disc(px_, py, q, q * 0.16, rgb3(mix3([172., 172., 170.], [255.; 3], b), 1.)));
    }
}

/// The granted chip's tick, a muted gray.
fn tick(side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let c = b.center();
            let (x, y, k) = (f32::from(c.x), f32::from(c.y), side / 24.);
            let p = |dx: f32, dy: f32| point(px(x + (dx - 12.) * k), px(y + (dy - 12.) * k));
            let mut path = PathBuilder::stroke(px(2.8 * k));
            path.move_to(p(5., 12.5));
            path.line_to(p(9.5, 17.));
            path.line_to(p(19., 7.5));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(0x8c8c89));
            }
        },
    )
    .size_full()
}

/// One of the big buttons under a page's words.
fn button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div().id(id).role(gpui::Role::Button).aria_label(label).tab_index(0).h(px(54.)).px(px(28.)).flex_none().flex().items_center().rounded(px(27.)).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).whitespace_nowrap().cursor_pointer().child(label)
}

impl StashApp {
    fn finish_onboarding(&mut self, from: From, window: &mut Window, cx: &mut Context<Self>) {
        self.onboarding = None;
        self.set_settings(|s| s.onboarded = true, cx);
        if self.core.as_ref().is_ok_and(|c| c.engine.folders().folders.is_empty()) {
            self.add_starter_folders(cx);
        }
        // Home grows out of the coin; with Less motion it is simply there.
        self.home.bloom = Instant::now();
        self.home.from = (!self.reduce_motion()).then_some(from);
        self.link.focus.focus(window, cx);
    }

    fn grant(&mut self, cx: &mut Context<Self>) {
        let Some(o) = &mut self.onboarding else { return };
        if o.granted.is_some() {
            return;
        }
        o.granted = Some(Instant::now());
        // On the desktop there is nothing to ask the system for: notifications are turned on.
        self.set_settings(
            |s| {
                s.notify_done = true;
                s.notify_fail = true;
            },
            cx,
        );
    }

    pub fn onboarding_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if matches!(e.keystroke.key.as_str(), "enter" | "space")
            && let Some(o) = &mut self.onboarding
        {
            o.tap();
            cx.notify();
        }
    }

    pub fn render_onboarding(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let still = self.reduce_motion();
        let z = (w / 812.).min(1.45);
        let sub = (13.5 * z).max(14.);
        let words = text_width(window, "stash", WORDMARK, 73. * z, FontWeight::EXTRA_BOLD).max(text_width(window, "Save anything you can link to.", SANS, sub, FontWeight::NORMAL)).ceil();

        // Pages change once their words have faded.
        let Some(o) = &mut self.onboarding else { return div().id("onboarding") };
        if o.step == 2 && o.granted.is_some_and(|g| g.elapsed().as_secs_f32() >= GRANTED) {
            o.go(3);
        }
        if let Some((to, at)) = o.leaving
            && (still || at.elapsed().as_secs_f32() >= FADE)
        {
            o.leaving = None;
            if to == 0 {
                let (_, x, d, _) = layout(w, o.step, words);
                self.finish_onboarding(From { x, y: h / 2. - 6., r: d / 2., cell: d * 0.092 }, window, cx);
                window.request_animation_frame();
                return div().id("onboarding");
            }
            o.step = to;
            o.stepped = Instant::now();
        }
        if !still {
            window.request_animation_frame(); // the links drift and the arrow's light runs
        }

        let (step, born, tapped, stepped, granted) = (o.step, o.born, o.tapped, o.stepped, o.granted);
        let fade = o.leaving.map_or(1., |(_, at)| 1. - prog(at.elapsed().as_secs_f32(), 0., FADE));
        let (words_left, coin_x, coin_d, _) = layout(w, step, words);
        let cy = h / 2. - 6.;
        let (first_left, first_x, first_d, _) = layout(w, 1, words);
        let span = (first_left, first_x + first_d / 2.);
        // The coin eases from its Welcome place to the left.
        let slide = if step == 2 && !still { prog(stepped.elapsed().as_secs_f32(), 0., SLIDE) } else { 1. };
        let e = if slide < 0.5 { 4. * slide.powi(3) } else { 1. - (-2. * slide + 2.).powi(3) / 2. };
        let (x, d) = (lerp(first_x, coin_x, e), lerp(first_d, coin_d, e));
        let press = tapped.map_or(1., |t| 1. - 0.06 * (prog(t.elapsed().as_secs_f32(), 0., 0.24) * std::f32::consts::PI).sin());
        let t = if still { 0. } else { born.elapsed().as_secs_f32() };
        let dim = tapped.map_or(0., |at| 0.9 * if still { 1. } else { sm(0., 0.42, at.elapsed().as_secs_f32()) });

        let field = canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                window.paint_quad(fill(quad(0., 0., w, h), rgb(BG)));
                paint_links(w, h, t, window, cx);
                paint_shade(w, h, span, window);
                if dim > 0. {
                    window.paint_quad(fill(quad(0., 0., w, h), rgba_a(BG, dim)));
                }
                paint_coin(x, cy, d * press, (!still).then_some(t), window);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        // Each line arrives a little after the one above: from the right after the tap, else from below.
        let since = stepped.elapsed().as_secs_f32();
        let after_tap = step == 2;
        let arrive = |i: usize, child: Div| {
            let k = if still || step == 1 { 1. } else { ease_in(prog(since, 0.055 * i as f32 + if after_tap { 0.38 } else { 0. }, 0.44)) };
            let (dx, dy) = if after_tap { (30. * (1. - k), 0.) } else { (0., 10. * (1. - k)) };
            child.relative().left(px(dx)).top(px(dy)).opacity(k * fade)
        };
        let title = |text: &'static str| div().text_size(px(28. * z)).line_height(px(32. * z)).font_weight(FontWeight::SEMIBOLD).child(text);
        let line = |text: &'static str| div().mt(px(7. * z)).text_size(px((12.5 * z).max(14.))).line_height(px((18. * z).max(20.))).text_color(rgb(T2)).child(text);
        let row = || div().mt(px(18. * z)).flex().items_center().gap(px(12.));

        let column = div().absolute().top_0().left(px(words_left)).h(px(2. * cy)).flex().flex_col().justify_center();
        let column = match step {
            1 => column
                .child(arrive(0, div().text_size(px(73. * z)).line_height(px(68. * z)).pb(px(4. * z)).font_family(WORDMARK).font_weight(FontWeight::EXTRA_BOLD).whitespace_nowrap().child("stash")))
                .child(arrive(1, div().mt(px(9. * z)).text_size(px(sub)).text_color(rgb(T2)).whitespace_nowrap().child("Save anything you can link to."))),
            2 => {
                let ok = granted.map(|g| if still { 1. } else { prog(g.elapsed().as_secs_f32(), TICK, 0.38) });
                let on = ok.is_some_and(|k| k > 0.);
                let mark = div()
                    .size(px(20.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(rgba_a(0xffffff, 0.25))
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(ok.filter(|k| *k > 0.).map(|k| div().size(px(12. * (0.3 + 0.7 * ease_in(k)))).child(tick(12. * (0.3 + 0.7 * ease_in(k))))));
                column
                    .w(px(386. * z))
                    .child(arrive(0, title("Know when it lands")))
                    .child(arrive(1, line("stash tells you when a save is done and where it went.")))
                    .child(arrive(2, row().gap(px(9.)).text_size(px(16.)).text_color(rgb(if on { TEXT } else { T2 })).child(icon("bell", 17., if on { TEXT } else { T2 })).child("Notifications").child(mark)))
                    .child(arrive(
                        3,
                        row()
                            .child(button("grant", "Grant permissions").bg(rgb(TEXT)).text_color(rgb(INK)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.grant(cx);
                                cx.notify();
                            })))
                            .child(button("skip", "Skip for now").text_color(rgb(T2)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(o) = &mut this.onboarding {
                                    o.go(3);
                                }
                                cx.notify();
                            }))),
                    ))
            }
            _ => {
                let out = self.out_dir().unwrap_or_default();
                let default = out == crate::bridge::default_out_dir();
                let folder = base_name(&out).replace('/', " / ");
                column
                    .w(px(386. * z))
                    .child(arrive(0, title("Where should saves go?")))
                    .child(arrive(1, line("stash sorts everything in here: YouTube, Music, Instagram, X and more each get a folder.")))
                    .child(arrive(
                        2,
                        row()
                            .gap(px(9.))
                            .text_size(px(16.))
                            .text_color(rgb(T2))
                            .child(icon("folder", 19., ACCENT))
                            .child(div().flex().gap(px(4.)).min_w_0().children(default.then_some("Default:")).child(div().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(folder))),
                    ))
                    .child(arrive(
                        3,
                        row()
                            .child(button("use", "Use this folder").bg(rgb(TEXT)).text_color(rgb(INK)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(o) = &mut this.onboarding {
                                    o.go(0);
                                }
                                cx.notify();
                            })))
                            .child(button("choose", "Choose another folder").border_1().border_color(rgba_a(0xffffff, 0.16)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.pick_folder(|app, p, cx| app.set_settings(|s| s.out_dir = p, cx), cx);
                            }))),
                    ))
            }
        };
        // On Welcome the coin is the button.
        let coin = (step == 1 && tapped.is_none()).then(|| {
            div()
                .id("coin")
                .role(gpui::Role::Button)
                .aria_label("Get started")
                .tab_index(0)
                .absolute()
                .left(px(coin_x - coin_d / 2.))
                .top(px(cy - coin_d / 2.))
                .size(px(coin_d))
                .rounded(px(coin_d / 2.))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(o) = &mut this.onboarding {
                        o.tap();
                    }
                    cx.notify();
                }))
        });
        div().id("onboarding").size_full().relative().child(field).child(column).children(coin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_group_is_centred_and_scales_no_further_than_145() {
        // Welcome: words, then the coin.
        let (left, x, d, z) = layout(1280., 1, 260.);
        assert_eq!((z, d), (1.45, 124. * 1.45));
        assert!((left - (1280. - (x + d / 2.))).abs() < 0.01, "same room on both sides");
        // Later pages: the coin first, then 386 of words.
        let (words, x, d, _) = layout(1280., 3, 260.);
        assert!((x - d / 2. - (1280. - (words + 386. * 1.45))).abs() < 0.01);
        assert!(layout(760., 2, 0.).3 < 1.);
    }

    #[test]
    fn the_light_runs_down_the_rows_and_trails() {
        let t = 2. / 4.83; // the head is at row 2
        assert!(trail(2., t) > 0.99);
        assert!(trail(1., t) < trail(2., t) && trail(0., t) < trail(1., t));
        assert_eq!(trail(3., t), 0., "nothing ahead of it");
    }
}
