//! Queue: the Spotlight holds what leads (halftone over its picture, progress round its dotted edge,
//! the boost light after Do it now, Edge closes and "Saved" when it finishes), the other running
//! downloads are lanes under it, then Now (paused), Needs you, Up next and Done. Rows arrive one
//! after the other and fold away; once the Spotlight scrolls off a slim bar takes its place. Wide
//! windows show the list and the Download page side by side.

use crate::glyph::{self, Glyph};
use crate::home::{base_name, host_of};
use crate::jobpage::{rate, type_colour};
use crate::queue::{self, Act, Entry, Group, Jobs, Tone};
use crate::theme::*;
use crate::ui::{StashApp, icon, sec_label, short};
use download_engine::State;
use gpui::{
    Bounds, ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent, ObjectFit, Pixels, Point, ScrollHandle, Stateful, Window, canvas, div,
    fill, img, point, prelude::*, px, size,
};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// From this window width the Queue is two panes: list and Download page.
pub const WIDE: f32 = 980.;
const LIST_W: f32 = 400.;
const SIDE: f32 = 20.;
/// The rail's share of the left edge.
pub const RAIL: f32 = 72.;
const SPOT_H: f32 = 141.;
const ROW_H: f32 = 66.;
const LANE_H: f32 = 64.;
const ORB: f32 = 46.;
const R: f32 = 21.;
const FOLD: f32 = 0.56;
const ARRIVE: f32 = 0.48;
const BOOST_T: f32 = 2.6;
/// A finished lead says Saved until `SAVED`, then leaves; the next comes at `FINISH_END`.
const SAVED: f32 = 1.1;
const FINISH_END: f32 = 1.4;
/// Scrolled this far, the Spotlight's bottom is within 90 of the top and the slim bar shows.
const SLIM_AT: f32 = 22. + 44. + 9. + SPOT_H - 90.;

pub struct QueueUi {
    /// The download whose page is open.
    pub selected: Option<u64>,
    pub opened_at: Option<Instant>,
    /// When the narrow window went from a page back to the list.
    pub back_at: Option<Instant>,
    /// Cancel or Discard pressed once on the Download page: the job, and when.
    pub ask: Option<(u64, Instant)>,
    /// A marble turning after a tap.
    pub spin: Option<(u64, Instant)>,
    /// Taps on a plain marble, which change its colour.
    pub tint: HashMap<u64, usize>,
    pub retried_at: HashMap<u64, Instant>,
    /// The Spotlight's lead, kept while it runs ("Spotlight stays put").
    pub lead: Option<u64>,
    lead_since: Option<Instant>,
    /// The lead came in through Do it now: it pushes in from above.
    pushed: bool,
    /// The lead that just finished: its edge closes and it says Saved for a moment.
    finished: Option<(u64, Instant)>,
    pub failed_at: HashMap<u64, Instant>,
    pub result_at: HashMap<u64, Instant>,
    states: HashMap<u64, State>,
    pub started: Instant,
    pub scroll: ScrollHandle,
    /// The rows as of the last change, to tell what arrived and what left.
    shown: Vec<(Group, Entry)>,
    loaded: bool,
    arrived: HashMap<u64, Instant>,
    /// Rows folding away: group, place in it, the row as it was, since when.
    leaving: Vec<(Group, usize, Entry, Instant)>,
    /// Do it now was just pressed on this download.
    pub boost: Option<(u64, Instant)>,
    /// The right-click menu: job, place, since when.
    pub menu: Option<(u64, Point<Pixels>, Instant)>,
    slim: (bool, Instant),
    /// Tapping the slim bar scrolls back up from here.
    to_top: Option<(f32, Instant)>,
    /// Progress as drawn, easing to the engine's.
    drawn: HashMap<u64, f32>,
    frame: Instant,
    empty_since: Option<Instant>,
}

impl Default for QueueUi {
    fn default() -> Self {
        let now = Instant::now();
        QueueUi {
            selected: None,
            opened_at: None,
            back_at: None,
            ask: None,
            spin: None,
            tint: HashMap::new(),
            retried_at: HashMap::new(),
            lead: None,
            lead_since: None,
            pushed: false,
            finished: None,
            failed_at: HashMap::new(),
            result_at: HashMap::new(),
            states: HashMap::new(),
            started: now,
            scroll: ScrollHandle::new(),
            shown: Vec::new(),
            loaded: false,
            arrived: HashMap::new(),
            leaving: Vec::new(),
            boost: None,
            menu: None,
            slim: (false, now),
            to_top: None,
            drawn: HashMap::new(),
            frame: now,
            empty_since: None,
        }
    }
}

fn running(e: &Entry) -> bool {
    matches!(e.job.state, State::Running | State::Downloaded)
}

/// Who leads the Spotlight: the current lead while it still runs; else a Do it now download; else
/// the oldest running one (the one you made first).
pub fn pick_lead(entries: &[Entry], current: Option<u64>) -> Option<u64> {
    if let Some(id) = current
        && let Some(e) = entries.iter().find(|e| e.job.id == id && running(e))
        && (e.job.priority || !entries.iter().any(|o| o.job.priority && running(o) && o.job.id != id))
    {
        return Some(id);
    }
    entries.iter().filter(|e| running(e)).min_by_key(|e| (!e.job.priority, e.job.live, e.job.id)).map(|e| e.job.id)
}

impl QueueUi {
    pub fn open(&mut self, id: u64) {
        self.selected = Some(id);
        self.opened_at = Some(Instant::now());
        self.ask = None;
    }

    pub fn retried(&mut self, id: u64) {
        self.failed_at.remove(&id);
        self.retried_at.insert(id, Instant::now());
    }

    /// The job in the Spotlight right now: a just finished one for a moment, then the lead.
    fn in_spot(&self, still: bool) -> (Option<u64>, Option<f32>) {
        let end = if still { SAVED } else { FINISH_END };
        match self.finished {
            Some((id, at)) if at.elapsed().as_secs_f32() < end => (Some(id), Some(at.elapsed().as_secs_f32())),
            _ => (self.lead, None),
        }
    }

    pub fn on_feed(&mut self, jobs: &Jobs, now: Instant) {
        let entries = jobs.entries();
        for e in &entries {
            let was = self.states.insert(e.job.id, e.job.state);
            if was.is_some() && was != Some(e.job.state) {
                match e.job.state {
                    State::Failed => {
                        self.failed_at.insert(e.job.id, now);
                    }
                    State::Done => {
                        self.result_at.insert(e.job.id, now);
                    }
                    _ => {}
                }
            }
        }
        self.states.retain(|id, _| jobs.jobs.contains_key(id));
        let next = pick_lead(&entries, self.lead);
        if next != self.lead {
            let done = self.lead.filter(|&old| entries.iter().any(|e| e.job.id == old && e.job.state == State::Done));
            if let Some(old) = done {
                self.finished = Some((old, now));
            }
            self.pushed = done.is_none() && entries.iter().any(|e| Some(e.job.id) == next && e.job.priority);
            self.lead_since = Some(if done.is_some() { now + Duration::from_secs_f32(FINISH_END) } else { now });
            self.lead = next;
        }
        let spot = self.in_spot(false).0;
        let listing = jobs.listing(spot);
        if self.loaded {
            let here = |list: &[(Group, Entry)], g: Group, id: u64| list.iter().any(|(lg, l)| *lg == g && l.job.id == id);
            let new = listing.iter().filter(|(g, e)| !here(&self.shown, *g, e.job.id));
            for (n, (_, e)) in new.enumerate() {
                self.arrived.insert(e.job.id, now + Duration::from_millis(50 * n.min(6) as u64));
            }
            let mut place: HashMap<Group, usize> = HashMap::new();
            for (g, e) in &self.shown {
                let i = place.entry(*g).or_default();
                if !here(&listing, *g, e.job.id) && spot != Some(e.job.id) {
                    self.leaving.push((*g, *i, e.clone(), now));
                }
                *i += 1;
            }
        }
        self.leaving.retain(|l| l.3.elapsed().as_secs_f32() < FOLD);
        self.arrived.retain(|id, _| jobs.jobs.contains_key(id));
        self.drawn.retain(|id, _| jobs.jobs.contains_key(id));
        self.shown = listing;
        self.loaded = true;
    }
}

/// The colour a download without a picture is drawn in.
fn colour_of(e: &Entry) -> u32 {
    if e.job.live {
        RED
    } else if e.items.is_some() {
        TYPE_PLAYLIST
    } else {
        type_colour(&e.job)
    }
}

fn button(id: impl Into<gpui::ElementId>, label: impl Into<gpui::SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label.into())
        .tab_stop(true)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .cursor_pointer()
        .focus_visible(|s| s.bg(rgb(0x3a3a3a)))
}

/// The 34 high pill at a row's end.
fn act_pill(id: impl Into<gpui::ElementId>, label: &'static str) -> Stateful<Div> {
    button(id, label).h(px(34.)).min_w(px(74.)).px(px(13.)).rounded(px(17.)).bg(rgb(S3)).text_size(px(12.5)).font_weight(FontWeight::MEDIUM).hover(|s| s.bg(rgb(0x2a2a2a)))
}

/// The amber Do it now bolt on a lane.
fn bolt(id: u64) -> Stateful<Div> {
    button(("bolt", id), "Do it now")
        .size(px(26.))
        .rounded(px(13.))
        .bg(rgba_a(0, 0.47))
        .border_1()
        .border_color(rgba_a(0xffffff, 0.19))
        .child(icon("bolt", 12., BOOST))
}

impl StashApp {
    /// Bytes per second of a row; a playlist's is its items' together.
    pub fn speed_of(&self, id: u64) -> f64 {
        let own = |id: u64| self.speed.get(&id).map(|s| s.bps).unwrap_or(0.);
        own(id) + self.jobs.items(id).map(|j| own(j.id)).sum::<f64>()
    }

    pub fn page_queue(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let still = self.reduce_motion();
        let now = Instant::now();
        let dt = now.duration_since(self.queue.frame).as_secs_f32().min(1. / 30.);
        self.queue.frame = now;
        let entries = self.jobs.entries();
        let folding = self.queue.leaving.iter().any(|l| l.3.elapsed().as_secs_f32() < FOLD) && !still;
        if entries.is_empty() && !folding {
            let since = *self.queue.empty_since.get_or_insert(now);
            if !still && window.is_visible() {
                window.request_animation_frame();
            }
            let title = div().h(px(44.)).flex().items_center().text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).child("Queue");
            return div()
                .size_full()
                .relative()
                .child(div().absolute().top_0().left(px(RAIL)).right_0().bottom_0().child(glyph::empty(Glyph::Tea, since, still)))
                .child(div().relative().pl(px(RAIL + SIDE)).pt(px(22.)).child(title));
        }
        self.queue.empty_since = None;
        let wide = w >= WIDE;
        let content = w - RAIL;
        let selected = self.queue.selected.filter(|&id| self.jobs.jobs.contains_key(&id));
        if !wide && let Some(id) = selected {
            return div().size_full().pl(px(RAIL)).child(self.job_page(id, content, h, false, window, cx));
        }
        let list_w = if wide { LIST_W } else { (content - 48.).min(620.) + 2. * SIDE };
        let list = self.queue_list(list_w, &entries, dt, window, cx);
        let menu = self.queue_menu(w, h, window, cx);
        if !wide {
            // Back from a page: the list comes in from the left.
            let t = self.queue.back_at.map_or(9., |at| at.elapsed().as_secs_f32());
            let (mut alpha, mut x) = (1., 0.);
            if !still && t < 0.26 {
                window.request_animation_frame();
                let k = leave(t / 0.26);
                (alpha, x) = (k, -28. * (1. - k));
            }
            return div().size_full().relative().flex().justify_center().pl(px(RAIL)).child(list.left(px(x)).opacity(alpha)).children(menu);
        }
        let shown = selected.or(self.queue.lead).or_else(|| {
            let rows = self.jobs.listing(None);
            [Group::UpNext, Group::Done].iter().find_map(|g| rows.iter().find(|r| r.0 == *g).map(|r| r.1.job.id))
        });
        let detail = match shown {
            Some(id) => self.job_page(id, content - LIST_W, h, true, window, cx),
            None => div().size_full().flex().items_center().justify_center().text_size(px(14.)).text_color(rgb(T3)).child("Pick a download to see it here."),
        };
        div()
            .size_full()
            .relative()
            .flex()
            .pl(px(RAIL))
            .child(list)
            .child(div().flex_1().h_full().rounded_tl(px(22.)).bg(rgb(PANE)).child(detail))
            .children(menu)
    }

    fn queue_list(&mut self, lw: f32, entries: &[Entry], dt: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let still = self.reduce_motion();
        let cw = lw - 2. * SIDE;
        let mut moving = false;
        let (spot_id, finishing) = self.queue.in_spot(still);
        let spot = spot_id.and_then(|id| self.jobs.entry(id));
        let rows = self.jobs.listing(spot.as_ref().map(|e| e.job.id));
        let queued = entries.iter().filter(|e| e.job.state == State::Queued).count();
        let saving = entries.iter().filter(|e| running(e)).count();
        let header = self.queue_header(entries, saving, queued, cx);

        let mut body = div().flex().flex_col();
        if let Some(e) = &spot {
            body = body.child(self.spotlight(e, saving, cw, finishing, dt, &mut moving, cx));
        }
        // Lanes: the other running downloads, then each group under its own label.
        let now_s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let base = self.out_dir().map(|d| base_name(&d)).unwrap_or_default();
        let base = base.rsplit('/').next().unwrap_or(&base).to_string();
        let done_today = rows.iter().filter(|r| r.0 == Group::Done).all(|r| now_s.saturating_sub(r.1.job.updated) < 86_400);
        let urgent = entries.iter().any(|e| e.job.priority && matches!(e.job.state, State::Running | State::Queued));
        for group in [Group::Lane, Group::Now, Group::NeedsYou, Group::UpNext, Group::Done] {
            let lane = group == Group::Lane;
            let (height, gap) = if lane { (LANE_H, 7.) } else { (ROW_H, 8.) };
            // (row, how far folded away: 0 is a live row)
            let mut list: Vec<(Entry, f32)> = rows.iter().filter(|r| r.0 == group).map(|r| (r.1.clone(), 0.)).collect();
            let count = list.len();
            if !still {
                for (g, i, e, at) in &self.queue.leaving {
                    let t = at.elapsed().as_secs_f32();
                    if *g == group && t < FOLD {
                        moving = true;
                        list.insert((*i).min(list.len()), (e.clone(), ease_in(t / FOLD).max(0.001)));
                    }
                }
            }
            if list.is_empty() {
                continue;
            }
            if !lane {
                let label = match group {
                    Group::Now => "Now",
                    Group::NeedsYou => "Needs you",
                    Group::UpNext => "Up next",
                    _ if done_today => "Done today",
                    _ => "Done",
                };
                body = body.child(div().mt(px(24.)).mb(px(4.)).flex().justify_between().child(sec_label(label)).child(sec_label(count.to_string())));
            }
            for (i, (e, k)) in list.into_iter().enumerate() {
                let folded = k > 0.;
                let row = if lane {
                    self.lane(&e, cw, urgent && !e.job.priority && !e.job.live, dt, &mut moving, folded, cx)
                } else {
                    self.queue_row(&e, &base, now_s, folded, cx)
                };
                // Arrive from the left, one after the other.
                let (mut a, mut x, mut y) = (1., 0., 0.);
                if !still && !folded {
                    if let Some(at) = self.queue.arrived.get(&e.job.id) {
                        let k = prog(at.elapsed().as_secs_f32(), 0., ARRIVE);
                        if k < 1. {
                            moving = true;
                            (a, x) = (ease_in(k), -28. * (1. - ease_in(k)));
                        }
                    }
                    // Do it now pushes the lanes down after the new lead.
                    if lane && self.queue.pushed {
                        let since = self.queue.lead_since.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
                        let k = prog(since, 0.06 + 0.05 * i as f32, 0.38);
                        if k < 1. {
                            moving = true;
                            (a, y) = (0.4 + 0.6 * ease_in(k), -10. * (1. - ease_in(k)));
                        }
                    }
                }
                let top = if lane { gap } else if i > 0 { gap } else { 0. };
                body = body.child(
                    div()
                        .flex_none()
                        .mt(px(top * (1. - k)))
                        .h(px(height * (1. - k)))
                        .overflow_hidden()
                        .opacity(a * (1. - k))
                        .child(row.relative().left(px(x)).top(px(y))),
                );
            }
        }

        // The slim bar, once the Spotlight has scrolled away.
        if let Some((from, at)) = self.queue.to_top {
            let k = if still { 1. } else { ease_in(prog(at.elapsed().as_secs_f32(), 0., 0.3)) };
            self.queue.scroll.set_offset(point(px(0.), px(-from * (1. - k))));
            if k < 1. {
                moving = true;
            } else {
                self.queue.to_top = None;
            }
        }
        let scrolled = -f32::from(self.queue.scroll.offset().y);
        let want = spot.is_some() && scrolled > SLIM_AT;
        if want != self.queue.slim.0 {
            self.queue.slim = (want, Instant::now());
        }
        let t = if still { 9. } else { self.queue.slim.1.elapsed().as_secs_f32() };
        moving |= t < 0.3;
        let slim = (want || t < 0.3).then(|| {
            let (a, y) = if want {
                (ease_in(prog(t, 0., 0.22)), -8. * (1. - ease_in(prog(t, 0., 0.3))))
            } else {
                (1. - leave(prog(t, 0., 0.22)), -8. * leave(prog(t, 0., 0.3)))
            };
            // It occludes: the rows scrolled under it must not take the tap. The page colour fades
            // out above and behind it.
            let shade = gpui::linear_gradient(180., gpui::linear_color_stop(rgb(S1), 0.7), gpui::linear_color_stop(rgba_a(S1, 0.), 1.));
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h(px(70.))
                .opacity(a)
                .child(div().absolute().top_0().left_0().size_full().bg(shade))
                .child(div().absolute().left(px(SIDE)).right(px(SIDE)).top(px(12. + y)).occlude().child(self.slim_bar(spot.as_ref(), saving, cx)))
        });

        if moving && !still {
            window.request_animation_frame();
        }
        div()
            .w(px(lw))
            .flex_none()
            .h_full()
            .relative()
            .child(
                div()
                    .id("queue-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.queue.scroll)
                    .px(px(SIDE))
                    .pt(px(22.))
                    .pb(px(28.))
                    .child(header)
                    .children(self.skipped_links(cx))
                    .child(body),
            )
            .children(slim)
    }

    /// Links the last stash left out: a note on top of the list until it is closed.
    fn skipped_links(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.skipped.is_empty() {
            return None;
        }
        let (head, shown, more) = queue::skipped_note(&self.skipped, self.skipped_all);
        let words = div()
            .flex_1()
            .min_w_0()
            .py(px(13.))
            .child(head)
            .children(shown.into_iter().map(|u| div().truncate().child(u)))
            .when(more > 0, |d| {
                d.child(button("skipped-more", format!("and {more} more")).justify_start().h(px(24.)).text_color(rgb(TEXT)).child(format!("and {more} more")).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.skipped_all = true;
                    cx.notify();
                })))
            });
        let close = button("skipped-close", "Close").size(px(44.)).rounded(px(22.)).hover(|s| s.bg(rgb(S3))).child(icon("x", 14., T2)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.skipped.clear();
            cx.notify();
        }));
        Some(div().flex_none().mt(px(6.)).flex().items_start().gap(px(8.)).text_size(px(13.)).line_height(px(18.)).text_color(rgb(T2)).child(words).child(close))
    }

    fn queue_header(&mut self, entries: &[Entry], saving: usize, queued: usize, cx: &mut Context<Self>) -> Div {
        let open = entries.iter().filter(|e| !matches!(e.job.state, State::Done | State::Canceled | State::Failed)).count();
        let sub = if saving > 0 {
            format!("{saving} saving, {queued} waiting")
        } else if open > 0 {
            format!("{open} waiting")
        } else if !entries.is_empty() {
            "All caught up".into()
        } else {
            String::new()
        };
        let active: Vec<u64> = entries.iter().filter(|e| matches!(e.job.state, State::Running | State::Queued) && !e.job.live).map(|e| e.job.id).collect();
        let paused: Vec<u64> = entries.iter().filter(|e| e.job.state == State::Paused).map(|e| e.job.id).collect();
        let done: Vec<u64> = entries.iter().filter(|e| e.job.state == State::Done).map(|e| e.job.id).collect();
        let resume = active.is_empty() && !paused.is_empty();
        let idle = active.is_empty() && paused.is_empty();
        let (word, ids) = if resume { (Act::Resume, paused) } else { (Act::Pause, active) };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .min_h(px(44.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_baseline()
                    .gap(px(8.))
                    .whitespace_nowrap()
                    .child(div().flex_none().text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).child("Queue"))
                    .child(div().flex_none().text_size(px(13.)).text_color(rgb(T3)).child(sub)),
            )
            .child(
                button("pause-all", if resume { "Resume all" } else { "Pause all" })
                    .size(px(42.))
                    .rounded(px(21.))
                    .bg(rgb(0x1f1f1f))
                    .opacity(if idle { 0.4 } else { 1. })
                    .child(icon(if resume { "play" } else { "pause" }, 18., TEXT))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        for &id in &ids {
                            this.act(id, word, cx);
                        }
                    })),
            )
            .when(!done.is_empty(), |d| {
                d.child(button("clear-done", "Clear done").h(px(42.)).px(px(16.)).rounded(px(21.)).bg(rgb(0x1f1f1f)).text_size(px(13.)).child("Clear done").on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        // One by one: the engine's clear_finished would take failed downloads too.
                        for &id in &done {
                            this.act(id, Act::Remove, cx);
                        }
                        if this.queue.selected.is_some_and(|s| done.contains(&s)) {
                            this.queue.selected = None;
                        }
                    },
                )))
            })
    }

    /// The round picture of a row: the thumbnail, or a marble in the type's colour.
    fn orb(&mut self, e: &Entry, d: f32) -> Div {
        let pic = div().size(px(d)).flex_none().rounded(px(d / 2.)).overflow_hidden().relative();
        match self.thumbs.get(&e.job.url).cloned() {
            Some(t) => pic.child(img(t).size_full().rounded(px(d / 2.)).object_fit(ObjectFit::Cover)).shadow(vec![hairline(rgba_a(0xffffff, 0.15))]),
            None => pic.child(img(self.art.ball(colour_of(e))).size_full()),
        }
    }

    /// The halftone surface the Spotlight and lanes share: the picture blurred and darkened (or the
    /// type's colour) under the mesh.
    fn tone(&mut self, e: &Entry, w: f32, h: f32) -> Div {
        let full = || div().absolute().top_0().left_0().size_full().rounded(px(R));
        let picture = self.thumbs.get(&e.job.url).cloned().and_then(|t| self.art.blurred(&e.job.url, &t));
        let back = match picture {
            Some(p) => full().child(img(p).size_full().rounded(px(R)).object_fit(ObjectFit::Fill)),
            None => full().bg(rgb3(mix3(hex3(colour_of(e)), [20.; 3], 0.74), 1.)),
        };
        full()
            .child(back)
            .child(full().bg(gpui::linear_gradient(160., gpui::linear_color_stop(rgba_a(0xffffff, 0.07), 0.), gpui::linear_color_stop(rgba_a(0, 0.46), 1.))))
            .child(full().child(img(self.art.mesh(w, h)).size_full().rounded(px(R))))
    }

    /// Progress as drawn: eases to the engine's value over about 400 ms.
    pub fn drawn(&mut self, e: &Entry, dt: f32, moving: &mut bool) -> f32 {
        let target = e.job.progress.unwrap_or(0.).clamp(0., 1.);
        if self.reduce_motion() {
            return target;
        }
        let v = self.queue.drawn.entry(e.job.id).or_insert(target);
        *moving |= follow(v, target, 10., dt);
        *v
    }

    /// The speed, size and folder under a running download's title.
    fn running_meta(&mut self, e: &Entry) -> Div {
        let j = &e.job;
        let speed = self.speed_of(j.id);
        let base = self.out_dir().map(|d| base_name(&d)).unwrap_or_default();
        let folder = queue::folder_name(j, base.rsplit('/').next().unwrap_or(&base)).to_string();
        let row = div().mt(px(2.)).flex().items_center().gap(px(9.)).overflow_hidden().whitespace_nowrap().font_family(MONO).text_size(px(11.));
        if j.live {
            return row.text_color(rgb(0xff6b6b)).child("● Recording");
        }
        let failed = e.items.map(|i| i.failed).filter(|&n| n > 0);
        row.text_color(rgb(0xd2d2d0))
            .child(rate(speed))
            .children(match failed {
                Some(n) => Some(format!("{n} failed so far")),
                None => (j.bytes > 0).then(|| queue::bytes(j.bytes)),
            })
            .child(div().flex().items_center().gap(px(4.)).child(icon("folder", 14., MINI_FOLDER)).child(short(&folder, 18)))
    }

    #[allow(clippy::too_many_arguments)]
    fn spotlight(&mut self, e: &Entry, saving: usize, cw: f32, finishing: Option<f32>, dt: f32, moving: &mut bool, cx: &mut Context<Self>) -> Div {
        let still = self.reduce_motion();
        let j = e.job.clone();
        let id = j.id;
        let saved = finishing.is_some();
        let p = if saved { 1. } else { self.drawn(e, dt, moving) };
        // Push in: a new lead drops in from above; otherwise the next one fades in.
        let since = self.queue.lead_since.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        let (mut alpha, mut y) = (1., 0.);
        let mut edge = 1.;
        match finishing {
            Some(t) if !still => {
                *moving = true;
                let k = leave(prog(t, SAVED, FINISH_END - SAVED));
                (alpha, y) = (1. - k, 6. * k);
                edge = 1. - 0.45 * (prog(t, 0., 0.7) * std::f32::consts::PI).sin();
            }
            Some(_) => *moving = true,
            None if !still && self.queue.pushed && since < 0.42 => {
                *moving = true;
                let k = ease_in(since / 0.42);
                (alpha, y) = (k, -12. * (1. - k));
            }
            None if !still && since < 0.26 => {
                *moving = true;
                alpha = ease_out_css(since / 0.26);
            }
            None => {}
        }
        let boost = self.queue.boost.filter(|b| b.0 == id && !still).map(|b| b.1.elapsed().as_secs_f32()).filter(|&t| t < BOOST_T);
        *moving |= boost.is_some();
        let live = j.live && !saved;
        let held = false;
        let (small, num, unit) = if saved {
            ("DONE", "Saved".to_string(), "")
        } else if live {
            ("LIVE", queue::bytes(j.bytes), "")
        } else if let Some(i) = e.items {
            ("SAVED", i.saved.to_string(), "")
        } else if j.state == State::Downloaded {
            ("SAVING", "100".into(), "%")
        } else {
            (if held { "WAITING" } else { "DONE" }, format!("{}", (p * 100.).floor() as u32), "%")
        };
        let unit = match e.items {
            Some(i) if !saved => format!("/{}", i.total),
            _ => unit.to_string(),
        };
        let site = if e.items.is_some() { "playlist".to_string() } else { host_of(&j.url) }.to_uppercase();
        let chip = if saving > 1 && !j.priority && !saved { format!("{saving} DOWNLOADING · {site}") } else { site };
        let title = queue::title(&j);
        let meta = self.running_meta(e);
        let surface = self.tone(e, cw, SPOT_H);
        let edge_c = if live { RED } else { TEXT };
        let tag = || div().h(px(22.)).flex().items_center().gap(px(3.)).rounded(px(11.)).text_size(px(9.5)).font_family(MONO).font_weight(FontWeight::MEDIUM);
        let card = button("lead", format!("{title}, {} percent", (p * 100.).floor() as u32))
            .relative()
            .block()
            .h(px(SPOT_H))
            .rounded(px(R))
            .overflow_hidden()
            .bg(rgb(0x1a1a1a))
            .child(surface)
            .when(live, |d| d.border_2().border_color(rgba_a(RED, 0.67)))
            .child(
                div()
                    .absolute()
                    .top(px(12.))
                    .left(px(12.))
                    .flex()
                    .gap(px(6.))
                    .when(j.priority && !saved, |d| {
                        d.child(
                            tag()
                                .px(px(7.))
                                .bg(rgb(BOOST))
                                .text_color(rgb(0x1d1600))
                                .child(icon("bolt", 11., 0x1d1600))
                                .children(boost.map(|t| div().opacity(sm(0., 0.2, t) * (1. - sm(2.3, BOOST_T, t))).child("Boost applied"))),
                        )
                    })
                    .child(tag().px(px(8.)).bg(rgba_a(0, 0.53)).text_color(rgb(0xd8d8d8)).child(chip)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(10.))
                    .right(px(14.))
                    .flex()
                    .flex_col()
                    .items_end()
                    .child(div().font_family(MONO).text_size(px(9.)).font_weight(FontWeight::MEDIUM).text_color(rgba_a(0xcfcfcf, 0.8)).child(small))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .text_size(px(26.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if live { 0xff6b6b } else { TEXT }))
                            .child(num)
                            .child(div().text_color(rgba_a(0xffffff, 0.44)).child(unit)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(14.))
                    .right(px(14.))
                    .bottom(px(14.))
                    .child(div().text_size(px(14.5)).font_weight(FontWeight::SEMIBOLD).truncate().child(title))
                    .child(meta),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.queue.open(id);
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.row_menu(id, ev.position, cx)));
        // The edge is drawn over the card, not in it: its dots reach a little past the rounded corners.
        let rim = canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                if !live {
                    paint_rim(b, p, edge, boost, edge_c, window);
                }
            },
        );
        div().flex_none().mt(px(9.)).child(div().relative().top(px(y)).opacity(alpha).child(card).child(rim.absolute().top_0().left_0().size_full()))
    }

    /// One running download under the lead.
    #[allow(clippy::too_many_arguments)]
    fn lane(&mut self, e: &Entry, cw: f32, held: bool, dt: f32, moving: &mut bool, gone: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let j = e.job.clone();
        let id = j.id;
        let p = self.drawn(e, dt, moving);
        let title = queue::title(&j);
        let number = match e.items {
            Some(i) => format!("{}/{}", i.saved, i.total),
            None if j.live => queue::bytes(j.bytes),
            None => format!("{}%", (p * 100.).floor() as u32),
        };
        let second = if held {
            div().mt(px(3.)).font_family(MONO).text_size(px(10.)).text_color(rgb(0xd2d2d0)).child("Waits for the first one")
        } else {
            let fill_c = if j.live { RED } else { 0xffffff };
            div().child(self.running_meta(e)).child(
                div().mt(px(5.)).h(px(2.)).rounded(px(1.)).bg(rgba_a(0xffffff, 0.22)).child(div().h_full().rounded(px(1.)).w(gpui::relative(if j.live { 1. } else { p })).bg(rgb(fill_c))),
            )
        };
        let surface = self.tone(e, cw, LANE_H);
        let orb = self.orb(e, ORB);
        let bolt = (!j.live && e.items.is_none() && !j.priority && !held && j.state == State::Running).then(|| {
            bolt(id).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.control(id, "now", cx);
            }))
        });
        button((if gone { "gone-lane" } else { "lane" }, id), format!("{title}, {number}"))
            .flex()
            .justify_start()
            .relative()
            .w_full()
            .h(px(LANE_H))
            .pl(px(9.))
            .pr(px(11.))
            .gap(px(10.))
            .rounded(px(R))
            .overflow_hidden()
            .opacity(if held { 0.55 } else { 1. })
            .child(surface)
            .child(orb)
            .child(div().relative().flex_1().min_w_0().child(div().text_size(px(13.5)).font_weight(FontWeight::MEDIUM).truncate().child(title)).child(second))
            .child(div().relative().min_w(px(46.)).text_right().font_family(MONO).text_size(px(11.)).font_weight(FontWeight::MEDIUM).child(number))
            .children(bolt)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.queue.open(id);
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.row_menu(id, ev.position, cx)))
    }

    /// One row: orb, title, a line about it and the action its state offers.
    fn queue_row(&mut self, e: &Entry, base: &str, now_s: u64, gone: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let j = e.job.clone();
        let id = j.id;
        let sel = self.queue.selected == Some(id);
        let (meta, tone) = queue::meta(e, self.jobs.size(e), base, now_s);
        let done = j.state == State::Done;
        let title = queue::title(&j);
        let orb = self.orb(e, ORB).when(done, |d| d.child(div().absolute().top_0().left_0().size_full().rounded(px(ORB / 2.)).flex().items_center().justify_center().bg(rgba_a(0, 0.53)).child(icon("check", 20., TEXT))));
        let folder_icon = (done && tone == Tone::Dim).then(|| icon("folder", 15., MINI_FOLDER));
        let act = |word: Act, name: &'static str, label: &'static str, cx: &mut Context<Self>| {
            act_pill((name, id), label).child(label).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.act(id, word, cx);
            }))
        };
        let right: Option<Stateful<Div>> = match j.state {
            State::Failed | State::Canceled => match queue::actions(&j)[0] {
                Act::Retry => Some(act(Act::Retry, "retry", "Retry", cx)),
                Act::OpenLink => Some(act(Act::OpenLink, "link", "Open link", cx)),
                Act::ChooseFolder => Some(act(Act::ChooseFolder, "choose", "Choose folder", cx)),
                _ => None,
            },
            State::Paused => Some(act(Act::Resume, "resume", "Resume", cx)),
            State::Queued if !j.priority => Some(
                act_pill(("now", id), "Do it now")
                    .bg(rgb(0x1d1d1d))
                    .border_1()
                    .border_color(rgb(0x333333))
                    .text_color(rgb(BOOST))
                    .child(icon("bolt", 12., BOOST))
                    .child("Do it now")
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.control(id, "now", cx);
                    })),
            ),
            _ => None,
        };
        let remove = matches!(j.state, State::Failed | State::Canceled).then(|| {
            button(("drop", id), format!("Remove {title}")).size(px(32.)).rounded(px(16.)).hover(|s| s.bg(rgb(S3))).child(icon("x", 14., T3)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.act(id, Act::Remove, cx);
            }))
        });
        let meta_colour = match tone {
            Tone::Dim => T3,
            Tone::Note => T2,
            Tone::Bad => RED_SOFT,
        };
        button((if gone { "gone" } else { "row" }, id), title.clone())
            .flex()
            .justify_start()
            .h(px(ROW_H))
            .w_full()
            .px(px(6.))
            .gap(px(12.))
            .rounded(px(18.))
            .when(sel, |d| d.bg(rgb(0x171717)))
            .hover(|s| s.bg(rgb(0x161616)))
            .child(orb)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .when(j.priority && !done, |d| d.child(icon("bolt", 11., BOOST)))
                            .child(div().flex_1().min_w_0().text_size(px(13.5)).font_weight(FontWeight::MEDIUM).truncate().child(title)),
                    )
                    .child(div().mt(px(2.)).flex().items_center().gap(px(6.)).font_family(MONO).text_size(px(10.5)).text_color(rgb(meta_colour)).children(folder_icon).child(div().truncate().child(meta))),
            )
            .children(right)
            .children(remove)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.queue.open(id);
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.row_menu(id, ev.position, cx)))
    }

    fn row_menu(&mut self, id: u64, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.queue.menu = Some((id, at, Instant::now()));
        cx.notify();
    }

    /// Right click: everything the engine accepts for that download.
    fn queue_menu(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let (id, at, since) = self.queue.menu?;
        let e = self.jobs.entry(id)?;
        let live = e.job.live && e.job.state == State::Running;
        let items: Vec<(&'static str, &'static str)> = queue::actions(&e.job)
            .iter()
            .filter(|a| !(live && **a == Act::Pause))
            .filter_map(|a| a.control())
            .map(|word| match word {
                "pause" => ("pause", "Pause"),
                "resume" => ("resume", "Resume"),
                "retry" => ("retry", "Retry"),
                "cancel" => ("cancel", "Cancel"),
                _ => ("remove", "Remove"),
            })
            .chain(live.then_some(("stop", "Stop and keep")))
            .collect();
        if items.is_empty() {
            return None;
        }
        let a = if self.reduce_motion() { 1. } else { ease_in(prog(since.elapsed().as_secs_f32(), 0., 0.24)) };
        if a < 1. {
            window.request_animation_frame();
        }
        let x = f32::from(at.x).min(w - 208.);
        let y = f32::from(at.y).min(h - (items.len() as f32 * 40. + 20.));
        let panel = div().absolute().left(px(x)).top(px(y)).w(px(200.)).p(px(6.)).rounded(px(18.)).bg(rgb(0x1b1b1b)).border_1().border_color(rgb(0x2a2a2a)).opacity(a).children(
            items.into_iter().map(|(word, label)| {
                button(word, label)
                    .justify_start()
                    .h(px(40.))
                    .px(px(12.))
                    .rounded(px(12.))
                    .text_size(px(13.5))
                    .when(matches!(word, "cancel" | "remove"), |d| d.text_color(rgb(RED_SOFT)))
                    .hover(|s| s.bg(rgba_a(0xffffff, 0.05)))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.queue.menu = None;
                        this.control(id, word, cx);
                    }))
            }),
        );
        let close = |this: &mut StashApp, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<StashApp>| {
            this.queue.menu = None;
            cx.notify();
        };
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(div().id("menu-away").absolute().top_0().left_0().size_full().occlude().on_mouse_down(MouseButton::Left, cx.listener(close)).on_mouse_down(MouseButton::Right, cx.listener(close)))
                .child(panel.occlude()),
        )
    }

    /// The slim bar: up to two orbs and a +N, the lead's name, how many are downloading, its number.
    fn slim_bar(&mut self, lead: Option<&Entry>, saving: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut run: Vec<Entry> = self.jobs.entries().into_iter().filter(running).collect();
        run.sort_by_key(|e| (Some(e.job.id) != self.queue.lead, e.job.id));
        let mut orbs = div().flex().flex_none();
        for (i, e) in run.iter().take(2).enumerate() {
            let o = self.orb(e, 28.);
            orbs = orbs.child(if i > 0 { o.ml(px(-10.)) } else { o });
        }
        if run.len() > 2 {
            orbs = orbs.child(div().ml(px(-10.)).size(px(28.)).rounded(px(14.)).bg(rgb(0x2a2a2a)).flex().items_center().justify_center().font_family(MONO).text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).child(format!("+{}", run.len() - 2)));
        }
        let title = lead.map(|e| queue::title(&e.job)).unwrap_or_default();
        let live = lead.is_some_and(|e| e.job.live);
        let (n, unit) = match lead {
            Some(e) if e.job.live => (queue::bytes(e.job.bytes), ""),
            Some(e) => (format!("{}", queue::percent(&e.job).unwrap_or(0)), "%"),
            None => (String::new(), ""),
        };
        button("slim", "Back to the top")
            .justify_start()
            .w_full()
            .h(px(44.))
            .rounded(px(16.))
            .px(px(10.))
            .gap(px(10.))
            .bg(rgb(0x1a1a1a))
            .border_1()
            .border_color(rgb(if live { 0x8a3a3c } else { 0x2a2a2a }))
            .child(orbs)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().text_size(px(13.)).line_height(px(17.)).font_weight(FontWeight::SEMIBOLD).child(title))
                    .child(div().text_size(px(10.5)).line_height(px(13.)).text_color(rgb(T3)).child(format!("{saving} downloading"))),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .font_family(MONO)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(if live { 0xff6b6b } else { TEXT }))
                    .child(div().text_size(px(17.)).child(n))
                    .child(div().text_size(px(11.)).text_color(rgb(T3)).mb(px(2.)).child(unit)),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.queue.to_top = Some((-f32::from(this.queue.scroll.offset().y), Instant::now()));
                cx.notify();
            }))
    }
}

/// Long tail progress: dots every 6.5 px round the card's rounded edge, lit up to the progress,
/// the 24 behind the head growing into a comet. `edge` fades it once as it closes; `boost` is the
/// seconds since Do it now, when an amber light runs twice round the edge.
fn paint_rim(b: Bounds<Pixels>, p: f32, edge: f32, boost: Option<f32>, c: u32, window: &mut Window) {
    let pts = rim_points(f32::from(b.size.width), f32::from(b.size.height), R, 1.2, 6.5);
    let n = pts.len();
    let k = ((p.clamp(0., 1.)) * n as f32).floor() as usize;
    let live = p > 0. && p < 1.;
    let (r0, tail, grow, body) = (1.25f32, 24usize, 1.08f32, 0.75f32);
    let dot = |window: &mut Window, i: usize, r: f32, color| {
        let (x, y) = (f32::from(b.origin.x) + pts[i].0, f32::from(b.origin.y) + pts[i].1);
        window.paint_quad(fill(Bounds { origin: point(px(x - r), px(y - r)), size: size(px(r * 2.), px(r * 2.)) }, color).corner_radii(px(r)));
    };
    for i in 0..n {
        if i < k {
            let back = k - 1 - i;
            if live && back < tail {
                let f = 1. - back as f32 / tail as f32;
                dot(window, i, r0 * (1. + f * grow), rgba_a(c, (body + (1. - body) * f) * edge));
            } else {
                dot(window, i, r0, rgba_a(c, if p >= 1. { edge } else { body * edge }));
            }
        } else {
            dot(window, i, r0, rgba_a(0xffffff, 0.19));
        }
    }
    let Some(t) = boost else { return };
    let strength = sm(0., 0.15, t) * (1. - sm(2.1, BOOST_T, t));
    let head = ((t / 1.1).fract() * n as f32) as usize;
    for back in (0..46.min(n)).rev() {
        let f = 1. - back as f32 / 46.;
        let lit = if f > 0.93 { [255., 246., 214.] } else { [255., 203., 61.] };
        dot(window, (head + n - back) % n, r0 * (1. + f * 1.5), rgb3(mix3(lit, [120., 96., 40.], (1. - f) * 0.7), strength));
    }
}

/// Points every `step` px along a rounded rectangle `w`×`h` inset by `o`, from the top-left corner's
/// end, clockwise (the artifact's `rrPath` sampled with `getPointAtLength`).
pub fn rim_points(w: f32, h: f32, r: f32, o: f32, step: f32) -> Vec<(f32, f32)> {
    let (x0, y0, x1, y1) = (o, o, w - o, h - o);
    let r = r.min((y1 - y0) / 2.);
    let arc = std::f32::consts::FRAC_PI_2 * r;
    let (sw, sh) = (x1 - x0 - 2. * r, y1 - y0 - 2. * r);
    let total = 2. * sw + 2. * sh + 4. * arc;
    let n = (total / step).floor().max(1.) as usize;
    let at = |mut d: f32| -> (f32, f32) {
        let corner = |cx: f32, cy: f32, a0: f32, d: f32| {
            let a = a0 + d / r;
            (cx + r * a.cos(), cy + r * a.sin())
        };
        if d < sw {
            return (x0 + r + d, y0);
        }
        d -= sw;
        if d < arc {
            return corner(x1 - r, y0 + r, -std::f32::consts::FRAC_PI_2, d);
        }
        d -= arc;
        if d < sh {
            return (x1, y0 + r + d);
        }
        d -= sh;
        if d < arc {
            return corner(x1 - r, y1 - r, 0., d);
        }
        d -= arc;
        if d < sw {
            return (x1 - r - d, y1);
        }
        d -= sw;
        if d < arc {
            return corner(x0 + r, y1 - r, std::f32::consts::FRAC_PI_2, d);
        }
        d -= arc;
        if d < sh {
            return (x0, y1 - r - d);
        }
        d -= sh;
        corner(x0 + r, y0 + r, std::f32::consts::PI, d)
    };
    (0..n).map(|i| at(i as f32 / n as f32 * total)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use download_engine::Job;

    #[test]
    fn rim_points_go_round_the_card() {
        let pts = rim_points(360., 141., 21., 1.2, 6.5);
        assert!(pts.len() > 130);
        assert!(pts.iter().all(|(x, y)| *x >= 1. && *x <= 359. && *y >= 1. && *y <= 140.));
        assert_eq!(pts[0], (22.2, 1.2), "starts at the end of the top-left corner");
    }

    fn mk(id: u64, state: State, pri: bool) -> Job {
        let mut j: Job = serde_json::from_value(serde_json::json!({
            "id": id, "kind": "download", "url": format!("https://e.com/{id}"), "options": {}, "state": "queued",
            "title": null, "site": "e", "folder": null, "index": null, "parent": null, "created": 0, "updated": 0,
            "progress": null, "bytes": 0, "error": null, "attempts": 0, "formats": [], "output": null, "results": []
        }))
        .unwrap();
        j.state = state;
        j.priority = pri;
        j
    }

    #[test]
    fn rows_that_move_arrive_in_one_group_and_fold_out_of_the_other() {
        let mut m = Jobs::default();
        for j in [mk(1, State::Running, false), mk(2, State::Queued, false), mk(3, State::Queued, false)] {
            m.jobs.insert(j.id, j);
        }
        let mut q = QueueUi::default();
        q.on_feed(&m, Instant::now());
        assert!(q.arrived.is_empty() && q.leaving.is_empty(), "nothing moves on the first load");
        m.jobs.get_mut(&3).unwrap().state = State::Paused;
        m.jobs.insert(4, mk(4, State::Queued, false));
        q.on_feed(&m, Instant::now());
        let mut new: Vec<u64> = q.arrived.keys().copied().collect();
        new.sort();
        assert_eq!(new, vec![3, 4]);
        assert_eq!(q.leaving.iter().map(|(g, i, e, _)| (*g, *i, e.job.id)).collect::<Vec<_>>(), vec![(Group::UpNext, 1, 3)]);
    }

    #[test]
    fn the_lead_stays_put_until_do_it_now() {
        let mut m = Jobs::default();
        for j in [mk(1, State::Running, false), mk(2, State::Running, false)] {
            m.jobs.insert(j.id, j);
        }
        assert_eq!(pick_lead(&m.entries(), None), Some(1), "the one made first leads");
        assert_eq!(pick_lead(&m.entries(), Some(2)), Some(2), "a lead stays put while it runs");
        m.jobs.insert(3, mk(3, State::Running, true));
        assert_eq!(pick_lead(&m.entries(), Some(2)), Some(3), "Do it now takes the lead");
        m.jobs.get_mut(&3).unwrap().state = State::Done;
        assert_eq!(pick_lead(&m.entries(), Some(3)), Some(1));
    }
}
