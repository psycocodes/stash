//! A popup is as tall as its content (BUILD-REQUIREMENTS N9, "Height"): when the content's height
//! changes the box moves to it instead of jumping. GPUI has no height transition, so the content
//! is measured as it is laid out and the box drawn around it is given the height on the way.

use crate::theme::{ease_in, lerp};
use gpui::{Div, IntoElement, Window, div, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

const GROW_S: f32 = 0.26;

/// One popup's height; a new one for each time it opens.
#[derive(Default)]
pub struct Grow {
    /// The content's height at the last layout.
    natural: Rc<Cell<f32>>,
    from: f32,
    to: f32,
    at: Option<Instant>,
}

impl Grow {
    /// The height to draw at `now` for content `natural` high (None before it is measured), and
    /// whether it is still moving.
    fn step(&mut self, natural: f32, still: bool, now: Instant) -> (Option<f32>, bool) {
        if natural <= 0. {
            return (None, false);
        }
        let done = |at: Option<Instant>| at.map_or(1., |at| now.duration_since(at).as_secs_f32() / GROW_S);
        if natural != self.to {
            self.from = match self.to {
                0. => natural,
                to => lerp(self.from, to, ease_in(done(self.at).min(1.))),
            };
            (self.to, self.at) = (natural, Some(now));
        }
        let t = done(self.at);
        if still || t >= 1. || self.from == self.to {
            (self.from, self.at) = (self.to, None);
            return (Some(self.to), false);
        }
        (Some(lerp(self.from, self.to, ease_in(t))), true)
    }

    /// `content` inside `frame`, the box that has the background; `edge` is its border, top and
    /// bottom together.
    pub fn wrap(&mut self, frame: Div, edge: f32, content: impl IntoElement, still: bool, window: &mut Window) -> Div {
        let (height, moving) = self.step(self.natural.get(), still, Instant::now());
        if moving {
            window.request_animation_frame();
        }
        let natural = self.natural.clone();
        frame
            .flex()
            .flex_col()
            .overflow_hidden()
            .when_some(height, |d, h| d.h(px(h + edge)))
            .on_children_prepainted(move |bounds, window, _| {
                let Some(b) = bounds.first() else { return };
                let now = f32::from(b.size.height);
                if (now - natural.get()).abs() > 0.5 {
                    natural.set(now);
                    window.request_animation_frame();
                }
            })
            .child(div().flex_none().child(content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_box_opens_at_its_size_and_moves_to_a_new_one() {
        let (mut g, t0) = (Grow::default(), Instant::now());
        let at = |ms| t0 + Duration::from_millis(ms);
        assert_eq!(g.step(0., false, at(0)), (None, false), "not measured yet");
        assert_eq!(g.step(200., false, at(0)), (Some(200.), false), "no motion on opening");
        assert_eq!(g.step(300., false, at(100)), (Some(200.), true));
        let (mid, moving) = g.step(300., false, at(150));
        assert!(moving && mid.unwrap() > 200. && mid.unwrap() < 300., "{mid:?}");
        // A change on the way carries on from where the box is.
        let (from, _) = g.step(100., false, at(150));
        assert_eq!(from, mid);
        assert_eq!(g.step(100., false, at(500)), (Some(100.), false));
        assert_eq!(g.step(250., true, at(600)), (Some(250.), false), "Less motion");
    }
}
