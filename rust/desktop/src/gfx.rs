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

}
