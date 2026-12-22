//! The rail: the phone's tab bar turned upright at the left edge. One number (the pill's place, in
//! tabs) drives the pill, the icons, the name chip and, while dragging, the big icons over a faded
//! page. Values: docs/UX-GUIDE.md section 3.

use crate::theme::*;
use crate::ui::{KEYS, StashApp, Tab, icon};
use gpui::{ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Window, div, prelude::*, px};
use std::time::Instant;

pub const TABS: [(Tab, &str, &str); 4] = [(Tab::Home, "Home", "home"), (Tab::Queue, "Queue", "queue"), (Tab::Vault, "Vault", "folder"), (Tab::Settings, "Settings", "settings")];
/// Tabs are 52 apart; a tab is 48 across; the big icons are 130 apart.
const STEP: f32 = 52.;
const BTN: f32 = 48.;
const RAIL_W: f32 = 56.;
const RAIL_H: f32 = 212.;
const BIG: f32 = 130.;
const DRAG_AFTER: f32 = 5.;

struct Press {
    y0: f32,
    dragging: bool,
    /// Where the pill is being pulled to, in tabs.
    aim: f32,
}

pub struct Rail {
    pos: f32,
    /// The pill's speed in tabs per second, smoothed: it stretches the pill.
    speed: f32,
    chip_y: f32,
    chip: f32,
    chip_tab: usize,
    press: f32,
    dim: f32,
    over: Option<usize>,
    held: Option<Press>,
    last: Instant,
}

impl Default for Rail {
    fn default() -> Self {
        Rail { pos: 0., speed: 0., chip_y: 0., chip: 0., chip_tab: 0, press: 0., dim: 0., over: None, held: None, last: Instant::now() }
    }
}

/// The tab under a pointer `y` pixels below the rail's top.
fn tab_at(y: f32) -> f32 {
    ((y - 28.) / STEP).clamp(0., 3.)
}

/// The pill's size for a press `p` (0..1) and a speed in tabs per second.
fn pill_size(p: f32, speed: f32) -> (f32, f32) {
    let s = (speed / 12.).clamp(0., 1.);
    let sq = 1. - 0.1 * p;
    (BTN * sq * (1. - 0.16 * s), BTN * sq * (1. + 0.42 * s))
}

impl Rail {
    pub fn dragging(&self) -> bool {
        self.held.as_ref().is_some_and(|p| p.dragging)
    }

    /// How visible the page is: it fades to 6 % under a drag.
    pub fn page_alpha(&self) -> f32 {
        1. - 0.94 * self.dim
    }

    /// Advance everything by the time since the last frame. `open` is the current tab. Returns
    /// whether anything is still moving.
    pub fn step(&mut self, open: usize, still: bool, now: Instant) -> bool {
        // A rail that sat idle starts from one ordinary frame, not from the whole pause.
        let dt = now.duration_since(self.last).as_secs_f32().min(1. / 30.);
        self.last = now;
        self.advance(open, still, dt)
    }

    fn advance(&mut self, open: usize, still: bool, dt: f32) -> bool {
        let drag = self.dragging();
        let aim = self.held.as_ref().filter(|p| p.dragging).map_or(open as f32, |p| p.aim);
        let was = self.pos;
        let mut moving = false;
        if still {
            self.pos = aim;
            self.speed = 0.;
        } else {
            let travelling = follow(&mut self.pos, aim, 16.5, dt);
            let v = if dt > 0. { (self.pos - was).abs() / dt } else { 0. };
            follow(&mut self.speed, v, 41.6, dt);
            // Below a tenth of a tab per second the stretch is invisible: stop asking for frames.
            if !travelling && self.speed < 0.1 {
                self.speed = 0.;
            }
            moving |= travelling || self.speed > 0.;
        }
        let hover = if drag { Some(self.pos.round() as usize) } else { self.over };
        if let Some(h) = hover {
            self.chip_tab = h;
            let to = if drag { self.pos } else { h as f32 };
            if still || self.chip < 0.05 {
                self.chip_y = to;
            } else {
                moving |= follow(&mut self.chip_y, to, 13.4, dt);
            }
        }
        let shown = if hover.is_some() { 1. } else { 0. };
        if still {
            self.chip = shown;
            self.press = 0.;
        } else {
            moving |= follow(&mut self.chip, shown, 14.9, dt);
            moving |= follow(&mut self.press, if drag { 1. } else { 0. }, 17.3, dt);
        }
        moving |= follow(&mut self.dim, if drag { 1. } else { 0. }, 13.4, dt);
        moving
    }
}

impl StashApp {
    fn rail_top(h: f32) -> f32 {
        (h / 2. - 123.).max(8.)
    }

    fn open_index(&self) -> usize {
        TABS.iter().position(|(t, _, _)| *t == self.tab).unwrap_or(0)
    }

    /// Run the rail's motion for this frame and ask for the next one while it moves.
    pub fn tick_rail(&mut self, window: &mut Window) {
        let (open, still) = (self.open_index(), self.reduce_motion());
        if self.rail.step(open, still, Instant::now()) {
            window.request_animation_frame();
        }
    }

    /// The pointer moved over the window while the rail is held.
    pub fn rail_move(&mut self, e: &MouseMoveEvent, h: f32, cx: &mut Context<Self>) {
        let y = f32::from(e.position.y);
        let Some(p) = &mut self.rail.held else { return };
        if e.pressed_button != Some(MouseButton::Left) {
            // The button came up somewhere we were not told about: the drag is cancelled.
            self.rail.held = None;
            return cx.notify();
        }
        p.dragging |= (y - p.y0).abs() > DRAG_AFTER;
        if p.dragging {
            p.aim = tab_at(y - Self::rail_top(h));
            cx.notify();
        }
    }

    pub fn rail_up(&mut self, e: &MouseUpEvent, h: f32, window: &mut Window, cx: &mut Context<Self>) {
        let y = f32::from(e.position.y);
        let Some(p) = self.rail.held.take() else { return };
        let i = if p.dragging { p.aim.round() } else { tab_at(y - Self::rail_top(h)).round() };
        self.rail.over = None;
        self.show(TABS[i as usize].0, window, cx);
        cx.notify();
    }

    /// The big icons over the faded page during a drag.
    pub fn rail_peek(&self, w: f32, h: f32) -> Option<Div> {
        if self.rail.dim <= 0.004 || self.reduce_motion() {
            return None;
        }
        let (left, top) = (w / 2. - 10., h / 2. - 70.);
        Some(div().absolute().top_0().left_0().size_full().children(TABS.iter().enumerate().map(|(i, (_, _, name))| {
            let d = i as f32 - self.rail.pos;
            let a = self.rail.dim * (1. - d.abs() * 1.5).clamp(0., 1.);
            div().absolute().left(px(left)).top(px(top + d * BIG)).opacity(a).child(glyph(name, 92., 0x6a6a68, 1., S1))
        })))
    }

    pub fn rail_view(&self, h: f32, cx: &mut Context<Self>) -> Div {
        let badge = self.jobs.badge();
        let r = &self.rail;
        let drag = r.dragging();
        let (pw, ph) = pill_size(r.press, r.speed);
        let pill = |w: f32, h: f32, at: f32, c: u32| div().absolute().left(px(RAIL_W / 2. - w / 2.)).top(px(4. + BTN / 2. + at * STEP - h / 2.)).w(px(w)).h(px(h)).rounded(px(w.min(h) / 2.)).bg(rgb(c));
        let buttons = TABS.iter().enumerate().map(|(i, (tab, label, name))| {
            let tab = *tab;
            let k = (1. - (r.pos - i as f32).abs() * 1.25).clamp(0., 1.);
            let c = mix3(hex3(0x8a8a87), hex3(TEXT), k);
            let c = (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
            let n = if tab == Tab::Queue { badge } else { 0 };
            let aria = if n > 0 { format!("{label}, {n} downloading") } else { label.to_string() };
            div()
                .id(("tab", i))
                .role(gpui::Role::Tab)
                .aria_label(aria)
                .aria_keyshortcuts(KEYS[i])
                .tab_index(0)
                .absolute()
                .left(px(4.))
                .top(px(4. + i as f32 * STEP))
                .size(px(BTN))
                .rounded(px(BTN / 2.))
                .flex()
                .items_center()
                .justify_center()
                .focus_visible(|s| s.border_2().border_color(rgb(TEXT)))
                .child(glyph(name, 22., c, k * if drag { 1. } else { 0.18 }, if drag { 0x383838 } else { c }))
                .when(n > 0, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(4.))
                            .right(px(3.))
                            .min_w(px(16.))
                            .h(px(16.))
                            .px(px(4.))
                            .rounded(px(8.))
                            .bg(rgb(ACCENT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0x0c1513))
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(n.to_string()),
                    )
                })
                // The pointer is handled by the rail as a whole; this is Enter and Space.
                .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                    if matches!(e, ClickEvent::Keyboard(_)) {
                        this.show(tab, window, cx)
                    }
                }))
        });
        let chip = (r.chip > 0.004).then(|| {
            div()
                .absolute()
                .left(px(66. - 14. * (1. - r.chip)))
                .top(px(12. + r.chip_y * STEP))
                .h(px(32.))
                .px(px(14.))
                .rounded(px(16.))
                .bg(rgb(TEXT))
                .text_color(rgb(0x111111))
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(13.5))
                .whitespace_nowrap()
                .flex()
                .items_center()
                .opacity(r.chip)
                .child(TABS[r.chip_tab].1)
        });
        div()
            .absolute()
            .left(px(8.))
            .top(px(Self::rail_top(h)))
            .w(px(RAIL_W))
            .h(px(RAIL_H))
            .child(
                div()
                    .id("rail")
                    .size_full()
                    .rounded(px(28.))
                    .bg(rgb(S2))
                    .shadow(vec![hairline(rgba_a(0xffffff, 0.05))])
                    .cursor_pointer()
                    .relative()
                    .when(r.dim > 0.004, |d| d.child(pill(BTN, BTN, self.open_index() as f32, 0x202020).opacity(r.dim)))
                    .child(pill(pw, ph, r.pos, if drag { 0x383838 } else { 0x2b2b2b }))
                    .children(buttons)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseDownEvent, _, cx| {
                            let y0 = f32::from(e.position.y);
                            this.rail.held = Some(Press { y0, dragging: false, aim: this.open_index() as f32 });
                            cx.notify();
                        }),
                    )
                    .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                        let over = e.pressed_button.is_none().then(|| tab_at(f32::from(e.position.y) - Self::rail_top(h)).round() as usize);
                        if this.rail.over != over {
                            this.rail.over = over;
                            cx.notify();
                        }
                    }))
                    .on_hover(cx.listener(|this, on: &bool, _, cx| {
                        if !on && this.rail.over.take().is_some() {
                            cx.notify();
                        }
                    })),
            )
            .children(chip)
    }
}

/// A rail icon: the line drawing, with its fill at `fill` alpha. The settings hexagon's centre ring
/// is drawn in `hole` so it stays visible on a filled hexagon.
fn glyph(name: &str, size: f32, c: u32, fill: f32, hole: u32) -> Div {
    let layer = |n: &str, c: u32| icon(n, size, c).absolute().top_0().left_0();
    let d = div().relative().size(px(size));
    match name {
        "folder" => d.child(div().absolute().top_0().left_0().opacity(fill).child(icon("folder-fill", size, c))).child(layer("folder", c)),
        "settings" => d.child(div().absolute().top_0().left_0().opacity(fill).child(icon("settings-fill", size, c))).child(layer("settings", c)).child(layer("settings-hole", if fill >= 0.99 { hole } else { c })),
        _ => d.child(layer(name, c)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_stretches_with_speed_and_squashes_when_pressed() {
        assert_eq!(pill_size(0., 0.), (48., 48.));
        let (w, h) = pill_size(0., 12.);
        assert!((w - 40.32).abs() < 0.01 && (h - 68.16).abs() < 0.01, "{w} {h}");
        assert_eq!(pill_size(0., 99.), (w, h));
        assert!((pill_size(1., 0.).0 - 43.2).abs() < 0.01);
        assert_eq!((tab_at(28.), tab_at(28. + 52. * 2.), tab_at(-50.), tab_at(900.)), (0., 2., 0., 3.));
    }

    #[test]
    fn the_rail_settles_and_stops_asking_for_frames() {
        let mut r = Rail::default();
        assert!(!r.advance(0, false, 1. / 60.), "nothing to do at rest");
        let mut frames = 0;
        while r.advance(3, false, 1. / 60.) {
            frames += 1;
            assert!(frames < 120, "never settles");
        }
        assert_eq!((r.pos, r.speed, r.dim), (3., 0., 0.));
        // Less motion: the pill jumps.
        r.advance(1, true, 1. / 60.);
        assert_eq!(r.pos, 1.);
    }
}
