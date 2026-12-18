//! The Stash card, as on Android (t3/noir-share-sheet `StashCard.kt`): a picture on top, one
//! oversized folder tab rising over its bottom edge with the source and title, and a mono number
//! at the top right. The thumbnail comes in through a diagonal halftone wipe and the number ticks
//! through a few near-final values. The math is ported from Android so both reveal the same way.

use gpui::{
    App, Bounds, Div, FontWeight, Image, ObjectFit, PathBuilder, Pixels, SharedString, Window, canvas, div, fill, img, point,
    prelude::*, px, rgb, rgba, size,
};
use std::sync::Arc;
use std::time::Duration;

/// Same proportions as the phone card (200 dp picture, 50 dp overlap); the desktop card is wider.
pub const PICTURE_H: f32 = 196.;
const FLAP_OVERLAP: f32 = 50.;
const RADIUS: f32 = 24.;
/// Halftone cell, 7 dp on Android.
const CELL: f32 = 7.;
/// How long the halftone wipe and the number tick take.
pub const REVEAL: Duration = Duration::from_millis(480);
const SPREAD: f32 = 0.5;

pub fn ease_out_back(t: f32) -> f32 {
    const C: f32 = 1.7;
    if t <= 0. {
        return 0.;
    }
    if t >= 1. {
        return 1.;
    }
    let u = t - 1.;
    1. + (C + 1.) * u * u * u + C * u * u
}

/// How far the wipe has reached a cell at diagonal position `u` (0 top left, 1 bottom right).
pub fn hole_factor(progress: f32, u: f32) -> f32 {
    ((progress * (1. + SPREAD) - u) / SPREAD).clamp(0., 1.)
}

fn duration_text(s: u64) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Six values the number passes through on its way to `value` (Android `statRevealSteps`):
/// a length starts near 83 % of itself, a count near 60 %; anything else shows as it is.
pub fn reveal_steps(value: &str) -> Vec<String> {
    let t = value.trim();
    let ease = |i: u32| 1. - (1. - i as f64 / 5.).powi(2);
    let parts: Vec<Option<u64>> = t.split(':').map(|p| p.parse().ok()).collect();
    if (parts.len() == 2 || parts.len() == 3) && parts.iter().all(Option::is_some) {
        let n: Vec<u64> = parts.into_iter().flatten().collect();
        let secs = if n.len() == 2 { n[0] * 60 + n[1] } else { n[0] * 3600 + n[1] * 60 + n[2] };
        if secs <= 1 {
            return vec![value.into()];
        }
        let start = (secs as f64 * 0.83).round();
        return (0..=5).map(|i| duration_text((start + (secs as f64 - start) * ease(i)).round() as u64)).collect();
    }
    if let Ok(count) = t.parse::<u64>()
        && count > 1
    {
        let start = (count as f64 * 0.6).round().max(1.);
        return (0..=5).map(|i| ((start + (count as f64 - start) * ease(i)).round() as u64).to_string()).collect();
    }
    vec![value.into()]
}

/// The value to show `elapsed` into the reveal.
pub fn tick(value: &str, elapsed: Duration) -> String {
    let steps = reveal_steps(value);
    let i = ((elapsed.as_secs_f32() / REVEAL.as_secs_f32()) * (steps.len() - 1) as f32) as usize;
    steps[i.min(steps.len() - 1)].clone()
}

/// What fills the picture area.
#[derive(Clone)]
pub enum Picture {
    /// A thumbnail, `reveal` from 0 (hidden) to 1 (shown).
    Image(Arc<Image>, f32),
    /// No thumbnail (yet, or ever): a quiet halftone field, never stand-in art.
    Halftone,
}

pub struct Card {
    pub picture: Picture,
    /// Mono label and number at the top right (`Length 12:04`, `Videos 3/12`).
    pub stat: Option<(SharedString, SharedString)>,
    /// Shown small over the picture, top left.
    pub badge: SharedString,
    pub source: SharedString,
    pub meta: SharedString,
    pub title: SharedString,
    pub problem: Option<SharedString>,
    /// Fine progress line along the bottom of the card.
    pub progress: Option<f32>,
    pub live: bool,
}

const S2: u32 = 0x181818;
const LINE: u32 = 0x2C2C2C;
const TEXT: u32 = 0xF2F2F0;
const T3: u32 = 0x8A8A8A;
const RED: u32 = 0xE5484D;
const MONO: &str = "Geist Mono";

fn label(text: SharedString) -> Div {
    div().font_family(MONO).text_size(px(10.)).text_color(rgb(T3)).child(text.to_uppercase())
}

/// Folder-tab silhouette in local coordinates (Android `FlapLayer.shape`): the tab on the left rises
/// to the top edge, the rest sits 26 px lower, and a soft S-curve joins them.
fn flap_path(b: Bounds<Pixels>, tab: f32, stroke: bool) -> Option<gpui::Path> {
    let (x0, y0) = (b.origin.x, b.origin.y);
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let p = |x: f32, y: f32| point(x0 + px(x), y0 + px(y));
    let x2 = tab.clamp(64., w - 40.);
    let x1 = (x2 - 46.).max(18.);
    let mut pb = if stroke { PathBuilder::stroke(px(1.)) } else { PathBuilder::fill() };
    pb.move_to(p(0., h));
    pb.line_to(p(0., 18.));
    pb.curve_to(p(18., 0.), p(0., 0.));
    pb.line_to(p(x1, 0.));
    pb.cubic_bezier_to(p(x2, 26.), p(x1 + 28., 0.), p(x2 - 28., 26.));
    pb.line_to(p(w - 20., 26.));
    pb.curve_to(p(w, 46.), p(w, 26.));
    pb.line_to(p(w, h));
    if !stroke {
        pb.close();
    }
    pb.build().ok()
}

/// Paints the halftone over the picture area: the wipe's covering dots while `reveal` < 1, then a
/// faint dark dot screen (the "darkened frost" over thumbnails); without a picture, a field of dots
/// that grow toward the bottom right.
fn halftone(bounds: Bounds<Pixels>, picture: &Picture, window: &mut Window) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let o = bounds.origin;
    let cols = (w / CELL).ceil() as i32;
    let rows = (h / CELL).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            let (cx, cy) = (c as f32 * CELL + CELL / 2., r as f32 * CELL + CELL / 2.);
            let u = ((cx + cy) / (w + h)).clamp(0., 1.);
            let (d, color) = match picture {
                // GPUI has no masks, so the wipe is inverted: a surface-coloured dot over every cell
                // shrinks away (Android grows holes in a cover). Same timing and diagonal.
                Picture::Image(_, reveal) if *reveal < 1. => (CELL * 1.12 * (1. - ease_out_back(hole_factor(*reveal, u))).max(0.), rgb(S2)),
                Picture::Image(..) => (CELL * 0.32, rgba(0x0000_0040)),
                Picture::Halftone => (CELL * (0.16 + 0.42 * u), rgba(0xffff_ff0f)),
            };
            if d <= 0.3 {
                continue;
            }
            let at = point(o.x + px(cx - d / 2.), o.y + px(cy - d / 2.));
            window.paint_quad(fill(Bounds::new(at, size(px(d), px(d))), color).corner_radii(px(d / 2.)));
        }
    }
}

/// A rough text width for the tab, as GPUI lays text out after this runs.
fn text_w(s: &str, per_char: f32) -> f32 {
    s.chars().count() as f32 * per_char
}

pub fn render(card: Card) -> Div {
    let Card { picture, stat, badge, source, meta, title, problem, progress, live } = card;
    let tab = 16. + text_w(&source, 7.6).max(text_w(&meta, 6.6)).min(360.) + 60.;
    let pic = picture.clone();
    let picture_layer = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(PICTURE_H))
        .rounded_t(px(RADIUS))
        .overflow_hidden()
        .bg(rgb(0x141414))
        .when_some(match &picture {
            Picture::Image(i, _) => Some(i.clone()),
            Picture::Halftone => None,
        }, |d, i| d.child(img(i).absolute().top_0().left_0().size_full().object_fit(ObjectFit::Cover)))
        .child(canvas(|_, _, _| (), move |b, _, window: &mut Window, _: &mut App| halftone(b, &pic, window)).absolute().top_0().left_0().size_full());
    let flap = canvas(
        |_, _, _| (),
        move |b, _, window: &mut Window, _: &mut App| {
            if let Some(p) = flap_path(b, tab, false) {
                window.paint_path(p, rgb(S2));
            }
            if let Some(p) = flap_path(b, tab, true) {
                window.paint_path(p, rgb(LINE));
            }
        },
    )
    .absolute()
    .top(px(PICTURE_H - FLAP_OVERLAP))
    .left_0()
    .right_0()
    .bottom_0();
    let body = div()
        .absolute()
        .top(px(PICTURE_H - FLAP_OVERLAP + 14.))
        .left(px(18.))
        .right(px(18.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .when(live, |d| d.child(div().size(px(7.)).rounded(px(4.)).bg(rgb(RED))))
                .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).truncate().child(source)),
        )
        .child(div().mt(px(2.)).text_size(px(11.5)).text_color(rgb(T3)).truncate().child(meta))
        .child(div().mt(px(14.)).text_size(px(18.)).font_weight(FontWeight::SEMIBOLD).line_clamp(2).child(title))
        .when_some(problem, |d, e| d.child(div().mt(px(6.)).text_size(px(11.5)).text_color(rgb(RED)).line_clamp(2).child(e)));
    let mut card = div()
        .relative()
        .w_full()
        .h(px(PICTURE_H + 104.))
        .rounded(px(RADIUS))
        .overflow_hidden()
        .child(picture_layer)
        .child(flap)
        .child(body)
        .child(div().absolute().top(px(12.)).left(px(12.)).px(px(7.)).py(px(2.)).rounded(px(8.)).bg(rgba(0x0000_0099)).child(label(badge)));
    if let Some((l, n)) = stat {
        card = card.child(
            div()
                .absolute()
                .top(px(12.))
                .right(px(14.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(10.))
                .bg(rgba(0x0000_0080))
                .flex()
                .flex_col()
                .items_end()
                .child(label(l))
                .child(div().font_family(MONO).text_size(px(26.)).font_weight(FontWeight::MEDIUM).text_color(rgb(TEXT)).child(n)),
        );
    }
    if let Some(p) = progress {
        card = card.child(
            div()
                .absolute()
                .left(px(18.))
                .right(px(18.))
                .bottom(px(12.))
                .h(px(1.5))
                .bg(rgba(0xffff_ff1f))
                .child(div().h_full().w(gpui::relative(p.clamp(0., 1.))).bg(rgb(if live { RED } else { TEXT }))),
        );
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wipe_runs_top_left_to_bottom_right() {
        assert_eq!(hole_factor(0., 0.), 0.);
        assert_eq!(hole_factor(1., 1.), 1.);
        assert!(hole_factor(0.3, 0.) > hole_factor(0.3, 0.8));
        assert_eq!(ease_out_back(1.), 1.);
        assert!(ease_out_back(0.7) > 1., "overshoots like Android");
    }

    #[test]
    fn number_ticks_to_its_final_value() {
        let s = reveal_steps("12:04");
        assert_eq!(s.len(), 6);
        assert_eq!(s[5], "12:04");
        assert_eq!(s[0], "10:01");
        assert_eq!(reveal_steps("40"), vec!["24", "30", "34", "37", "39", "40"]);
        assert_eq!(reveal_steps("3/12"), vec!["3/12"], "fractions show as they are");
        assert_eq!(reveal_steps("1:02:03").last().unwrap(), "1:02:03");
        assert_eq!(tick("40", Duration::ZERO), "24");
        assert_eq!(tick("40", REVEAL * 2), "40");
    }
}
