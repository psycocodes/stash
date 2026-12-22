//! Pictures the artifacts draw with CSS gradients, canvas and SVG filters, made once on the CPU and
//! shown as images. GPUI has linear gradients only, so radial gradients (vignette, text patches,
//! folder colour blobs, marble balls), film grain and the onboarding wall's halftone art are
//! rasterised here. Motion then only moves or scales these images (transform and opacity).

use gpui::RenderImage;
use image::{Frame, Rgba, RgbaImage};
use std::sync::Arc;

/// GPUI wants BGRA bytes.
pub fn to_render(img: RgbaImage) -> Arc<RenderImage> {
    Arc::new(RenderImage::new(vec![bgra(img)]))
}

fn bgra(mut img: RgbaImage) -> Frame {
    for p in img.pixels_mut() {
        p.0.swap(0, 2);
    }
    Frame::new(img)
}

/// A download's marble with its picture: cut round, shaded and lit like `ball`, in `n` frames that
/// turn it once. The light stays where it is.
pub fn marble(bytes: &[u8], size: u32, n: u32) -> Option<Arc<RenderImage>> {
    let src = image::load_from_memory(bytes).ok()?;
    let side = src.width().min(src.height());
    let src = src.crop_imm((src.width() - side) / 2, (src.height() - side) / 2, side, side).resize_exact(size, size, image::imageops::FilterType::Triangle).to_rgba8();
    let r = size as f32 / 2.;
    let frames = (0..n)
        .map(|k| {
            let (sin, cos) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            bgra(RgbaImage::from_fn(size, size, |x, y| {
                let (nx, ny) = ((x as f32 + 0.5 - r) / r, (y as f32 + 0.5 - r) / r);
                let d = nx.hypot(ny);
                if d > 1. {
                    return Rgba([0, 0, 0, 0]);
                }
                // Turned by sampling the picture the other way round.
                let at = |v: f32| ((v + 1.) / 2.).clamp(0., 1.);
                let p = image::imageops::sample_bilinear(&src, at(nx * cos + ny * sin), at(ny * cos - nx * sin)).unwrap_or(Rgba([0, 0, 0, 255]));
                let shade = 1. - 0.5 * ((0.55 * nx + 0.8 * ny) * d).clamp(0., 1.);
                let spec = (1. - ((nx + 0.36).powi(2) + (ny + 0.48).powi(2)).sqrt() / 0.55).max(0.).powi(2) * 0.55;
                let c = |i: usize| (p.0[i] as f32 * shade * (1. - spec) + 255. * spec).min(255.) as u8;
                Rgba([c(0), c(1), c(2), (((1. - d) * r).clamp(0., 1.) * 255.) as u8])
            }))
        })
        .collect::<Vec<_>>();
    Some(Arc::new(RenderImage::new(frames)))
}

/// A colour stop: position 0..1 along the radius, colour, alpha.
#[derive(Clone, Copy)]
pub struct Stop(pub f32, pub [f32; 3], pub f32);

fn sample(stops: &[Stop], d: f32) -> ([f32; 3], f32) {
    if d <= stops[0].0 {
        return (stops[0].1, stops[0].2);
    }
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        if d <= b.0 {
            let k = if b.0 > a.0 { (d - a.0) / (b.0 - a.0) } else { 1. };
            // Interpolate premultiplied so a fade to transparent keeps its hue.
            let pa = a.2 * (1. - k) + b.2 * k;
            let c = if pa > 0. {
                let mut c = [0.; 3];
                for i in 0..3 {
                    c[i] = (a.1[i] * a.2 * (1. - k) + b.1[i] * b.2 * k) / pa;
                }
                c
            } else {
                b.1
            };
            return (c, pa);
        }
    }
    let l = stops[stops.len() - 1];
    (l.1, l.2)
}

/// CSS `radial-gradient(ellipse closest-side at centre, stops…)` into a `w`×`h` image.
pub fn radial(w: u32, h: u32, stops: &[Stop]) -> RgbaImage {
    let (cx, cy) = (w as f32 / 2., h as f32 / 2.);
    RgbaImage::from_fn(w, h, |x, y| {
        let dx = (x as f32 + 0.5 - cx) / cx;
        let dy = (y as f32 + 0.5 - cy) / cy;
        let (c, a) = sample(stops, (dx * dx + dy * dy).sqrt());
        Rgba([c[0] as u8, c[1] as u8, c[2] as u8, (a * 255.).round() as u8])
    })
}

/// A soft round blob of one colour that fades to nothing at its edge (a poster colour blob).
pub fn blob(c: [f32; 3], fade_from: f32) -> RgbaImage {
    radial(96, 96, &[Stop(0., c, 1.), Stop(fade_from * 0.5, c, 0.8), Stop(fade_from, c, 0.)])
}

/// The marble ball the Queue rows use when a download has no picture: a lit sphere in `c`.
pub fn ball(c: [f32; 3], size: u32) -> RgbaImage {
    let r = size as f32 / 2.;
    RgbaImage::from_fn(size, size, |x, y| {
        let nx = (x as f32 + 0.5 - r) / r;
        let ny = (y as f32 + 0.5 - r) / r;
        let d2 = nx * nx + ny * ny;
        if d2 > 1. {
            return Rgba([0, 0, 0, 0]);
        }
        let nz = (1. - d2).sqrt();
        // Light from the top left, as `inset -4px -6px 10px #000a` plus a soft highlight.
        let lambert = (-0.45 * nx - 0.5 * ny + 0.74 * nz).max(0.);
        let shade = 0.28 + 0.85 * lambert;
        let spec = (1. - ((nx + 0.36).powi(2) + (ny + 0.48).powi(2)).sqrt() / 0.34).max(0.).powf(1.6) * 0.75;
        let edge = ((1. - d2.sqrt()) * r).clamp(0., 1.); // anti-aliased rim
        let px = |i: usize| ((c[i] * shade + 255. * spec).min(255.)) as u8;
        Rgba([px(0), px(1), px(2), (edge * 255.) as u8])
    })
}

/// A thumbnail behind the Spotlight and the lanes: blurred and at 55 % brightness. Shrinking it to
/// a few pixels and letting the GPU stretch it back is the blur.
pub fn blurred(bytes: &[u8]) -> Option<RgbaImage> {
    let small = image::load_from_memory(bytes).ok()?.resize_exact(24, 14, image::imageops::FilterType::Triangle);
    let mut img = small.to_rgba8();
    for p in img.pixels_mut() {
        for c in &mut p.0[..3] {
            *c = (*c as f32 * 0.55) as u8;
        }
    }
    Some(img)
}

/// The halftone over that picture, `radial-gradient(#0000 1.2px, #00000066 1.6px) 0 0/6px 6px`,
/// for a `w`×`h` card at `k` device px per CSS px.
pub fn mesh(w: u32, h: u32, k: u32) -> RgbaImage {
    RgbaImage::from_fn(w * k, h * k, |x, y| {
        let at = |v: u32| ((v as f32 + 0.5) / k as f32).rem_euclid(6.) - 3.;
        let d = at(x).hypot(at(y));
        Rgba([0, 0, 0, (((d - 1.2) / 0.4).clamp(0., 1.) * 102.) as u8])
    })
}

/// Film grain: light and dark specks, as the Vault's `feTurbulence` overlay at 80 %.
pub fn grain(w: u32, h: u32, seed: u32, strength: f32) -> RgbaImage {
    let mut s = seed.wrapping_mul(2654435761).wrapping_add(1);
    let (n, m) = (w as usize, h as usize);
    let raw: Vec<f32> = (0..n * m)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s & 0xffff) as f32 / 65535. - 0.5
        })
        .collect();
    // A soft 3 × 3 blur (wrapping, so the tile still repeats) makes fine specks like the artifact's
    // fractal noise instead of hard white noise; it also lowers the contrast to what an overlay gives.
    RgbaImage::from_fn(w, h, |x, y| {
        let mut v = 0.;
        for dy in [m - 1, 0, 1] {
            for dx in [n - 1, 0, 1] {
                v += raw[((y as usize + dy) % m) * n + (x as usize + dx) % n];
            }
        }
        let k = (v / 9. * 1.8).clamp(-0.5, 0.5); // slope 1.8, as the artifact's transfer
        let a = (k.abs() * 2. * strength * 255.) as u8;
        if k > 0. { Rgba([255, 255, 255, a]) } else { Rgba([0, 0, 0, a]) }
    })
}

fn disc(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, c: [u8; 3], alpha: f32) {
    if r <= 0.05 {
        return;
    }
    let (w, h) = (img.width() as i32, img.height() as i32);
    let x0 = ((cx - r - 1.).floor() as i32).max(0);
    let x1 = ((cx + r + 1.).ceil() as i32).min(w - 1);
    let y0 = ((cy - r - 1.).floor() as i32).max(0);
    let y1 = ((cy + r + 1.).ceil() as i32).min(h - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let cov = (r + 0.5 - d).clamp(0., 1.) * alpha;
            if cov <= 0. {
                continue;
            }
            let p = img.get_pixel_mut(x as u32, y as u32);
            for i in 0..3 {
                p.0[i] = (p.0[i] as f32 * (1. - cov) + c[i] as f32 * cov) as u8;
            }
            p.0[3] = p.0[3].max((cov * 255.) as u8);
        }
    }
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0., 1.)
}

/// The wall's halftone fields (onboarding background, version c), `u`, `v` in 0..1.
fn field(i: usize, u: f32, v: f32, t: f32) -> f32 {
    match i % 6 {
        0 => {
            let (dx, dy) = (u - 0.62, v - 0.38);
            let d = (dx * dx + (dy * 1.2).powi(2)).sqrt();
            let disc = if d < 0.2 { 0.15 + d * 1.2 } else { 1. };
            let water = if v > 0.62 {
                0.55 + 0.3 * (u * 40. + v * 90. + t * 2.).sin() * ((v - 0.62) * 6.).min(1.) - 0.5 * (-(u - 0.62).abs() * 12.).exp()
            } else {
                0.9 - v * 0.4
            };
            clamp01(disc.min(water))
        }
        1 => {
            let (x, y) = ((u - 0.5) * 2.2, (v - 0.5) * 2.2);
            let d = x * x + y * y;
            if d > 1. {
                return 0.;
            }
            let z = (1. - d).sqrt();
            let l = clamp01(x * -0.5 + y * -0.55 + z * 0.67);
            clamp01(1.05 - l * 1.1)
        }
        2 => {
            let (x, y) = (u - 0.5, v - 0.5);
            let a = y.atan2(x);
            let r = 0.34 + 0.04 * (a * 3. + t + 2.).sin() + 0.03 * (a * 5. - t * 0.7).sin();
            let d = (x * x + y * y).sqrt() / r;
            if d > 1. { 0. } else { clamp01(1. - d * d * 0.9) }
        }
        3 => clamp01(0.25 + 0.5 * (u * 7. + (v * 5.).sin() * 1.6).sin() * (v * 4.).cos() + v * 0.3),
        4 => {
            let d = ((u - 0.5).powi(2) + (v - 0.7).powi(2)).sqrt();
            clamp01(if v > 0.62 { 0.85 - d } else { 0.2 + (1. - v) * 0.35 + if (u - 0.3).abs() < 0.05 && v > 0.35 { 0.6 } else { 0. } })
        }
        _ => clamp01(((u + v * 0.6) * 9.).sin().abs() * 0.7 * (1. - v * 0.4)),
    }
}

/// What kind of window a wall card is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WallKind {
    Photo,
    Clip,
    Song,
    Post,
    Gif,
}

pub const WALL_KINDS: [WallKind; 8] = [WallKind::Photo, WallKind::Clip, WallKind::Song, WallKind::Post, WallKind::Gif, WallKind::Photo, WallKind::Clip, WallKind::Photo];

/// Height of a wall card's picture for width `w` (0 for text posts).
pub fn wall_art_height(i: usize, w: f32) -> f32 {
    let r = match WALL_KINDS[i % 8] {
        WallKind::Photo => if i % 3 != 0 { 1.25 } else { 0.8 },
        WallKind::Clip => 0.62,
        WallKind::Gif => 1.,
        WallKind::Song => 0.5,
        WallKind::Post => 0.,
    };
    (w * r).round()
}

/// The picture of wall card `i` at `w`×`h` CSS px and `k` device px per CSS px. Port of the
/// onboarding artifact's `makeCard`: halftone fields, a dotted waveform, a pixel GIF.
pub fn wall_art(i: usize, w: f32, h: f32, k: f32) -> RgbaImage {
    let (pw, ph) = ((w * k).round() as u32, (h * k).round() as u32);
    let mut img = RgbaImage::from_pixel(pw.max(1), ph.max(1), Rgba([0x15, 0x15, 0x15, 255]));
    let kind = WALL_KINDS[i % 8];
    match kind {
        WallKind::Song => {
            let (cols, rows) = ((w / 7.).floor() as i32, (h / 7.).floor() as i32);
            for y in 0..rows {
                for x in 0..cols {
                    let a = ((x as f32 * 0.45 + i as f32).sin() * (x as f32 * 0.13 + i as f32 * 2.).cos()).abs() * rows as f32 * 0.9;
                    let on = (y as f32 - rows as f32 / 2.).abs() < a / 2.;
                    let c = if on { [0x9a, 0x9a, 0x96] } else { [0x1e, 0x1e, 0x1e] };
                    disc(&mut img, (x as f32 + 0.5) * 7. * k, (y as f32 + 0.5) * 7. * k, 7. * 0.34 * k, c, 1.);
                }
            }
        }
        WallKind::Gif => {
            let b = 10.;
            let (cols, rows) = ((w / b).ceil() as i32, (h / b).ceil() as i32);
            for y in 0..rows {
                for x in 0..cols {
                    let v = crate::theme::hash((x + i as i32 * 3) as f32, y as f32) * 0.5 + 0.5 * ((x + y) as f32 * 0.5 + i as f32).sin();
                    if v > 0.55 {
                        let c = if v > 0.85 { [0xa4, 0xa4, 0xa0] } else { [0x3a, 0x3a, 0x38] };
                        let (x0, y0) = ((x as f32 * b * k) as u32, (y as f32 * b * k) as u32);
                        let s = ((b - 1.) * k) as u32;
                        for yy in y0..(y0 + s).min(ph) {
                            for xx in x0..(x0 + s).min(pw) {
                                img.put_pixel(xx, yy, Rgba([c[0], c[1], c[2], 255]));
                            }
                        }
                    }
                }
            }
        }
        WallKind::Post => {}
        WallKind::Photo | WallKind::Clip => {
            let step = 6.5;
            let a = 0.26 + (i % 3) as f32 * 0.2;
            let (ca, sa) = (a.cos(), a.sin());
            let max = step * 0.48;
            let r = (w * w + h * h).sqrt();
            let mut v = -r;
            while v < r {
                let mut u = -r;
                while u < r {
                    let x = w / 2. + u * ca - v * sa;
                    let y = h / 2. + u * sa + v * ca;
                    if x >= -step && y >= -step && x <= w + step && y <= h + step {
                        let rr = max * clamp01(field(i, x / w, y / h, i as f32)).sqrt();
                        if rr >= 0.35 {
                            disc(&mut img, x * k, y * k, rr * k, [0x86, 0x86, 0x7f], 1.);
                        }
                    }
                    u += step;
                }
                v += step;
            }
            if kind == WallKind::Clip {
                disc(&mut img, w / 2. * k, h / 2. * k, 20. * k, [17, 17, 17], 0.75);
                // play triangle
                let (cx, cy) = (w / 2. * k, h / 2. * k);
                for yy in 0..ph {
                    for xx in 0..pw {
                        let (x, y) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                        // triangle (-6,-9) (10,0) (-6,9) in CSS px
                        let (x, y) = (x / k, y / k);
                        if x >= -6. && x <= 10. && y.abs() <= 9. * (10. - x) / 16. {
                            img.put_pixel(xx, yy, Rgba([0xf2, 0xf2, 0xf0, 255]));
                        }
                    }
                }
            }
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radial_runs_from_centre_to_edge() {
        let img = radial(64, 32, &[Stop(0., [0.; 3], 0.), Stop(0.5, [0.; 3], 0.), Stop(1., [0.; 3], 1.)]);
        assert_eq!(img.get_pixel(32, 16).0[3], 0, "clear centre");
        assert!(img.get_pixel(0, 16).0[3] > 230, "dark edge");
        assert!(img.get_pixel(0, 0).0[3] == 255, "beyond the ellipse stays at the last stop");
    }

    #[test]
    fn ball_is_round_and_lit_from_the_top_left() {
        let b = ball([200., 100., 100.], 40);
        assert_eq!(b.get_pixel(0, 0).0[3], 0);
        let tl = b.get_pixel(13, 12).0[0] as u32;
        let br = b.get_pixel(28, 28).0[0] as u32;
        assert!(tl > br);
    }

    #[test]
    fn mesh_has_clear_holes_on_a_6px_grid() {
        let m = mesh(12, 12, 1);
        assert_eq!(m.get_pixel(2, 2).0[3], 0, "hole at the middle of a cell");
        assert_eq!(m.get_pixel(0, 0).0[3], 102, "dark between holes");
        assert_eq!(m.get_pixel(8, 8).0[3], 0, "and again 6 px on");
    }

    #[test]
    fn wall_art_has_ink() {
        for i in 0..8 {
            let w = 179.;
            let h = wall_art_height(i, w).max(10.);
            let img = wall_art(i, w, h, 1.);
            if WALL_KINDS[i] != WallKind::Post {
                assert!(img.pixels().any(|p| p.0[0] > 0x60), "card {i} draws something");
            }
        }
    }
}
