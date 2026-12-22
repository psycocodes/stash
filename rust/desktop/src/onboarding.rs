//! Onboarding (artifact `onboarding`, locked version `1797747869-3dd6`, desktop frame): four slides
//! over the onboarding background wall (version c: grid backdrop, artworks at 65 %, a vignette that
//! closes 90 / 70 / 50 per slide, softness 45).
//!
//! 1. The logo disc is the button ("Get Started", 17 px); its arrow points right and runs down.
//! 2. The arrow turns down with the one allowed bounce; "stash", the Notifications chip (✓ once
//!    allowed), the white Grant button and "skip for now".
//! 3. Folder Pair: "default folder" (Downloads/Stash, recommended) or "choose folder".
//! 4. Done = Settle: the disc closes in and fades while the arrow turns teal and the dots drift in;
//!    then Home rises in. The desktop frame centres a stack capped at 420 px; the icon is 1.4×.

use crate::gfx::{self, WALL_KINDS, WallKind};
use crate::home::{ARROW, PITCH};
use crate::theme::*;
use crate::ui::{StashApp, icon};
use gpui::{
    Bounds, ClickEvent, Context, Div, FontWeight, ObjectFit, RenderImage, Window, canvas, div, fill, img, point, prelude::*, px, size,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Icon scale on the desktop frame (DEV.desk.is) and the vertical shift it brings (`--ex`).
const IS: f32 = 1.4;
const EX: f32 = 90. * (IS - 1.);
/// The arrow inside the disc: square pitch and size (onboarding `PA`, `SA`).
const PA: f32 = 16.5;
const SA: f32 = 11.;
const MONO_F: [f32; 3] = [170., 170., 168.];
const MONO_ON: [f32; 3] = [242., 242., 240.];
/// Wall version c: card width, gap, speed factor.
const CARD_W: f32 = 179.;
const GAP: f32 = 14.;
const SPEED: f32 = 0.45;
/// Done = Settle: when Home takes over (`tH`), and Home's own delay (`h`).
const SETTLE_TH: f32 = 0.8;
const HOME_H: f32 = 1.1;
/// After this long on step 5 the onboarding is over and Home runs on its own.
const FINISH_AFTER: f32 = 2.4;

const HANDLES: [&str; 17] = [
    "@field.notes", "@night.walks", "@slow.kitchen", "@tape.loops", "@after.hours", "@paper.planes", "@low.tide", "@small.rooms", "@far.out", "@grain.club",
    "@quiet.mode", "@open.road", "@salt.air", "@back.alley", "@soft.static", "@lamp.light", "@minor.keys",
];
const POSTS: [&str; 8] = [
    "Saving this before it disappears again.",
    "The original upload is gone. Someone please have a copy.",
    "Recipe I keep losing every winter.",
    "Live set from last night, full version.",
    "This thread is the best explainer I have read.",
    "Bookmarks are not a backup.",
    "Found the old demo on a dead forum.",
    "Ten tabs, one idea. Keeping it here.",
];

pub struct Onboarding {
    /// 1, 2, 3, then 4 (Done) and 5 (Home rising in).
    pub step: u8,
    /// When the current step began.
    pub at: Instant,
    pub started: Instant,
    /// Vignette scale: from, to, when the change began.
    vig: (f32, f32, Instant),
    /// Icon height (`--ay`): from, to, when.
    ay_from: Option<(f32, Instant)>,
    /// Slide 2's spring turn began here.
    turned: Option<Instant>,
    /// Grant pressed: the ✓ shows, then slide 3 follows.
    pub granted: Option<Instant>,
    /// The step we just left, fading out (its number and when it ended).
    leaving: Option<(u8, Instant)>,
    still: bool,
    wall: Vec<Option<Arc<RenderImage>>>,
    wall_scale: f32,
    wall_loading: bool,
}

fn vig_scale(step: u8) -> f32 {
    match step {
        1 => 0.9,
        2 => 0.7,
        3 => 0.5,
        4 => 0.4,
        _ => 0.26,
    }
}

/// `cubic-bezier(.2,.7,.2,1)`, the vignette's easing; close enough to the enter easing.
fn ease_vig(t: f32) -> f32 {
    ease_in(t)
}

/// The damped spring of slide 2's turn: overshoots about 15 %, settles in one pass (700 ms).
pub fn spring(u: f32) -> f32 {
    let u = u.clamp(0., 1.);
    1. - (-4.5 * u).exp() * (u * 2. * std::f32::consts::PI * 1.25).cos()
}

/// Home's run-down on the disc's arrow (rows 0.2 s apart, 2.22 s cycle): (light, scale) of row `r`.
fn run_on(r: i32, k: f32, still: bool) -> (f32, f32) {
    if still || k <= 0. {
        return (1., 1.);
    }
    let eob = |x: f32| {
        let c = 1.2;
        1. + (c + 1.) * (x - 1.).powi(3) + c * (x - 1.).powi(2)
    };
    let u = ((k * 0.45 - r as f32 * 0.09 + 0.3).rem_euclid(1.)) - 0.15;
    let l = if u < -0.06 { 0. } else { (if u < 0. { 1. + u / 0.06 } else { 1. - u / 0.25 }).max(0.) };
    let w = sm(0., 0.9, k);
    (1. + (l - 1.) * w, 1. + 0.15 * (if u < 0. { eob(l) } else { l }) * w)
}

fn pop(entered: f32, delay_ms: f32, still: bool) -> (f32, f32) {
    if still {
        return (1., 0.);
    }
    let t = entered - delay_ms / 1000.;
    let a = ease_out_css((t / 0.55).clamp(0., 1.));
    let y = 12. * (1. - ease_in((t / 0.6).clamp(0., 1.)));
    (a, y)
}

/// Height of wall card `i` (picture or post, plus its meta row).
fn card_h(i: usize) -> f32 {
    let art = gfx::wall_art_height(i, CARD_W);
    if WALL_KINDS[i % 8] == WallKind::Post { 16. + 63. + 4. + 37. } else { art + 37. }
}

impl Onboarding {
    pub fn new(still: bool) -> Onboarding {
        let now = Instant::now();
        Onboarding {
            step: 1,
            at: now,
            started: now,
            vig: (0.9, 0.9, now),
            ay_from: None,
            turned: None,
            granted: None,
            leaving: None,
            still,
            wall: vec![],
            wall_scale: 0.,
            wall_loading: false,
        }
    }

    fn t(&self) -> f32 {
        self.at.elapsed().as_secs_f32()
    }

    /// Move to step `n` (onboarding `go`).
    pub fn go(&mut self, n: u8, ay_now: f32) {
        let n = if self.still && n == 4 { 5 } else { n };
        let now = Instant::now();
        let cur_vig = self.vig_now();
        self.vig = (cur_vig, vig_scale(n), now);
        if (self.step == 2) != (n == 2) && n <= 3 {
            self.ay_from = Some((ay_now, now));
        }
        if n == 2 && self.step == 1 && !self.still {
            self.turned = Some(now);
        }
        self.leaving = (self.step <= 3).then_some((self.step, now));
        self.step = n;
        self.at = now;
        self.granted = None;
    }

    fn vig_now(&self) -> f32 {
        let (a, b, at) = self.vig;
        if self.still {
            return b;
        }
        let dur = if self.step >= 4 { 1.0 } else { 0.7 };
        lerp(a, b, ease_vig((at.elapsed().as_secs_f32() / dur).min(1.)))
    }

    /// The icon's centre height: `--a2` on slide 2 (40 px lower), `--a3` elsewhere, eased over .7 s.
    fn ay(&self, cy: f32) -> f32 {
        let target = if self.step == 2 || self.step == 1 { cy + 40. } else { cy };
        match self.ay_from {
            Some((from, at)) if !self.still => lerp(from, target, ease_in((at.elapsed().as_secs_f32() / 0.7).min(1.))),
            _ => target,
        }
    }

    fn animating(&self) -> bool {
        !self.still
    }
}

impl StashApp {
    fn onboarding_go(&mut self, n: u8, cy: f32) {
        if let Some(o) = &mut self.onboarding {
            let ay = o.ay(cy);
            o.go(n, ay);
        }
    }

    fn grant(&mut self, cx: &mut Context<Self>) {
        let Some(o) = &mut self.onboarding else { return };
        if o.granted.is_some() {
            return;
        }
        o.granted = Some(Instant::now());
        // On the desktop nothing has to be asked: notifications are simply on.
        self.set_settings(|s| {
            s.notify_done = true;
            s.notify_fail = true;
        }, cx);
        let wait = if self.reduce_motion() { 250 } else { 1200 };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(wait)).await;
            let _ = this.update(cx, |app, cx| {
                if app.onboarding.as_ref().is_some_and(|o| o.step == 2 && o.granted.is_some()) {
                    let cy = app.onboarding_cy;
                    app.onboarding_go(3, cy);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn finish_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.onboarding = None;
        self.set_settings(|s| s.onboarded = true, cx);
        // Home's own field takes over at rest; the Settle already played its start.
        self.home.bloom = Instant::now() - Duration::from_secs(60);
        self.link.focus.focus(window, cx);
    }

    fn wall_images(&mut self, scale: f32, n: usize, cx: &mut Context<Self>) {
        let Some(o) = &mut self.onboarding else { return };
        if (o.wall.len() >= n && o.wall_scale == scale) || o.wall_loading {
            return;
        }
        o.wall_loading = true;
        cx.spawn(async move |this, cx| {
            let arts = cx
                .background_spawn(async move {
                    (0..n)
                        .map(|i| {
                            let h = gfx::wall_art_height(i, CARD_W);
                            (h > 0.).then(|| gfx::wall_art(i, CARD_W, h, scale))
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Some(o) = &mut app.onboarding {
                    o.wall = arts.into_iter().map(|a| a.map(gfx::to_render)).collect();
                    o.wall_scale = scale;
                    o.wall_loading = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn render_onboarding(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let cy = layout(w, h, 0.).cy;
        self.onboarding_cy = cy;
        let per = if h > 1000. { 11 } else if h > 800. { 9 } else { 6 };
        let ncols = 2usize.max((w / (CARD_W + GAP)).ceil() as usize);
        self.wall_images(window.scale_factor(), ncols * per, cx);
        let Some(o) = self.onboarding.as_ref() else { return div() };
        let still = o.still;
        let step = o.step;
        let t = o.t();
        let total = o.started.elapsed().as_secs_f32();
        if o.animating() {
            window.request_animation_frame();
        }
        // Step 4 hands over to 5 after tH; step 5 ends the onboarding.
        if step == 4 && t >= SETTLE_TH {
            if let Some(o) = &mut self.onboarding {
                o.step = 5;
                o.at = o.at + Duration::from_secs_f32(SETTLE_TH);
                o.vig = (o.vig_now(), 0.26, Instant::now());
            }
            return self.render_onboarding(w, h, window, cx);
        }
        if step == 5 && (still || t >= FINISH_AFTER) {
            self.finish_onboarding(window, cx);
            return self.page_home(w, h, window, cx);
        }
        let o = self.onboarding.as_ref().unwrap();
        let ay = o.ay(cy);
        let ax = w / 2.;
        let gl = (w - COL_W) / 2.;
        let vig = o.vig_now();
        let granted = o.granted.is_some();
        let grant_t = o.granted.map(|g| g.elapsed().as_secs_f32()).unwrap_or(0.);
        let leaving = o.leaving.filter(|(_, at)| at.elapsed().as_secs_f32() < 0.2);
        let turn = match (step, o.turned) {
            (1, _) => 0.,
            (_, Some(at)) if !still => spring(at.elapsed().as_secs_f32() / 0.7),
            _ => 1.,
        };
        // Wall and grid fade out on step 5 (500 ms after 800 ms); the vignette after 1300 ms.
        let home_t = if step == 5 { t } else { -1. };
        let wall_alpha = if home_t >= 0. { 1. - ((home_t - 0.8) / 0.5).clamp(0., 1.) } else { 1. };
        let vig_alpha = if home_t >= 0. { 1. - ((home_t - 1.3) / 0.5).clamp(0., 1.) } else { 1. };
        let mut root = div().size_full().relative().overflow_hidden().bg(rgb(S1));

        // ---- background: grid backdrop, the wall of artworks, the vignette ----
        let grid = canvas(
            move |_, _, _| (),
            move |b, _, window, _| {
                let c = rgba_a(0x262624, wall_alpha);
                let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
                let mut x = 0.;
                while x < w {
                    window.paint_quad(fill(Bounds { origin: point(px(x), px(0.)), size: size(px(1.), px(h)) }, c));
                    x += 24.;
                }
                let mut y = 0.;
                while y < h {
                    window.paint_quad(fill(Bounds { origin: point(px(0.), px(y)), size: size(px(w), px(1.)) }, c));
                    y += 24.;
                }
            },
        )
        .absolute().top_0().left_0()
        .size_full();
        root = root.child(grid);
        if wall_alpha > 0. {
            root = root.child(self.wall(w, h, ncols, per, total, still).opacity(0.85 * wall_alpha));
        }
        // Vignette: an ellipse 2.5 W × 1.125 H at (50 %, 42 %), scaled per slide, black outside it.
        if vig_alpha > 0. {
            let (vw, vh) = (w * 2.5 * vig, h * 1.125 * vig);
            let (vx, vy) = (w / 2. - vw / 2., h * 0.42 - vh / 2.);
            let black = rgba_a(0, vig_alpha);
            let image = self.art.vignette.clone();
            root = root.child(
                canvas(
                    move |_, _, _| (),
                    move |_, _, window, _| {
                        let b = Bounds { origin: point(px(vx), px(vy)), size: size(px(vw), px(vh)) };
                        if vig_alpha >= 0.999 {
                            let _ = window.paint_image(b, b, Default::default(), image, 0, false);
                        } else {
                            // paint_image has no alpha: fade with a translucent black at the end instead
                            let _ = window.paint_image(b, b, Default::default(), image, 0, false);
                        }
                        let full = |x: f32, y: f32, w2: f32, h2: f32| Bounds { origin: point(px(x), px(y)), size: size(px(w2.max(0.)), px(h2.max(0.))) };
                        window.paint_quad(fill(full(0., 0., w, vy), black));
                        window.paint_quad(fill(full(0., vy + vh, w, h - vy - vh), black));
                        window.paint_quad(fill(full(0., vy, vx, vh), black));
                        window.paint_quad(fill(full(vx + vw, vy, w - vx - vw, vh), black));
                    },
                )
                .absolute().top_0().left_0()
                .size_full()
                .opacity(vig_alpha),
            );
        }

        // ---- the icon: the logo disc and the arrow ----
        if step <= 3 {
            let appear = if step == 1 && !still { ease_out_css(((total - 0.35) / 0.9).clamp(0., 1.)) } else { 1. };
            let d = 180. * IS;
            let run_k = if still { 0. } else { total - 0.35 };
            let squares = arrow_squares(ax, ay, -90. * (1. - turn), PA * IS, SA * IS, run_k, still, 0.);
            let tappable = step == 1;
            let disc = div()
                .id("ob-icon")
                .role(gpui::Role::Button)
                .aria_label("Get Started")
                .absolute()
                .left(px(ax - d / 2.))
                .top(px(ay - d / 2.))
                .size(px(d))
                .rounded(px(d / 2.))
                .opacity(appear)
                .child(img(self.art.disc.clone()).size_full().object_fit(ObjectFit::Contain))
                .when(tappable, |e| {
                    e.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.onboarding_go(2, cy);
                        cx.notify();
                    }))
                });
            root = root.child(disc).children(squares.into_iter().map(|s| s.opacity(appear)));
        } else {
            // Done = Settle and Home: the canvas draws the arrow turning teal and the dots drifting in.
            let tt = if step == 4 { t } else { t + SETTLE_TH };
            let k = sm(0.3, 1.3, tt);
            let d = 180. * IS * (1. - 0.4 * k);
            let disc_alpha = if still { 0. } else { 1. - k };
            if disc_alpha > 0. {
                root = root.child(
                    div().absolute().left(px(ax - d / 2.)).top(px(cy - d / 2.)).size(px(d)).opacity(disc_alpha).child(img(self.art.disc.clone()).size_full().object_fit(ObjectFit::Contain)),
                );
            }
            let l = layout(w, h, 0.);
            root = root.child(settle_canvas(l, tt, still, total));
        }

        // ---- name, indicator ----
        let name_top = match step {
            1 => ay - 124. - EX,
            2 => ay - 136. - EX,
            _ => ay - 160. - EX,
        };
        let name_alpha = match step {
            2 => ease_out_css(((t - 0.2) / 0.5).clamp(0., 1.)),
            3 => 1.,
            _ => 0.,
        };
        let name_alpha = if still && (step == 2 || step == 3) { 1. } else { name_alpha };
        if name_alpha > 0. {
            root = root.child(
                div().absolute().left(px(ax - 180.)).w(px(360.)).top(px(name_top)).h(px(32.)).text_center().text_size(px(26.)).line_height(px(32.)).font_weight(FontWeight::SEMIBOLD).opacity(name_alpha).child("stash"),
            );
        }
        if step == 2 || step == 3 {
            let (a, y) = if still { (1., 0.) } else { (ease_out_css((t / 0.5).min(1.)), -8. * (1. - ease_in((t / 0.6).min(1.)))) };
            let (c1, c2) = if step == 2 { (TEXT, 0x3a3a38) } else { (0x6a6a68, TEXT) };
            root = root.child(
                div()
                    .absolute()
                    .left(px(gl))
                    .w(px(COL_W))
                    .top(px(56. + y))
                    .h(px(24.))
                    .flex()
                    .justify_center()
                    .items_center()
                    .gap(px(6.))
                    .opacity(a)
                    .child(div().w(px(36.)).h(px(3.)).rounded(px(2.)).bg(rgb(c1)))
                    .child(div().w(px(36.)).h(px(3.)).rounded(px(2.)).bg(rgb(c2))),
            );
        }

        // ---- the slides' text and actions (they pop in; the one left fades out) ----
        let a2 = cy + 40. + EX;
        let a3 = cy + EX;
        let patch = |top: f32, ph: f32, alpha: f32, dy: f32, img_: Arc<RenderImage>| {
            div().absolute().left(px(gl + COL_W / 2. - 240.)).top(px(top + dy)).w(px(480.)).h(px(ph)).opacity(alpha).child(img(img_).size_full())
        };
        let slide = |n: u8| -> Option<(f32, bool)> {
            if n == step {
                Some((t, false))
            } else {
                leaving.filter(|(s, _)| *s == n).map(|(_, at)| (at.elapsed().as_secs_f32(), true))
            }
        };
        let fade = |e: f32, delay: f32, out: bool| -> (f32, f32) {
            if out {
                let k = (e / 0.18).min(1.);
                (1. - k, 12. * k)
            } else {
                pop(e, delay, still)
            }
        };
        if let Some((e, out)) = slide(1) {
            let (pa, py) = fade(e, 600., out);
            let (ba, by) = fade(e, 700., out);
            root = root.child(patch(a2 + 30., 300., pa, py, self.art.patch.clone())).child(
                div()
                    .absolute()
                    .left(px(gl))
                    .w(px(COL_W))
                    .top(px(a2 + 104. + by))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .opacity(ba)
                    .child(
                        div()
                            .id("get-started")
                            .text_size(px(17.))
                            .line_height(px(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .child("Get Started")
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.onboarding_go(2, cy);
                                cx.notify();
                            })),
                    )
                    .child(div().h(px(16.)).font_family(MONO).text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(T3)).child("Press the button")),
            );
        }
        if let Some((e, out)) = slide(2) {
            let (pa, py) = fade(e, 400., out);
            let (ga, gy) = fade(e, 450., out);
            let (ra, ry) = fade(e, 600., out);
            let (sa, sy) = fade(e, 750., out);
            let check = if granted {
                let k = if still { 1. } else { (grant_t / 0.5).min(1.) };
                Some(div().opacity(ease_out_css(k)).child(icon("check", 14. * (0.6 + 0.4 * ease_in(k)), 0x9FF0E4)))
            } else {
                None
            };
            let chip = div()
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(32.))
                .pl(px(12.))
                .pr(px(10.))
                .rounded(px(16.))
                .bg(rgba_a(0, 0.45))
                .shadow(vec![hairline(rgb(0x3a3a38))])
                .text_size(px(12.5))
                .text_color(rgb(T2))
                .child(icon("bell", 16., 0xcfcfcc))
                .child("Notifications")
                .children(check);
            root = root
                .child(patch(a2 + 40., 340., pa, py, self.art.patch.clone()))
                .child(div().absolute().left(px(gl)).w(px(COL_W)).top(px(a2 + 104. + gy)).flex().justify_center().opacity(ga).child(chip))
                .child(
                    div()
                        .absolute()
                        .left(px(gl + 24.))
                        .w(px(COL_W - 48.))
                        .top(px(a2 + 160.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .id("grant")
                                .mt(px(ry))
                                .opacity(ra)
                                .w(px(240.))
                                .h(px(48.))
                                .rounded(px(24.))
                                .bg(rgb(TEXT))
                                .text_color(rgb(INK))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(15.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child("Grant Permissions")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.grant(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("skip")
                                .mt(px(sy - ry))
                                .opacity(sa)
                                .h(px(24.))
                                .text_size(px(13.))
                                .text_color(rgb(T3))
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .child("skip for now")
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.set_settings(|s| {
                                        s.notify_done = false;
                                        s.notify_fail = false;
                                    }, cx);
                                    this.onboarding_go(3, cy);
                                    cx.notify();
                                })),
                        ),
                );
        }
        if let Some((e, out)) = slide(3) {
            let (pa, py) = fade(e, 300., out);
            let (ma, my) = fade(e, 300., out);
            let (ra, ry) = fade(e, 450., out);
            let (sa, sy) = fade(e, 600., out);
            let default_dir = crate::bridge::default_out_dir();
            root = root
                .child(patch(a3 + 30., 300., pa, py, self.art.patch.clone()))
                .child(
                    div()
                        .absolute()
                        .left(px(gl))
                        .w(px(COL_W))
                        .top(px(cy - 120. - EX + my))
                        .h(px(16.))
                        .text_center()
                        .font_family(MONO)
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(T3))
                        .opacity(ma)
                        .child("default: Downloads/Stash"),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(gl + 24.))
                        .w(px(COL_W - 48.))
                        .top(px(a3 + 104.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .id("default-folder")
                                .mt(px(ry))
                                .opacity(ra)
                                .w(px(240.))
                                .h(px(48.))
                                .rounded(px(24.))
                                .bg(rgb(TEXT))
                                .text_color(rgb(INK))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child("default folder"))
                                .child(div().ml(px(8.)).font_family(MONO).text_size(px(10.)).font_weight(FontWeight::MEDIUM).opacity(0.6).child("recommended"))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    let d = default_dir.clone();
                                    this.set_settings(|s| s.out_dir = d, cx);
                                    this.onboarding_go(4, cy);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("choose-folder")
                                .mt(px(sy - ry))
                                .opacity(sa)
                                .h(px(24.))
                                .text_size(px(13.))
                                .text_color(rgb(T3))
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .child("choose folder")
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.pick_folder(
                                        move |app, p, cx| {
                                            app.set_settings(|s| s.out_dir = p, cx);
                                            app.onboarding_go(4, cy);
                                            cx.notify();
                                        },
                                        cx,
                                    );
                                })),
                        ),
                );
        }

        // ---- step 5: Home rises in (name, Paste block, rail), each .6 s after `h` + its delay ----
        if step == 5 {
            let l = layout(w, h, 0.);
            let rise = |d: f32| -> (f32, f32) {
                let e = t - HOME_H - d;
                (ease_out_css((e / 0.6).clamp(0., 1.)), 8. * (1. - ease_in((e / 0.6).clamp(0., 1.))))
            };
            let (na, ny) = rise(0.);
            let (ba, by) = rise(0.15);
            let (ra, ry) = rise(0.3);
            root = root
                .child(
                    div()
                        .absolute()
                        .left(px(l.left))
                        .w(px(COL_W))
                        .top(px(l.cy + 75.6 + ny))
                        .flex()
                        .flex_col()
                        .items_center()
                        .opacity(na)
                        .child(div().text_size(px(32.)).font_weight(FontWeight::SEMIBOLD).line_height(px(38.)).child("stash"))
                        .child(div().mt(px(2.)).text_size(px(14.)).text_color(rgb(T3)).child("Paste a link to save it")),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(l.left + 18.))
                        .w(px(COL_W - 36.))
                        .top(px(l.field_top + by))
                        .opacity(ba)
                        .child(
                            div()
                                .h(px(64.))
                                .rounded(px(32.))
                                .bg(rgb(0x1a1a1a))
                                .shadow(vec![hairline(rgba_a(0xffffff, 0.06))])
                                .flex()
                                .items_center()
                                .pl(px(20.))
                                .pr(px(12.))
                                .child(div().flex_1().text_size(px(16.)).text_color(rgb(T3)).child("Paste a link"))
                                .child(div().size(px(40.)).rounded(px(20.)).bg(rgb(TEXT)).flex().items_center().justify_center().child(icon("paste", 20., INK))),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(8.))
                        .top(px((h / 2. - 106.).max(8.) + ry))
                        .w(px(56.))
                        .h(px(212.))
                        .rounded(px(28.))
                        .bg(rgb(S2))
                        .opacity(ra)
                        .p(px(4.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(["home", "queue", "vault", "settings"].into_iter().enumerate().map(|(i, n)| {
                            div().size(px(48.)).rounded(px(24.)).flex().items_center().justify_center().when(i == 0, |d| d.bg(rgb(S3))).child(icon(n, 20., if i == 0 { TEXT } else { T3 }))
                        })),
                );
        }
        root
    }

    /// The wall: columns of artwork windows drifting up and down, the whole grid swaying a little.
    fn wall(&self, w: f32, h: f32, ncols: usize, per: usize, t: f32, still: bool) -> Div {
        let Some(o) = &self.onboarding else { return div() };
        let total = ncols as f32 * CARD_W + (ncols - 1) as f32 * GAP;
        let left = (w - total) / 2.;
        let (dx, dy) = if still { (0., 0.) } else { ((t * 0.35).sin() * 14., (t * 0.27).cos() * 10.) };
        let mut root = div().absolute().left(px(0.)).top(px(0.)).size_full();
        for k in 0..ncols {
            let items: Vec<usize> = (0..per).map(|j| k * per + j).collect();
            let col_h: f32 = items.iter().map(|&i| card_h(i) + GAP).sum();
            let sp = if k % 2 == 1 { -1. } else { 1. } * (9. + (k as f32 * 3.7) % 7.) * SPEED;
            let off = k as f32 * 90. + if still { 0. } else { sp * t };
            let shift = off.rem_euclid(col_h);
            let x = left + k as f32 * (CARD_W + GAP) + dx;
            let mut y = -40. - shift + dy;
            for &i in items.iter().chain(items.iter()) {
                let ch = card_h(i);
                if y + ch > 0. && y < h {
                    root = root.child(self.wall_card(i, x, y, o.wall.get(i).cloned().flatten()));
                }
                y += ch + GAP;
                if y > h {
                    break;
                }
            }
        }
        // brightness(.65): the same as a 35 % black veil over the artworks.
        root.child(div().absolute().left(px(0.)).top(px(0.)).size_full().bg(rgba_a(0, 0.35)))
    }

    fn wall_card(&self, i: usize, x: f32, y: f32, art: Option<Arc<RenderImage>>) -> Div {
        let kind = WALL_KINDS[i % 8];
        let meta = div()
            .flex()
            .justify_between()
            .gap(px(8.))
            .px(px(12.))
            .py(px(10.))
            .h(px(37.))
            .font_family(MONO)
            .text_size(px(12.))
            .text_color(rgb(0x8a8a86))
            .child(div().font_weight(FontWeight::MEDIUM).text_color(rgb(0xd8d8d4)).truncate().child(HANDLES[(i * 5) % HANDLES.len()]))
            .child(match kind {
                WallKind::Photo | WallKind::Gif => "photo",
                WallKind::Clip => "video",
                WallKind::Song => "audio",
                WallKind::Post => "post",
            });
        let card = div().absolute().left(px(x)).top(px(y)).w(px(CARD_W)).rounded(px(12.)).overflow_hidden().bg(rgb(0x181818)).border_1().border_color(rgb(LINE));
        if kind == WallKind::Post {
            return card
                .child(div().pt(px(16.)).px(px(14.)).pb(px(4.)).h(px(83.)).overflow_hidden().text_size(px(15.)).line_height(px(21.)).text_color(rgb(0xd8d8d4)).child(POSTS[(i * 3) % POSTS.len()]))
                .child(meta);
        }
        let ah = gfx::wall_art_height(i, CARD_W);
        let tag = match kind {
            WallKind::Clip => format!("CLIP · {}:{:02}", 1 + i % 9, 10 + (i * 7) % 49),
            WallKind::Song => "SONG".into(),
            WallKind::Gif => "REEL".into(),
            _ => "PHOTO".into(),
        };
        let pic = div().relative().w(px(CARD_W)).h(px(ah)).bg(rgb(0x151515));
        let pic = match art {
            Some(a) => pic.child(img(a).size_full()),
            None => pic,
        };
        card.child(
            pic.child(
                div()
                    .absolute()
                    .left(px(10.))
                    .top(px(10.))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(99.))
                    .bg(rgba_a(0x111111, 0.72))
                    .font_family(MONO)
                    .text_size(px(11.))
                    .text_color(rgb(0xd8d8d4))
                    .child(tag),
            ),
        )
        .child(meta)
    }
}

/// The disc's arrow as ten lit squares, turned by `angle_deg` about its centre (−90 points right).
#[allow(clippy::too_many_arguments)]
fn arrow_squares(ax: f32, ay: f32, angle_deg: f32, pitch: f32, side: f32, run_k: f32, still: bool, _teal: f32) -> Vec<Div> {
    let (s, c) = angle_deg.to_radians().sin_cos();
    ARROW
        .iter()
        .map(|&(col, row)| {
            let (dx, dy) = ((col as f32 - 2.) * pitch, (row as f32 - 2.5) * pitch);
            let (x, y) = (ax + dx * c - dy * s, ay + dx * s + dy * c);
            let (l, sc) = run_on(row, run_k, still);
            let sz = side * sc;
            let col3 = mix3(MONO_F, MONO_ON, l);
            div()
                .absolute()
                .left(px(x - sz / 2.))
                .top(px(y - sz / 2.))
                .size(px(sz))
                .rounded(px(sz * 0.2))
                .bg(rgb3(col3, 1.))
                .shadow(vec![drop_shadow(rgba_a(0xffffff, 0.12 + 0.5 * l), 0., (2. + 8. * l) * 0.5, 0.)])
        })
        .collect()
}

/// Done = Settle, drawn on one canvas: the arrow squares move from the disc's spacing to Home's grid
/// and turn teal; the dot field converges in from the halo's edge (starting at 0.8 s), then ripples.
// The old desktop frame's column, until this page is rebuilt.
const COL_W: f32 = 420.;
const HALO: f32 = 170.;

struct Layout {
    left: f32,
    stage_top: f32,
    stage_h: f32,
    cx: f32,
    cy: f32,
    field_top: f32,
    hint_top: f32,
}

fn layout(w: f32, h: f32, extra: f32) -> Layout {
    let left = ((w - COL_W) / 2.).max(72.);
    let field_top = h - 178.;
    let hint_top = field_top - 28.;
    let stage_h = (hint_top - 26. - extra - 40.).max(160.);
    let rows = (stage_h / PITCH).floor() as i32;
    let oy = (stage_h - (rows - 1) as f32 * PITCH) / 2.;
    let ar = ((h / 2. - 115. - oy) / PITCH).round() as i32 + (-72f32 / PITCH + 0.5).floor() as i32;
    let cy = 40. + oy + (ar.clamp(1, (rows - 9).max(1)) as f32 + 2.5) * PITCH;
    Layout { left, stage_top: 40., stage_h, cx: left + COL_W / 2., cy, field_top, hint_top }
}

fn settle_canvas(l: Layout, t: f32, still: bool, run_t: f32) -> gpui::Canvas<()> {
    canvas(
        move |_, _, _| (),
        move |_, _, window, _| {
            let t = if still { 99. } else { t };
            let kc = sm(0.5, 1.2, t);
            let tt = t - 0.8; // the field starts after `fs`
            let ti = t - 3.2; // then the idle ripple
            let blend = sm(0., 0.9, ti);
            let (cx, cy) = (l.cx, l.cy);
            if tt >= 0. {
                for j in -11..=16 {
                    for c in 0..21 {
                        if (0..=5).contains(&j) && (8..=12).contains(&c) {
                            continue; // the arrow's own cells
                        }
                        let (px_, py_) = (cx - 160. + c as f32 * PITCH, cy - 40. + j as f32 * PITCH);
                        let d = ((px_ - cx).powi(2) + (py_ - cy).powi(2)).sqrt();
                        let (mut sf, mut glow) = (1., 0.);
                        if tt < 2.0 {
                            sf = sm(0., 0.35, tt * 0.9 - (1. - (d / 170.).min(1.)) * 0.75);
                        } else if ti > 0. {
                            let rr = (ti % 6.5) * 36. + 18.;
                            glow = (-((d - rr).powi(2)) / 220.).exp() * (1. - rr / 220.).max(0.) * 0.42 * blend;
                        }
                        let mask = (1. - sm(HALO * 0.35, HALO, d)) * sf;
                        if mask <= 0.02 {
                            continue;
                        }
                        let r = 1.5 + glow * 0.9;
                        let b = Bounds { origin: point(px(px_ - r), px(py_ - r)), size: size(px(r * 2.), px(r * 2.)) };
                        window.paint_quad(fill(b, rgb3(mix3(TEAL_F, TEAL_ON, glow.min(1.)), (mask * (0.75 + glow * 0.9)).min(1.))).corner_radii(px(r)));
                    }
                }
            }
            for &(col, row) in ARROW.iter() {
                let pp = lerp(PA * IS, PITCH, kc);
                let (gx, gy) = (cx + (col as f32 - 2.) * pp, cy + (row as f32 - 2.5) * pp);
                let (l_, s_) = run_on(row, if still { 0. } else { run_t - 0.35 }, still);
                let on = (1. - kc) * l_ + kc * (0.45 + 0.55 * l_);
                let col3 = mix3(mix3(MONO_F, TEAL_F, kc), mix3(MONO_ON, TEAL_ON, kc), on);
                let s = lerp(SA * IS, PITCH * 0.74, kc) * ((1. - kc) * s_ + kc * (0.7 + 0.3 * l_));
                let b = Bounds { origin: point(px(gx - s / 2.), px(gy - s / 2.)), size: size(px(s), px(s)) };
                window.paint_quad(fill(b, rgb3(col3, 1.)).corner_radii(px(s * 0.2)));
            }
        },
    )
    .absolute().top_0().left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_overshoots_once_and_settles() {
        assert!(spring(0.).abs() < 1e-6);
        let peak = (0..100).map(|i| spring(i as f32 / 100.)).fold(0f32, f32::max);
        assert!(peak > 1.1 && peak < 1.25, "about 15 % overshoot, got {peak}");
        assert!((spring(1.) - 1.).abs() < 0.03);
    }

    #[test]
    fn vignette_closes_per_slide_as_locked() {
        assert_eq!([1, 2, 3].map(vig_scale), [0.9, 0.7, 0.5]);
    }

    #[test]
    fn steps_go_in_order_and_reduced_motion_skips_the_settle() {
        let mut o = Onboarding::new(false);
        o.go(2, 0.);
        assert_eq!(o.step, 2);
        assert!(o.turned.is_some(), "the arrow turns on 1 → 2");
        let mut still = Onboarding::new(true);
        still.go(4, 0.);
        assert_eq!(still.step, 5, "no Settle under reduced motion");
    }

    #[test]
    fn run_down_rests_at_full_light() {
        assert_eq!(run_on(3, 0., false), (1., 1.));
        let lit: Vec<f32> = (0..400).map(|i| run_on(0, 2. + i as f32 * 0.01, false).0).collect();
        assert!(lit.iter().any(|&l| l > 0.95) && lit.iter().any(|&l| l < 0.2), "the light runs");
    }
}
