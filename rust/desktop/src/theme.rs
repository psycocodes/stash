//! Tokens shared by every screen, taken from the locked artifacts (docs/DESIGN.md "Shared tokens")
//! and the small maths the artifacts' motion uses (smoothstep, the two easings, colour mixing).

use gpui::{BoxShadow, Hsla, Rgba, point, px};

/// Phone surface the artifacts draw on (`--s1`); the window background.
/// The right side of a split.
pub const PANE: u32 = 0x121212;
pub const MINI_FOLDER: u32 = 0x9a9aa6;
pub const S1: u32 = 0x0E0E0E;
pub const S2: u32 = 0x181818;
pub const S3: u32 = 0x232323;
pub const LINE: u32 = 0x2C2C2C;
pub const TEXT: u32 = 0xF2F2F0;
pub const T2: u32 = 0xB4B4B0;
/// The dimmest colour text may use (UX-GUIDE section 8).
pub const T3: u32 = 0x8C8C89;
pub const ACCENT: u32 = 0x96F2E4;
pub const BOOST: u32 = 0xFFCB3D;
pub const RED: u32 = 0xE5484D;
/// Soft red for text on dark (failed rows, Cancel).
pub const RED_SOFT: u32 = 0xFF8A80;
pub const INK: u32 = 0x0A0A0A;
/// Home's accent (Android teal): arrow `on`, field `f`, chips and buttons `acc`.
pub const TEAL_ON: [f32; 3] = [150., 242., 228.];
pub const TEAL_F: [f32; 3] = [26., 150., 138.];
pub const MONO: &str = "Geist Mono";
pub const SANS: &str = "Geist";

/// Type colours (DESIGN.md): video, audio, photo, GIF, playlist, captions.
pub const TYPE_VIDEO: u32 = 0xFF6B5E;
pub const TYPE_AUDIO: u32 = 0x5FD39A;
pub const TYPE_PHOTO: u32 = 0x7FA8FF;
pub const TYPE_GIF: u32 = 0xFFC466;
pub const TYPE_PLAYLIST: u32 = 0xB08CFF;
pub const TYPE_CAPTIONS: u32 = 0xD8D2C4;

pub fn rgb(c: u32) -> Hsla {
    gpui::rgb(c).into()
}

/// `0xRRGGBB` with a separate alpha (0..1).
pub fn rgba_a(c: u32, a: f32) -> Hsla {
    Rgba { r: ((c >> 16) & 0xff) as f32 / 255., g: ((c >> 8) & 0xff) as f32 / 255., b: (c & 0xff) as f32 / 255., a: a.clamp(0., 1.) }.into()
}

/// An `[r, g, b]` triple in 0..255 with alpha.
pub fn rgb3(c: [f32; 3], a: f32) -> Hsla {
    Rgba { r: c[0] / 255., g: c[1] / 255., b: c[2] / 255., a: a.clamp(0., 1.) }.into()
}

pub fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

pub fn hex3(c: u32) -> [f32; 3] {
    [((c >> 16) & 0xff) as f32, ((c >> 8) & 0xff) as f32, (c & 0xff) as f32]
}

/// GLSL smoothstep, as the artifacts' `sm(a, b, x)`.
pub fn sm(a: f32, b: f32, x: f32) -> f32 {
    let x = ((x - a) / (b - a)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

pub fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    // Solve x(s) = t for s, then return y(s): the CSS cubic-bezier timing function.
    let t = t.clamp(0., 1.);
    let bx = |s: f32| 3. * (1. - s) * (1. - s) * s * x1 + 3. * (1. - s) * s * s * x2 + s * s * s;
    let by = |s: f32| 3. * (1. - s) * (1. - s) * s * y1 + 3. * (1. - s) * s * s * y2 + s * s * s;
    let (mut lo, mut hi) = (0f32, 1f32);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.;
        if bx(mid) < t { lo = mid } else { hi = mid }
    }
    by((lo + hi) / 2.)
}

/// `cubic-bezier(.2,.8,.2,1)`: anything that enters.
pub fn ease_in(t: f32) -> f32 {
    bezier(0.2, 0.8, 0.2, 1.0, t)
}

/// CSS `ease-out`.
pub fn ease_out_css(t: f32) -> f32 {
    bezier(0.0, 0.0, 0.58, 1.0, t)
}

/// CSS `ease-in-out`.
pub fn ease_in_out(t: f32) -> f32 {
    bezier(0.42, 0.0, 0.58, 1.0, t)
}

/// `cubic-bezier(.4,0,1,1)`: anything that leaves.
pub fn leave(t: f32) -> f32 {
    bezier(0.4, 0.0, 1.0, 1.0, t)
}

/// How far a move that started `since` seconds ago, after `delay`, lasting `dur`, has got (0..1).
pub fn prog(since: f32, delay: f32, dur: f32) -> f32 {
    ((since - delay) / dur).clamp(0., 1.)
}

/// Move `v` towards `target` by the share of the gap that `dt` seconds are worth at `rate`
/// (UX-GUIDE section 3, "Rates"). Returns whether it is still moving.
pub fn follow(v: &mut f32, target: f32, rate: f32, dt: f32) -> bool {
    *v += (target - *v) * (1. - (-rate * dt).exp());
    if (target - *v).abs() < 0.001 {
        *v = target;
    }
    *v != target
}

/// The hairline the artifacts draw as `box-shadow: inset 0 0 0 1px <colour>`.
pub fn hairline(c: Hsla) -> BoxShadow {
    BoxShadow { color: c, offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(1.), inset: true }
}

pub fn drop_shadow(c: Hsla, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow { color: c, offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(spread), inset: false }
}

/// A deterministic hash in 0..1 (the artifacts' `hash`).
pub fn hash(a: f32, b: f32) -> f32 {
    let s = (a * 127.1 + b * 311.7).sin() * 43758.5453;
    s - s.floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easings_hit_their_ends_and_enter_is_fast_early() {
        for f in [ease_in, ease_out_css] {
            assert!(f(0.).abs() < 1e-3 && (f(1.) - 1.).abs() < 1e-3);
        }
        assert!(ease_in(0.25) > 0.6, "enter easing front-loads the motion");
        assert_eq!(sm(0., 1., 0.5), 0.5);
        assert_eq!(sm(0., 1., -1.), 0.);
        assert!(leave(0.25) < 0.25 && (leave(1.) - 1.).abs() < 1e-3, "leaving starts slowly");
        assert_eq!((prog(0.1, 0.2, 0.4), prog(0.4, 0.2, 0.4), prog(9., 0.2, 0.4)), (0., 0.5, 1.));
    }

    #[test]
    fn follow_is_the_same_at_any_frame_rate() {
        let (mut at60, mut at120) = (0f32, 0f32);
        for _ in 0..12 {
            follow(&mut at60, 3., 16.5, 1. / 60.);
        }
        for _ in 0..24 {
            follow(&mut at120, 3., 16.5, 1. / 120.);
        }
        assert!((at60 - at120).abs() < 1e-4 && at60 > 2.8, "{at60} {at120}");
        assert!(!follow(&mut { 2.9999 }, 3., 16.5, 0.016));
    }
}
