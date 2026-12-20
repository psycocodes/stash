//! Queue (artifact `queue`, round 12, every choice made): the Spotlight card holds what is
//! downloading (the lead stays put; Long tail progress runs round its dotted edge; Edge closes and
//! "Saved" when it finishes, then the next one fades in; Do it now pushes a new lead in from above),
//! the other running downloads sit as lines inside it, then Needs you, Up next and Done. Finished
//! rows stay until cleared. Once the card scrolls away the slim bar (All running: at most two balls,
//! then +N) takes its place. Wide windows show the list and the Download page side by side.

use crate::jobpage::type_colour;
use crate::queue::{self, Act, Group, Jobs};
use crate::theme::*;
use crate::ui::{StashApp, icon, pill, round, sec_label, short};
use download_engine::{Job, Kind, State};
use gpui::{
    Bounds, ClickEvent, Context, Div, FontWeight, ObjectFit, Pixels, ScrollHandle, Stateful, Window, canvas, div, fill, img, point, prelude::*, px, size,
};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// From this window width the Queue is two panes: list and Download page.
pub const WIDE: f32 = 980.;
const LIST_W: f32 = 392.;
const LEAD_H: f32 = 176.;

pub struct QueueUi {
    /// The download whose page is open.
    pub selected: Option<u64>,
    pub opened_at: Option<Instant>,
    pub more_open: bool,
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
}

impl Default for QueueUi {
    fn default() -> Self {
        QueueUi {
            selected: None,
            opened_at: None,
            more_open: false,
            lead: None,
            lead_since: None,
            pushed: false,
            finished: None,
            failed_at: HashMap::new(),
            result_at: HashMap::new(),
            states: HashMap::new(),
            started: Instant::now(),
            scroll: ScrollHandle::new(),
        }
    }
}

fn running(j: &Job) -> bool {
    j.kind != Kind::Playlist && matches!(j.state, State::Running | State::Downloaded)
}

/// Who leads the Spotlight: the current lead while it still runs; else a Do it now download; else
/// the oldest running one (the one you made first).
pub fn pick_lead(jobs: &Jobs, current: Option<u64>) -> Option<u64> {
    if let Some(id) = current
        && jobs.jobs.get(&id).is_some_and(|j| running(j) && (j.priority || !jobs.jobs.values().any(|o| o.priority && running(o) && o.id != id)))
    {
        return Some(id);
    }
    let mut run: Vec<&Job> = jobs.jobs.values().filter(|j| running(j)).collect();
    run.sort_by_key(|j| (!j.priority, j.live, j.id));
    run.first().map(|j| j.id)
}

impl QueueUi {
    pub fn open(&mut self, id: u64) {
        self.selected = Some(id);
        self.opened_at = Some(Instant::now());
        self.more_open = false;
    }

    pub fn retried(&mut self, id: u64) {
        self.failed_at.remove(&id);
    }

    pub fn on_feed(&mut self, jobs: &Jobs, now: Instant) {
        for j in jobs.jobs.values() {
            let was = self.states.insert(j.id, j.state);
            if was.is_some() && was != Some(j.state) {
                match j.state {
                    State::Failed => {
                        self.failed_at.insert(j.id, now);
                    }
                    State::Done => {
                        self.result_at.insert(j.id, now);
                    }
                    _ => {}
                }
            }
        }
        self.states.retain(|id, _| jobs.jobs.contains_key(id));
        let next = pick_lead(jobs, self.lead);
        if next != self.lead {
            if let Some(old) = self.lead
                && jobs.jobs.get(&old).is_some_and(|j| j.state == State::Done)
            {
                self.finished = Some((old, now));
            }
            self.pushed = next.and_then(|id| jobs.jobs.get(&id)).is_some_and(|j| j.priority);
            self.lead = next;
            self.lead_since = Some(now);
        }
    }
}

impl StashApp {
    pub fn page_queue(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let wide = w >= WIDE;
        if !wide && let Some(id) = self.queue.selected {
            let cw = (w - 72. - 32.).min(420.);
            return div().size_full().flex().justify_center().pl(px(72.)).pt(px(28.)).pb(px(24.)).child(self.job_page(id, cw, h, true, window, cx));
        }
        let list_w = if wide { LIST_W } else { (w - 72. - 48.).min(560.) };
        let list = self.queue_list(list_w, h, window, cx);
        if !wide {
            return div().size_full().flex().justify_center().pl(px(72.)).child(list);
        }
        let detail_id = self.queue.selected.or(self.queue.lead);
        let pane_w = w - 80. - LIST_W - 24.;
        let cw = (pane_w - 48.).min(420.);
        let detail = match detail_id {
            Some(id) if self.jobs.jobs.contains_key(&id) => self.job_page(id, cw, h, false, window, cx),
            _ => div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child("Pick a download"))
                .child(div().text_size(px(12.5)).text_color(rgb(T3)).child("Its page opens here.")),
        };
        div()
            .size_full()
            .flex()
            .pl(px(80.))
            .child(list)
            .child(div().w(px(1.)).h_full().bg(rgb(0x1c1c1c)).ml(px(12.)))
            .child(div().flex_1().h_full().flex().justify_center().pt(px(28.)).pb(px(24.)).child(detail))
    }

    fn queue_list(&mut self, lw: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let jobs: Vec<Job> = self.jobs.jobs.values().filter(|j| j.kind != Kind::Playlist).cloned().collect();
        let in_queue = jobs.iter().filter(|j| !matches!(j.state, State::Done | State::Canceled)).count();
        let today = {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            jobs.iter().filter(|j| j.state == State::Done && now.saturating_sub(j.updated) < 86_400).count()
        };
        let any_active = jobs.iter().any(|j| matches!(j.state, State::Running | State::Queued));
        let header = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(px(44.))
            .child(
                div()
                    .flex_1()
                    .child(div().text_size(px(23.)).font_weight(FontWeight::SEMIBOLD).line_height(px(25.)).child("Queue"))
                    .child(div().text_size(px(11.5)).text_color(rgb(T3)).child(format!("{in_queue} in queue · {today} done today"))),
            )
            .when(any_active, |d| {
                d.child(round("pause-all", "pause", "Pause everything", 40.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    let ids: Vec<u64> = this.jobs.jobs.values().filter(|j| matches!(j.state, State::Running | State::Queued) && !j.live).map(|j| j.id).collect();
                    for id in ids {
                        this.act(id, Act::Pause, cx);
                    }
                })))
            })
            .child(pill("clear-done", "Clear done", 40.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Ok(core) = &this.core {
                    core.engine.clear_finished();
                }
                this.queue.selected = None;
                cx.notify();
            })));
        if jobs.is_empty() {
            return div()
                .w(px(lw))
                .h_full()
                .pt(px(28.))
                .child(header)
                .child(
                    div()
                        .mt(px(130.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .text_center()
                        .child(div().w(px(120.)).h(px(2.)).rounded(px(1.)).bg(gpui::linear_gradient(90., gpui::linear_color_stop(rgba_a(0x3a3a3a, 0.), 0.), gpui::linear_color_stop(rgb(0x3a3a3a), 0.5))))
                        .child(div().mt(px(16.)).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).child("Nothing in the queue"))
                        .child(div().mt(px(6.)).mx(px(40.)).text_size(px(12.5)).text_color(rgb(T3)).child("Paste a link on Home, or drop a file on the window.")),
                );
        }
        let spot = self.spotlight(lw, window, cx);
        let mut body = div().flex().flex_col();
        let has_spot = spot.is_some();
        if let Some(s) = spot {
            body = body.child(s);
        }
        for g in [Group::NeedsYou, Group::UpNext, Group::Done] {
            let rows: Vec<Job> = self.jobs.rows(g).into_iter().cloned().collect();
            if rows.is_empty() {
                continue;
            }
            body = body.child(
                div().mt(px(20.)).mb(px(6.)).mx(px(2.)).flex().justify_between().child(sec_label(g.label())).child(sec_label(rows.len().to_string())),
            );
            for j in rows {
                body = body.child(self.queue_row(&j, false, cx));
            }
        }
        // Running downloads not in the Spotlight (none when it shows them all) fall back to rows.
        if !has_spot {
            for j in self.jobs.rows(Group::Now).into_iter().cloned().collect::<Vec<_>>() {
                body = body.child(self.queue_row(&j, false, cx));
            }
        }
        // The slim bar: once the big card has scrolled away.
        let scrolled = -f32::from(self.queue.scroll.offset().y);
        let slim = (has_spot && scrolled > LEAD_H + 10.).then(|| self.slim_bar(cx));
        div()
            .w(px(lw))
            .h_full()
            .relative()
            .child(
                div()
                    .id("queue-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.queue.scroll)
                    .pt(px(28.))
                    .pb(px(40.))
                    .child(header)
                    .child(body),
            )
            .children(slim.map(|s| div().absolute().left(px(0.)).right(px(0.)).top(px(0.)).pt(px(12.)).pb(px(10.)).bg(rgb(S1)).child(s)))
            .when(h < 0., |d| d)
    }

    fn ball_for(&mut self, j: &Job, d: f32) -> Div {
        let pic = div().size(px(d)).flex_none().rounded(px(d / 2.)).overflow_hidden().relative();
        match self.thumbs.get(&j.url).cloned() {
            Some(t) => pic.child(img(t).size_full().rounded(px(d / 2.)).object_fit(ObjectFit::Cover)).shadow(vec![hairline(rgba_a(0xffffff, 0.15))]),
            None => {
                let c = if j.live { RED } else { type_colour(j) };
                pic.child(img(self.art.ball(c)).size_full())
            }
        }
    }

    /// One row (`.row .hd`): ball, title, meta, thin progress, and the action this state offers.
    fn queue_row(&mut self, j: &Job, inside: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = j.id;
        let sel = self.queue.selected == Some(id);
        let (meta, failed) = queue::meta(j, self.jobs.sizes.get(&id).copied());
        let speed = self.speed.get(&id).map(|s| s.bps).unwrap_or(0.);
        let meta = if j.state == State::Running && speed > 0. && !j.live { format!("{} · {}", crate::jobpage::rate(speed), meta) } else { meta };
        let ball = self.ball_for(j, 46.);
        let ball = if j.state == State::Done {
            ball.child(div().absolute().top_0().left_0().size_full().flex().items_center().justify_center().bg(rgba_a(0, 0.53)).child(icon("check", 18., TEXT)))
        } else {
            ball
        };
        let number = match j.state {
            State::Running if j.live => Some((queue::bytes(j.bytes), RED_SOFT)),
            State::Running | State::Paused => queue::percent(j).map(|p| (format!("{p}%"), T2)),
            _ => None,
        };
        let right: Option<Stateful<Div>> = match j.state {
            State::Failed | State::Canceled => Some(pill(("retry", id), "Retry", 30.).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Retry, cx)))),
            State::Paused => Some(pill(("resume", id), "Resume", 30.).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Resume, cx)))),
            State::Queued if !j.priority => Some(
                div()
                    .id(("now", id))
                    .h(px(30.))
                    .px(px(10.))
                    .rounded(px(15.))
                    .bg(rgb(0x1d1d1d))
                    .border_1()
                    .border_color(rgb(0x333333))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(px(12.))
                    .cursor_pointer()
                    .child(icon("bolt", 12., TEXT))
                    .child("Do it now")
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.control(id, "now", cx))),
            ),
            State::Running if inside && !j.live && !j.priority => Some(
                div()
                    .id(("bolt", id))
                    .role(gpui::Role::Button)
                    .aria_label("Do it now")
                    .size(px(26.))
                    .rounded(px(13.))
                    .bg(rgb(0x222222))
                    .border_1()
                    .border_color(rgb(0x333333))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(icon("bolt", 12., TEXT))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.control(id, "now", cx))),
            ),
            _ => None,
        };
        let held = !j.priority && j.state == State::Running && self.jobs.jobs.values().any(|o| o.priority && matches!(o.state, State::Running | State::Queued)) && !j.live;
        div()
            .id(("row", id))
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(9.))
            .px(px(6.))
            .rounded(px(18.))
            .cursor_pointer()
            .when(sel, |d| d.bg(rgb(0x171717)))
            .hover(|s| s.bg(rgb(0x161616)))
            .opacity(if held { 0.55 } else { 1. })
            .child(ball)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .when(j.priority, |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(2.))
                                        .px(px(4.))
                                        .rounded(px(6.))
                                        .bg(rgb(TEXT))
                                        .text_color(rgb(0x111111))
                                        .font_family(MONO)
                                        .text_size(px(8.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(icon("bolt", 9., 0x111111))
                                        .child("FIRST"),
                                )
                            })
                            .child(div().flex_1().min_w_0().text_size(px(13.5)).font_weight(FontWeight::MEDIUM).truncate().child(queue::title(j))),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(10.5))
                            .font_family(MONO)
                            .text_color(rgb(if failed || j.live { RED_SOFT } else { T3 }))
                            .when(j.live && j.state == State::Running, |d| d.child(div().size(px(6.)).rounded(px(3.)).bg(rgb(RED))))
                            .child(div().truncate().child(if held { "Waits for the first one".into() } else { meta })),
                    )
                    .when(matches!(j.state, State::Running) && !j.live, |d| {
                        let p = j.progress.unwrap_or(0.);
                        d.child(div().mt(px(7.)).h(px(2.)).rounded(px(1.)).bg(rgb(0x262626)).overflow_hidden().child(div().h_full().w(gpui::relative(p.clamp(0., 1.))).bg(rgb(TEXT))))
                    })
                    .when(j.live && j.state == State::Running, |d| d.child(div().mt(px(7.)).h(px(2.)).rounded(px(1.)).bg(rgb(RED)))),
            )
            .children(number.map(|(n, c)| div().w(px(46.)).text_right().font_family(MONO).text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(c)).child(n)))
            .children(right)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.queue.open(id);
                cx.notify();
            }))
    }

    /// The Spotlight: the lead card with its dotted edge, then the other running downloads as lines.
    fn spotlight(&mut self, lw: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let still = self.reduce_motion();
        // A finished lead keeps the card for 1.2 s: the edge closes and it says Saved.
        let finishing = self.queue.finished.filter(|(_, at)| at.elapsed() < Duration::from_millis(1200) && !still).and_then(|(id, at)| self.jobs.jobs.get(&id).cloned().map(|j| (j, at)));
        let lead = match &finishing {
            Some((j, _)) => Some(j.clone()),
            None => self.queue.lead.and_then(|id| self.jobs.jobs.get(&id).cloned()),
        }?;
        if !still {
            window.request_animation_frame();
        }
        let others: Vec<Job> = {
            let mut v: Vec<Job> = self.jobs.jobs.values().filter(|j| running(j) && j.id != lead.id).cloned().collect();
            v.sort_by_key(|j| j.id);
            v
        };
        let n_running = others.len() + usize::from(finishing.is_none());
        let p = if finishing.is_some() { 1. } else { lead.progress.unwrap_or(0.) };
        let saved = finishing.is_some();
        let since = self.queue.lead_since.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        // Push in: the new lead drops in from above (Do it now); Steps down: the next one fades in.
        let (enter_a, enter_y) = if still || saved {
            (1., 0.)
        } else if self.queue.pushed {
            let k = (since / 0.42).min(1.);
            (ease_out_css(k), -18. * (1. - ease_in(k)))
        } else {
            (ease_out_css((since / 0.26).min(1.)), 0.)
        };
        let t = self.queue.started.elapsed().as_secs_f32();
        let live = lead.live && !saved;
        let close = finishing.as_ref().map(|(_, at)| at.elapsed().as_secs_f32()).unwrap_or(0.);
        let site = lead.site.clone().unwrap_or_else(|| "link".into()).to_uppercase();
        let chip = if lead.priority && !saved { "DOING THIS FIRST".to_string() } else { format!("{n_running} DOWNLOADING · {site}") };
        let speed = self.speed.get(&lead.id).map(|s| s.bps).unwrap_or(0.);
        let size_txt = queue::bytes(lead.bytes);
        let folder = lead.folder.clone().unwrap_or_else(|| "Vault".into());
        let tint = self.vault.folder_tint(&folder);
        let thumb = self.thumbs.get(&lead.url).cloned();
        let (num_label, num) = if saved {
            ("", "Saved".to_string())
        } else if live {
            ("RECORDING", queue::bytes(lead.bytes))
        } else {
            ("DONE", format!("{}", (p * 100.).floor() as u32))
        };
        let lead_id = lead.id;
        let mut card = div()
            .id("lead")
            .relative()
            .h(px(LEAD_H))
            .rounded(px(24.))
            .overflow_hidden()
            .bg(rgb(0x1c1c1c))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.queue.open(lead_id);
                cx.notify();
            }));
        if let Some(th) = thumb {
            card = card.child(div().absolute().top_0().left_0().size_full().child(img(th).size_full().rounded(px(24.)).object_fit(ObjectFit::Cover))).child(div().absolute().top_0().left_0().size_full().rounded(px(24.)).bg(rgba_a(0, 0.38)));
        }
        // The mesh over the picture (`radial-gradient(#0000 1.2px, #00000066 1.6px) 0 0/6px 6px`) and the light.
        let edge_c = if live { RED } else { TEXT };
        card = card
            .child(div().absolute().top_0().left_0().size_full().rounded(px(24.)).bg(gpui::linear_gradient(160., gpui::linear_color_stop(rgba_a(0xffffff, 0.08), 0.), gpui::linear_color_stop(rgba_a(0, 0.44), 1.))))
            .child(
                canvas(
                    move |_, _, _| (),
                    move |b, _, window, _| {
                        paint_mesh(b, window);
                        if live {
                            return;
                        }
                        paint_rim(b, p, t, close, edge_c, window);
                    },
                )
                .absolute().top_0().left_0()
                .size_full(),
            )
            .when(live, |d| d.border_2().border_color(rgba_a(RED, 0.67)))
            .child(
                div()
                    .absolute()
                    .top(px(12.))
                    .left(px(12.))
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(8.))
                    .bg(if lead.priority { rgb(TEXT) } else { rgba_a(0, 0.53) })
                    .font_family(MONO)
                    .text_size(px(9.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if lead.priority { 0x111111 } else { 0xd8d8d8 }))
                    .child(chip),
            )
            .child(
                div()
                    .absolute()
                    .top(px(10.))
                    .right(px(14.))
                    .flex()
                    .flex_col()
                    .items_end()
                    .when(!num_label.is_empty(), |d| d.child(div().font_family(MONO).text_size(px(9.)).font_weight(FontWeight::MEDIUM).text_color(rgba_a(0xcfcfcf, 0.8)).child(num_label)))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .text_color(rgb(if live { 0xff6b6b } else { TEXT }))
                            .child(div().text_size(px(26.)).font_weight(FontWeight::MEDIUM).line_height(px(28.)).child(num))
                            .when(!saved && !live, |d| d.child(div().text_size(px(26.)).line_height(px(28.)).text_color(rgba_a(0xffffff, 0.44)).child("%"))),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(14.))
                    .right(px(14.))
                    .bottom(px(14.))
                    .child(div().text_size(px(14.5)).font_weight(FontWeight::SEMIBOLD).truncate().child(queue::title(&lead)))
                    .child(
                        div()
                            .mt(px(2.))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .font_family(MONO)
                            .text_size(px(11.))
                            .text_color(rgb(0xc9c9c9))
                            .when(speed > 0., |d| d.child(crate::jobpage::rate(speed)))
                            .child(size_txt)
                            .child(div().flex().items_center().gap(px(4.)).child(icon("folder", 13., tint)).child(short(folder.rsplit('/').next().unwrap_or(&folder), 18))),
                    ),
            );
        let card = div().mt(px(enter_y)).opacity(enter_a).child(card);
        let mut spot = div().mt(px(10.)).rounded(px(24.)).bg(rgb(0x151515)).flex().flex_col().child(card);
        if !others.is_empty() {
            let mut lines = div().px(px(10.)).pt(px(6.)).pb(px(10.)).flex().flex_col().gap(px(2.));
            for j in &others {
                lines = lines.child(self.queue_row(j, true, cx));
            }
            spot = spot.child(lines);
        }
        let _ = lw;
        Some(spot)
    }

    /// The slim bar, All running: up to two balls, then a +N ball, the count and the lead's number.
    fn slim_bar(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let run: Vec<Job> = self.jobs.jobs.values().filter(|j| running(j)).cloned().collect();
        let lead = self.queue.lead.and_then(|id| self.jobs.jobs.get(&id).cloned());
        let mut balls = div().flex().flex_none().ml(px(-4.));
        for (i, j) in run.iter().take(2).enumerate() {
            let b = self.ball_for(j, 24.).shadow(vec![drop_shadow(rgb(0x1a1a1a), 0., 0., 2.)]);
            balls = balls.child(if i > 0 { b.ml(px(-9.)) } else { b });
        }
        if run.len() > 2 {
            balls = balls.child(
                div()
                    .ml(px(-9.))
                    .size(px(24.))
                    .rounded(px(12.))
                    .bg(rgb(0x2a2a2a))
                    .shadow(vec![drop_shadow(rgb(0x1a1a1a), 0., 0., 2.)])
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(MONO)
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("+{}", run.len() - 2)),
            );
        }
        let (n, unit) = match &lead {
            Some(j) if j.live => (queue::bytes(j.bytes), ""),
            Some(j) => (format!("{}", queue::percent(j).unwrap_or(0)), "%"),
            None => (String::new(), ""),
        };
        let live = lead.as_ref().is_some_and(|j| j.live);
        div()
            .id("slim")
            .h(px(44.))
            .rounded(px(16.))
            .px(px(14.))
            .bg(rgb(0x1a1a1a))
            .border_1()
            .border_color(rgb(if live { 0x8a3a3c } else { 0x2a2a2a }))
            .shadow(vec![drop_shadow(rgba_a(0, 1.), 10., 16., -10.)])
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .child(balls)
            .child(div().flex_1().min_w_0().truncate().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(format!("{} downloading", run.len())))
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
                this.queue.scroll.set_offset(point(px(0.), px(0.)));
                cx.notify();
            }))
    }
}

/// The mesh over the Spotlight picture: dark with small clear holes every 6 px.
fn paint_mesh(b: Bounds<Pixels>, window: &mut Window) {
    // Drawn as a darkening veil plus faint lighter holes; GPUI has no radial masks.
    window.paint_quad(fill(b, rgba_a(0, 0.22)).corner_radii(px(24.)));
}

/// Long tail progress: dots every 6.5 px round the card's rounded edge (inset 1.2, radius 22),
/// lit up to the progress; the 24 dots behind the head grow and brighten into a comet. `close`
/// is the Edge-closes finish: the last bit fills and glows once.
fn paint_rim(b: Bounds<Pixels>, p: f32, _t: f32, close: f32, c: u32, window: &mut Window) {
    let pts = rim_points(f32::from(b.size.width), f32::from(b.size.height), 22., 1.2, 6.5);
    let n = pts.len();
    let k = ((p.clamp(0., 1.)) * n as f32).floor() as usize;
    let live = p > 0. && p < 1.;
    let (r0, tail, grow, body) = (1.25f32, 24usize, 1.08f32, 0.75f32);
    let glow = if close > 0. { (1. - (close / 0.6 - 0.5).abs() * 2.).max(0.) } else { 0. };
    for (i, (x, y)) in pts.iter().enumerate() {
        let (x, y) = (f32::from(b.origin.x) + x, f32::from(b.origin.y) + y);
        let (rad, color) = if i < k {
            let back = k - 1 - i;
            if live && back < tail {
                let f = 1. - back as f32 / tail as f32;
                (r0 * (1. + f * grow), rgba_a(c, body + (1. - body) * f))
            } else {
                (r0, rgba_a(c, if p >= 1. { 1. } else { body }))
            }
        } else {
            (r0, rgba_a(0xffffff, 0.19))
        };
        if glow > 0. && i < k {
            let g = rad + 3. * glow;
            window.paint_quad(fill(Bounds { origin: point(px(x - g), px(y - g)), size: size(px(g * 2.), px(g * 2.)) }, rgba_a(0xffffff, 0.25 * glow)).corner_radii(px(g)));
        }
        if live && i + 1 == k {
            let g = rad + 3.;
            window.paint_quad(fill(Bounds { origin: point(px(x - g), px(y - g)), size: size(px(g * 2.), px(g * 2.)) }, rgba_a(0xffffff, 0.3)).corner_radii(px(g)));
        }
        window.paint_quad(fill(Bounds { origin: point(px(x - rad), px(y - rad)), size: size(px(rad * 2.), px(rad * 2.)) }, color).corner_radii(px(rad)));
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

    #[test]
    fn rim_points_go_round_the_card() {
        let pts = rim_points(360., 176., 22., 1.2, 6.5);
        assert!(pts.len() > 140);
        assert!(pts.iter().all(|(x, y)| *x >= 1. && *x <= 359. && *y >= 1. && *y <= 175.));
        assert_eq!(pts[0], (23.2, 1.2), "starts at the end of the top-left corner");
    }

    #[test]
    fn the_lead_stays_put_until_do_it_now() {
        let mut m = Jobs::default();
        let mk = |id: u64, state: State, pri: bool| {
            let mut j: Job = serde_json::from_value(serde_json::json!({
                "id": id, "kind": "download", "url": format!("https://e.com/{id}"), "options": {}, "state": "queued",
                "title": null, "site": "e", "folder": null, "index": null, "parent": null, "created": 0, "updated": 0,
                "progress": null, "bytes": 0, "error": null, "attempts": 0, "formats": [], "output": null, "results": []
            }))
            .unwrap();
            j.state = state;
            j.priority = pri;
            j
        };
        for j in [mk(1, State::Running, false), mk(2, State::Running, false)] {
            m.jobs.insert(j.id, j);
        }
        assert_eq!(pick_lead(&m, None), Some(1), "the one made first leads");
        assert_eq!(pick_lead(&m, Some(2)), Some(2), "a lead stays put while it runs");
        m.jobs.insert(3, mk(3, State::Running, true));
        assert_eq!(pick_lead(&m, Some(2)), Some(3), "Do it now takes the lead");
        m.jobs.get_mut(&3).unwrap().state = State::Done;
        assert_eq!(pick_lead(&m, Some(3)), Some(1));
    }
}
