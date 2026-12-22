//! The two animated empty glyphs on a 13 x 9 grid of the arrow's squares: "Tea break" (empty Queue)
//! and "Someone inside" (empty Vault). The functions are the ones in docs/BUILD-REQUIREMENTS.md
//! "Empty Queue and Vault": how lit a square is at column `c`, row `r` and time `t`.

use crate::theme::*;
use gpui::{Bounds, Canvas, Div, FontWeight, canvas, div, fill, point, prelude::*, px, size};
use std::f32::consts::TAU;
use std::time::Instant;

const COLS: i32 = 13;
const ROWS: i32 = 9;
/// 126 wide (60 % of 210), so one cell is 9.
const P: f32 = 126. / (COLS + 1) as f32;
const SPEED: f32 = 0.95;
/// The still frame shown with Less motion.
const STILL: f32 = 1.9;

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Tea,
    Peek,
    /// The same glyph, for one empty folder.
    Folder,
}

/// Moves between stops: hold for a while, then ease over.
fn stops(t: f32, l: &[f32], hold: f32, go: f32) -> f32 {
    let n = l.len();
    let u = (t / (hold + go)).rem_euclid(n as f32);
    let i = (u.floor() as usize).min(n - 1);
    lerp(l[i], l[(i + 1) % n], sm(hold / (hold + go), 1., u - i as f32))
}

pub fn tea(c: i32, r: i32, t: f32) -> f32 {
    if r == 4 && c > 1 && c < 10 {
        return 0.9;
    }
    if (c == 2 || c == 9) && r > 4 && r < 8 {
        return 0.7;
    }
    if r == 8 && c > 2 && c < 9 {
        return 0.7;
    }
    if ((r == 5 || r == 7) && c == 10) || (r == 6 && c == 11) {
        return 0.5;
    }
    if r < 3 {
        for s in [4, 7] {
            // JavaScript's Math.round rounds halves up.
            let sway = (0.7 * (r as f32 * 1.5 + t * 2. + s as f32).sin() + 0.5).floor() as i32;
            if c == s + sway {
                return (0.25 + 0.35 * (r as f32 / 2.)) * (0.7 + 0.3 * (t * 1.3 + s as f32).sin());
            }
        }
    }
    0.
}

fn in_folder(c: i32, r: i32) -> bool {
    (r == 1 && c > 0 && c < 6) || (r > 1 && r < 9 && !(r == 8 && (c == 0 || c == 12)) && !(r == 2 && c == 12))
}

pub fn peek(c: i32, r: i32, t: f32) -> f32 {
    if !in_folder(c, r) {
        return 0.;
    }
    let x = (stops(t, &[0., -2., -2., 0., 2., 2.], 0.7, 0.16) + 0.5).floor() as i32;
    let e = c - x;
    let blink = t.rem_euclid(3.4) > 3.24;
    let eye = (e == 4 || e == 8) && if blink { r == 5 } else { r == 4 || r == 5 };
    if eye { 1. } else { 0.22 }
}

fn paint(kind: Glyph, t: f32) -> Canvas<()> {
    canvas(
        move |_, _, _| (),
        move |b, _, window, _| {
            let dot = |window: &mut gpui::Window, x: f32, y: f32, side: f32, radius: f32, color| {
                let at = point(b.origin.x + px(x - side / 2.), b.origin.y + px(y - side / 2.));
                window.paint_quad(fill(Bounds { origin: at, size: size(px(side), px(side)) }, color).corner_radii(px(radius)));
            };
            for c in 0..COLS {
                for r in 0..ROWS {
                    let v = match kind {
                        Glyph::Tea => tea(c, r, t),
                        Glyph::Peek | Glyph::Folder => peek(c, r, t),
                    }
                    .clamp(0., 1.);
                    let (x, y) = ((c + 1) as f32 * P, (r + 1) as f32 * P);
                    if v < 0.06 {
                        // The faint grid, fading towards the edges.
                        let edge = 1. - sm(0.55, 1.05, ((c - 6) as f32 / 6.5).hypot((r - 4) as f32 / 4.6));
                        let d = P * 0.085 * 2.;
                        dot(window, x, y, d, d / 2., rgba_a(0x2b2f2e, 0.1 + 0.9 * edge));
                    } else {
                        let side = P * (0.3 + 0.46 * v);
                        dot(window, x, y, side, side * 0.2, rgb3(mix3([104., 104., 102.], [226., 226., 222.], v), 0.35 + 0.65 * v));
                    }
                }
            }
        },
    )
}

/// The glyph with its title and sentence, centred in the space it is given. The caller asks for the
/// next frame while it shows (unless Less motion is on).
pub fn empty(kind: Glyph, since: Instant, still: bool) -> Div {
    let t = if still { STILL } else { since.elapsed().as_secs_f32().rem_euclid(TAU * 1000.) * SPEED };
    let (title, text) = match kind {
        Glyph::Tea => ("Nothing in the queue", "Paste a link on Home and it shows up here."),
        Glyph::Peek => ("Nothing stashed yet", "What you stash lands here, sorted by your rules."),
        Glyph::Folder => ("Nothing in this folder", "What you stash into it shows up here."),
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .pb(px(40.))
        .text_center()
        .child(paint(kind, t).w(px(P * (COLS + 1) as f32)).h(px(P * (ROWS + 1) as f32)))
        .child(div().mt(px(22.)).text_size(px(20.)).font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().mt(px(6.)).px(px(20.)).text_size(px(14.5)).text_color(rgb(T2)).child(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cup_steams_and_the_folder_looks_around() {
        assert_eq!(tea(5, 4, 0.), 0.9);
        assert_eq!(tea(0, 6, 0.), 0.);
        // Steam moves with time, the cup does not.
        let steam = |t| (0..COLS).filter(|&c| tea(c, 0, t) > 0.).collect::<Vec<_>>();
        assert_eq!(steam(0.).len(), 2);
        assert_ne!(steam(0.), steam(1.));
        // Two eyes, two rows tall, one row while blinking.
        let eyes = |t| (0..COLS).flat_map(|c| (0..ROWS).map(move |r| (c, r))).filter(|&(c, r)| peek(c, r, t) == 1.).count();
        assert_eq!((eyes(0.1), eyes(3.3)), (4, 2));
        assert_eq!(peek(12, 2, 0.), 0., "the folder's notch");
        assert_eq!(stops(0.1, &[0., -2.], 0.7, 0.16), 0.);
        assert_eq!(stops(0.86, &[0., -2.], 0.7, 0.16), -2.);
    }
}
