//! The Download page: what one download is doing, in one column in the middle. While it runs: the
//! dot ring round its marble, the big number, the stages, the outlined speed / time left / size
//! strip, where it saves, its link, and two buttons. A playlist has a dot per item and its items
//! listed; a live recording has a clock ring. When it is saved: the notched ticket over still dots
//! that fade out at the edges of the page. Values: docs/BUILD-REQUIREMENTS.md "Finding results,
//! Download page" and A8, docs/UX-GUIDE.md sections 1, 2 and 7.

use crate::home::host_of;
use crate::queue::{self, Act, Entry, trouble};
use crate::theme::*;
use crate::ui::{Tap, StashApp, icon, round};
use crate::vault_ui;
use stash_engine::{ErrorCode, Job, Mode, Stage, State};
use gpui::{Bounds, ClickEvent, Context, Corners, Div, FontWeight, RenderImage, Stateful, Window, canvas, div, fill, img, linear_color_stop, linear_gradient, point, prelude::*, px, size};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A download that finishes on screen settles this long, then fades before the ticket comes up.
const SETTLE: f32 = 1.;
const FADE: f32 = 0.2;
const SPIN: f32 = 0.7;
const TURNS: u32 = 36;
/// "Cancel? Click again" stays this long.
const ASK: Duration = Duration::from_secs(3);

/// Bytes per second from how fast a job's size grows.
#[derive(Default)]
pub struct Speed {
    last: Option<(u64, Instant)>,
    pub bps: f64,
}

impl Speed {
    pub fn sample(&mut self, state: State, bytes: u64, now: Instant) {
        if state != State::Running {
            self.last = None;
            self.bps = 0.;
            return;
        }
        match self.last {
            Some((b, t)) if bytes >= b => {
                let dt = now.duration_since(t).as_secs_f64();
                if dt >= 0.4 {
                    let v = (bytes - b) as f64 / dt;
                    self.bps = if self.bps == 0. { v } else { 0.6 * self.bps + 0.4 * v };
                    self.last = Some((bytes, now));
                }
            }
            _ => self.last = Some((bytes, now)),
        }
    }
}

/// The steps a download goes through: sound alone has no picture, and one file has nothing to join.
pub fn steps(j: &Job) -> &'static [(&'static str, Stage)] {
    use Stage::{Audio, Details, Joining, Saving, Video};
    if j.options.mode == Mode::Audio {
        &[("Details", Details), ("Sound", Audio), ("Saving", Saving)]
    } else if j.formats.len() == 1 {
        &[("Details", Details), ("Picture", Video), ("Saving", Saving)]
    } else {
        &[("Details", Details), ("Picture", Video), ("Sound", Audio), ("Joining", Joining), ("Saving", Saving)]
    }
}

/// The engine's stage. A stopped job has none, so it is guessed from how far it got.
pub fn stage(j: &Job) -> Stage {
    let started = if j.options.mode == Mode::Audio { Stage::Audio } else { Stage::Video };
    j.stage.unwrap_or(match j.progress {
        _ if j.state == State::Downloaded => Stage::Joining,
        Some(p) if p >= 0.72 => Stage::Audio,
        Some(p) if p >= 0.04 => started,
        _ if j.bytes > 0 => started,
        _ => Stage::Details,
    })
}

/// Which of `steps` is current; past the last one once saved.
pub fn step(j: &Job) -> usize {
    let all = steps(j);
    if j.state == State::Done {
        return all.len();
    }
    all.iter().position(|s| s.1 >= stage(j)).unwrap_or(all.len() - 1)
}

pub fn caption(j: &Job, folder: &str) -> String {
    let percent = queue::percent(j).unwrap_or(0);
    match j.state {
        State::Queued if j.error_code == Some(ErrorCode::BotCheck) => queue::PUT_OFF.into(),
        State::Queued => "Waiting for its turn".into(),
        State::Paused => format!("Paused at {percent}%"),
        State::Failed if j.bytes > 0 => format!("Stopped, kept {}", queue::bytes(j.bytes)),
        State::Failed | State::Canceled => "Stopped".into(),
        State::Done => format!("Saved to {folder}"),
        State::Running | State::Downloaded => match stage(j) {
            Stage::Details => "Reading the page",
            Stage::Video => "Getting the picture",
            Stage::Audio => "Getting the sound",
            Stage::Joining => "Joining picture and sound",
            Stage::Saving => "Saving",
        }
        .into(),
    }
}

pub fn fmt_left(secs: f64) -> String {
    let s = secs.round() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub fn rate(bps: f64) -> String {
    if bps <= 0. { "—".into() } else { format!("{}/s", queue::bytes(bps as u64)) }
}

/// "93/212 MB": what is there, in the total's unit, so the strip has room for it.
fn of_total(done: u64, total: u64) -> String {
    let all = queue::bytes(total);
    let unit = match all.split_once(' ') {
        Some((_, "KB")) => (1e3, 0),
        Some((_, "MB")) => (1e6, 0),
        Some((_, "GB")) => (1e9, 1),
        _ => (1., 0),
    };
    format!("{:.*}/{all}", unit.1, done as f64 / unit.0)
}

/// Type colour of a job, from its file extension (video when unknown).
pub fn type_colour(j: &Job) -> u32 {
    let ext = j.output.as_ref().map(|o| o.ext.as_str()).unwrap_or(if j.options.mode == Mode::Audio { "m4a" } else { "mp4" });
    vault_ui::type_of(ext).1
}

/// Short windows shrink the ring, the picture and the gaps first, so the buttons stay in view.
struct Fit {
    gap: f32,
    ring: f32,
    big: f32,
    pad: f32,
    button: f32,
    ticket: f32,
}

fn fit(h: f32) -> Fit {
    match h {
        ..=600. => Fit { gap: 0.5, ring: 0.7, big: 36., pad: 9., button: 42., ticket: 0.78 },
        ..=700. => Fit { gap: 0.62, ring: 0.9, big: 46., pad: 14., button: 48., ticket: 0.9 },
        _ => Fit { gap: 0.85, ring: 1., big: 46., pad: 14., button: 48., ticket: 1. },
    }
}

/// What the ring draws. Sizes are for its 220 px box.
enum Ring {
    /// 48 dots lit up to the progress, in a field that ripples while data comes in.
    Ripple { p: f32, bps: f64, running: bool, failed: bool },
    /// A live recording: 60 ticks, one a second.
    Clock { secs: f32 },
    /// A playlist: a dot for each item outside, the whole of it inside.
    Items { p: f32, states: Vec<State>, running: bool },
}

#[derive(Clone, Copy)]
enum Button {
    Main,
    Plain,
    Danger,
    /// Pressed once, waiting for the second press.
    Ask,
}

fn button(id: &'static str, label: impl Into<gpui::SharedString>, kind: Button, h: f32) -> Stateful<Div> {
    let label = label.into();
    let (bg, fg) = match kind {
        Button::Main => (TEXT, 0x111111),
        Button::Plain => (0x1e1e1e, TEXT),
        Button::Danger => (0x1e1e1e, RED_SOFT),
        Button::Ask => (0x3a1d1d, 0xffb3ab),
    };
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label.clone())
        .tab_index(0)
        .flex_1()
        .h(px(h))
        .rounded(px(h / 2.))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(14.5))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .focus_visible(|s| s.border_2().border_color(rgb(ACCENT)))
        .child(label)
}

/// "Saved at 06:40", "Saved yesterday at 06:40" or "Saved Dec 18 at 06:40", in the system's time zone.
fn when_saved(unix: u64) -> String {
    let tz = jiff::tz::TimeZone::system();
    let Ok(t) = jiff::Timestamp::from_second(unix as i64) else { return "Saved".into() };
    let z = t.to_zoned(tz.clone());
    let today = jiff::Zoned::now().with_time_zone(tz).date();
    let at = z.strftime("%H:%M");
    match (today - z.date()).get_days() {
        0 => format!("Saved at {at}"),
        1 => format!("Saved yesterday at {at}"),
        _ => format!("Saved {} at {at}", z.strftime("%b %-d")),
    }
}

impl StashApp {
    /// The page for job `id` in an area `area` wide on a window `h` high; `split` when the list is
    /// beside it, which drops the back button.
    pub fn job_page(&mut self, id: u64, area: f32, h: f32, split: bool, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(e) = self.jobs.entry(id) else {
            return div().size_full().flex().items_center().justify_center().text_color(rgb(T3)).child("This download is no longer in the Queue.");
        };
        let still = self.reduce_motion();
        let fit = fit(h);
        let cw = (area - if split { 40. } else { 48. }).min(410.);
        let since = self.queue.result_at.get(&id).map_or(9., |t| t.elapsed().as_secs_f32());
        let ticket = e.job.state == State::Done && (still || since >= SETTLE + FADE);
        let settling = e.job.state == State::Done && !ticket;
        // Only the narrow window's page slides in: 28 px from the right with a fade, 340 ms.
        let opened = self.queue.opened_at.map_or(9., |t| t.elapsed().as_secs_f32());
        let (mut alpha, mut x) = (1., 0.);
        if !still && !split && opened < 0.34 {
            window.request_animation_frame();
            (alpha, x) = (ease_out_css(opened / 0.34), 28. * (1. - ease_in(opened / 0.34)));
        }
        let body = if ticket {
            self.result(&e, cw, &fit, split, (since - SETTLE - FADE).min(opened), window, cx)
        } else {
            if settling {
                window.request_animation_frame();
                alpha *= 1. - leave(prog(since, SETTLE, FADE));
            }
            // A failure gives one small shake.
            let failed = self.queue.failed_at.get(&id).map(|t| t.elapsed().as_secs_f32()).filter(|&t| t < 0.36 && !still);
            if let Some(t) = failed {
                window.request_animation_frame();
                let keys = [0., -7., 6., -3., 0.];
                let k = t / 0.36 * 4.;
                let i = (k as usize).min(3);
                x += lerp(keys[i], keys[i + 1], ease_out_css(k - i as f32));
            }
            self.working(&e, &fit, settling.then_some(since), window, cx)
        };
        let column = div().flex_none().w(px(cw)).my_auto().relative().left(px(x)).opacity(alpha).child(body);
        div()
            .size_full()
            .relative()
            .when(ticket, |d| d.child(canvas(|_, _, _| (), |b, _, window, _| paint_still_dots(b, window)).absolute().top_0().left_0().size_full()))
            .child(div().id(("job-scroll", id)).size_full().overflow_y_scroll().flex().flex_col().items_center().py(px(if h <= 700. { 14. } else { 24. })).child(column))
            .when(!split, |d| {
                d.child(round("jp-back", "back", "Back to the Queue", 38.).absolute().left(px(20.)).top(px(22.)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.queue.selected = None;
                    this.queue.back_at = Some(Instant::now());
                    cx.notify();
                })))
            })
    }

    /// The marble in the middle of the ring. A tap spins a picture once, or changes a plain
    /// marble's colour; nothing else on the page answers it.
    fn marble(&mut self, j: &Job, d: f32, veil: f32, gray: bool, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = j.id;
        let spinning = self.queue.spin.filter(|s| s.0 == id).map(|s| s.1.elapsed().as_secs_f32());
        let turning = spinning.filter(|&t| t < SPIN);
        let picture: Option<(Arc<RenderImage>, usize)> = self.thumbs.get(&j.url).cloned().and_then(|image| {
            if spinning.is_some() && turning.is_none() {
                self.queue.spin = None;
                self.art.stop_marble(&j.url, TURNS);
            }
            match turning {
                Some(at) => {
                    window.request_animation_frame();
                    let ix = (ease_in_out(at / SPIN) * TURNS as f32).round() as usize % TURNS as usize;
                    self.art.marble(&j.url, &image, TURNS).map(|m| (m, ix))
                }
                None => self.art.marble(&j.url, &image, 1).map(|m| (m, 0)),
            }
        });
        let base = div().id("jp-marble").size(px(d)).rounded(px(d / 2.)).relative().cursor_pointer();
        let url = j.url.clone();
        let base = match picture {
            Some((image, ix)) => base.child(
                canvas(|_, _, _| (), move |b, _, window, _| {
                    let _ = window.paint_image(b, b, Corners::all(b.size.width / 2.), image, ix, gray);
                })
                .size_full(),
            ),
            None => {
                let palette = [TYPE_VIDEO, TYPE_AUDIO, TYPE_PHOTO, TYPE_GIF, TYPE_PLAYLIST];
                let c = match self.queue.tint.get(&id) {
                    Some(n) => palette[n % palette.len()],
                    None => type_colour(j),
                };
                base.child(img(self.art.ball(if gray { 0x8a8a8a } else { c })).size_full())
            }
        };
        base.when(veil > 0., |b| b.child(div().absolute().top_0().left_0().size_full().rounded(px(d / 2.)).bg(rgba_a(0, veil)))).on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if !this.thumbs.contains_key(&url) {
                *this.queue.tint.entry(id).or_default() += 1;
            } else if !this.reduce_motion() {
                this.queue.spin = Some((id, Instant::now()));
            }
            cx.notify();
        }))
    }

    /// The page while the download is not yet a ticket.
    fn working(&mut self, e: &Entry, fit: &Fit, settling: Option<f32>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let j = e.job.clone();
        let id = j.id;
        let still = self.reduce_motion();
        let failed = matches!(j.state, State::Failed | State::Canceled);
        let live = j.live && !failed && settling.is_none();
        let running = j.state == State::Running && !still;
        let speed = self.speed_of(id);
        let p = if settling.is_some() { 1. } else { j.progress.unwrap_or(0.).clamp(0., 1.) };
        let base = self.out_dir().map(|d| crate::home::base_name(&d)).unwrap_or_default();
        let folder = queue::folder_name(&j, base.rsplit('/').next().unwrap_or(&base)).to_string();
        let total = j.progress.filter(|p| *p > 0.01).map(|p| (j.bytes as f64 / p as f64) as u64);
        let left = match (total, speed > 0.) {
            (Some(t), true) => fmt_left(t.saturating_sub(j.bytes) as f64 / speed),
            _ => "—".into(),
        };
        let elapsed = jiff::Timestamp::now().as_second().max(0) as u64;
        // shortcut: the engine keeps no start time for a recording, so this counts from when it was queued.
        let elapsed = elapsed.saturating_sub(j.created);

        let sub = match e.items {
            Some(i) => format!("{}, playlist, {} items", host_of(&j.url), i.total),
            None => {
                let quality = if j.options.mode == Mode::Audio { Some("Audio".into()) } else { j.options.max_height.map(|h| format!("{h}p")) };
                let parts = [Some(host_of(&j.url)), if j.live { Some("live".into()) } else { quality }, total.filter(|_| !j.live).map(queue::bytes)];
                parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
            }
        };
        let title = div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .child(div().w_full().line_clamp(2).text_size(px(24.)).line_height(px(29.)).font_weight(FontWeight::SEMIBOLD).child(queue::title(&j)))
            .child(div().mt(px(6.)).font_family(MONO).text_size(px(13.)).text_color(rgb(T2)).child(sub));

        let ring = match e.items {
            Some(_) => {
                let mut items: Vec<&Job> = self.jobs.items(id).filter(|k| k.state != State::Canceled).collect();
                items.sort_by_key(|k| k.index);
                Ring::Items { p, states: items.iter().map(|k| k.state).collect(), running }
            }
            None if live => Ring::Clock { secs: elapsed as f32 },
            None => Ring::Ripple { p, bps: speed, running, failed },
        };
        if running || (e.items.is_some_and(|i| i.running > 0) && !still) {
            window.request_animation_frame();
        }
        let t = if still { 0. } else { self.queue.started.elapsed().as_secs_f32() };
        let z = fit.ring;
        // Settling: the ring dims and the marble darkens under a check.
        let dim = settling.map_or(1., |s| 1. - 0.72 * ease_out_css(prog(s, 0., 0.42)));
        let veil = match j.state {
            _ if settling.is_some() => 0.55 * prog(settling.unwrap_or(0.), 0., 0.38),
            State::Paused => 0.45,
            State::Failed | State::Canceled => 0.4,
            _ => 0.,
        };
        let marble = self.marble(&j, 96. * z, veil, failed, window, cx);
        let check = settling.map(|s| div().absolute().top_0().left_0().size_full().flex().items_center().justify_center().opacity(prog(s, 0.2, 0.32)).child(icon("check", 34. * z, TEXT)));
        let ring = div()
            .relative()
            .mx_auto()
            .mt(px(20. * fit.gap))
            .mb(px(8. * fit.gap))
            .size(px(220. * z))
            .child(canvas(|_, _, _| (), move |b, _, window, _| paint_ring(b, &ring, t, window)).absolute().top_0().left_0().size_full().opacity(dim))
            .child(div().absolute().left(px(62. * z)).top(px(62. * z)).size(px(96. * z)).child(marble).children(check));

        // Retry: the number glows back from red.
        let glow = self.queue.retried_at.get(&id).map(|t| t.elapsed().as_secs_f32()).filter(|&t| t < 0.65 && !still);
        if glow.is_some() {
            window.request_animation_frame();
        }
        let number_c = match glow {
            _ if failed => rgb(RED_SOFT),
            Some(t) => rgb3(mix3(hex3(RED), hex3(TEXT), ease_out_css(t / 0.65)), 1.),
            None => rgb(TEXT),
        };
        let (num, unit) = match e.items {
            Some(i) => (i.saved.to_string(), format!("/{}", i.total)),
            None if live => (fmt_left(elapsed as f64), String::new()),
            None => (format!("{}", (p * 100.).floor() as u32), "%".into()),
        };
        let words = match e.items {
            Some(i) if j.state == State::Failed => format!("{} of {} saved", i.saved, i.total),
            Some(i) if j.state == State::Running || j.state == State::Downloaded => {
                format!("{} downloading{}", i.running, if i.failed > 0 { format!(", {} failed", i.failed) } else { String::new() })
            }
            Some(_) if j.state == State::Paused => "Paused".into(),
            _ if live => "Recording. The ring goes round once a minute.".into(),
            _ => caption(&j, &folder),
        };
        let big = div()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .flex()
                    .items_end()
                    .font_family(MONO)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(number_c)
                    .when(live, |d| d.child(div().mb(px(fit.big * 0.4)).mr(px(8.)).size(px(10.)).rounded(px(5.)).bg(rgb(RED))))
                    .child(div().text_size(px(fit.big)).line_height(px(fit.big)).child(num))
                    .child(div().text_size(px(18.)).line_height(px(22.)).text_color(rgb(T3)).child(unit)),
            )
            .child(div().mt(px(if fit.gap <= 0.5 { 4. } else { 8. })).text_center().text_size(px(14.)).text_color(rgb(T2)).child(words));

        let timeline = (!j.live && e.items.is_none()).then(|| timeline(steps(&j), step(&j), failed).mt(px(24. * fit.gap)));
        let strip = (!failed).then(|| {
            let cells = if live {
                vec![("So far", queue::bytes(j.bytes)), ("Speed", rate(speed)), ("Ends", "With stream".into())]
            } else {
                let size_txt = match total {
                    Some(t) => of_total(j.bytes, t),
                    None => queue::bytes(j.bytes),
                };
                vec![("Speed", rate(speed)), ("Left", left), ("Size", size_txt)]
            };
            strip(cells, fit.pad).mt(px(24. * fit.gap))
        });
        let note = (failed && e.items.is_none()).then(|| {
            let canceled = j.state == State::Canceled;
            let at = self.queue.failed_at.get(&id).map_or(9., |a| a.elapsed().as_secs_f32());
            let k = if still { 1. } else { prog(at, 0.38, 0.34) };
            if k < 1. {
                window.request_animation_frame();
            }
            let words = if canceled { "Retry starts it again." } else { trouble(j.error_code).page };
            // Only an error stash cannot name shows the engine's own words.
            let raw = j.error.clone().filter(|_| !canceled && j.error_code.unwrap_or(ErrorCode::Internal) == ErrorCode::Internal);
            div()
                .mt(px(22. * fit.gap))
                .relative()
                .top(px(12. * (1. - ease_in(k))))
                .opacity(k)
                .px(px(12.))
                .py(px(9.))
                .rounded(px(16.))
                .border_1()
                .border_color(rgb(0x4a2a2a))
                .bg(rgb(0x1d1414))
                .text_size(px(12.))
                .text_color(rgb(0xe9c9c6))
                .child(div().font_weight(FontWeight::MEDIUM).text_color(rgb(0xffb3ab)).child(if canceled { "You canceled it." } else { "It stopped." }))
                .child(words)
                .children(raw.map(|r| div().mt(px(4.)).text_size(px(11.5)).text_color(rgb(T3)).line_clamp(3).child(r)))
        });
        let items = e.items.map(|_| self.item_rows(id, matches!(j.state, State::Failed | State::Done)).mt(px(16. * fit.gap)));

        let row = |k: &'static str, v: Div| div().px(px(4.)).flex().justify_between().items_center().text_size(px(14.)).child(div().text_color(rgb(T2)).child(k)).child(v);
        let saves = row(
            "Saves to",
            div().flex().items_center().gap(px(6.)).child(icon("folder", 18., MINI_FOLDER)).child(folder.clone()),
        );
        let link = row("Link", self.copy_link("jp-copy", host_of(&j.url), j.url.clone(), cx));

        let h = fit.button;
        let asked = self.queue.ask.is_some_and(|(a, at)| a == id && at.elapsed() < ASK);
        let cancel = |label: &'static str, again: &'static str, cx: &mut Context<Self>| {
            button("jp-cancel", if asked { again } else { label }, if asked { Button::Ask } else { Button::Danger }, h).on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.confirm_cancel(id, cx)))
        };
        let on = |b: Stateful<Div>, a: Act, cx: &mut Context<Self>| {
            b.on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.act(id, a, cx);
                if a == Act::Remove {
                    this.queue.selected = None;
                }
            }))
        };
        let mut buttons = div().mt(px(26. * fit.gap)).flex().gap(px(10.));
        match j.state {
            State::Failed | State::Canceled => match e.items {
                Some(i) => {
                    let label = format!("Retry the {} that failed", i.failed);
                    buttons = buttons.child(on(button("jp-retry", if i.saved == 0 { "Retry".into() } else { label }, Button::Main, h), Act::Retry, cx));
                }
                None => {
                    let fix = if j.state == State::Canceled { Act::Retry } else { trouble(j.error_code).fix };
                    let label = match fix {
                        Act::OpenLink => Some("Open link"),
                        Act::ChooseFolder => Some("Choose folder"),
                        Act::Retry => Some("Retry"),
                        _ => None,
                    };
                    buttons = buttons.children(label.map(|l| on(button("jp-fix", l, Button::Main, h), fix, cx))).child(on(button("jp-remove", "Remove", Button::Plain, h), Act::Remove, cx));
                }
            },
            State::Running if j.live => {
                buttons = buttons
                    .child(button("jp-stop", "Stop and keep", Button::Main, h).on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.control(id, "stop", cx))))
                    .child(cancel("Discard", "Discard? Click again", cx));
            }
            State::Running | State::Queued => buttons = buttons.child(on(button("jp-pause", "Pause", Button::Plain, h), Act::Pause, cx)).child(cancel("Cancel", "Cancel? Click again", cx)),
            State::Paused => buttons = buttons.child(on(button("jp-resume", "Resume", Button::Main, h), Act::Resume, cx)).child(cancel("Cancel", "Cancel? Click again", cx)),
            // Joining and saving cannot be interrupted.
            State::Downloaded | State::Done => {
                buttons = buttons.opacity(0.4).child(button("jp-pause", "Pause", Button::Plain, h).cursor_default()).child(button("jp-cancel", "Cancel", Button::Danger, h).cursor_default());
            }
        }

        div().flex().flex_col().child(title).child(ring).child(big).children(timeline).children(strip).children(note).children(items).child(saves.mt(px(16. * fit.gap))).child(link.mt(px(10.))).child(buttons)
    }

    /// A playlist's items: number, title and how each one went; the failed ones first once it is over.
    // shortcut: every row is laid out each frame while the ring moves; virtualise if long playlists stutter.
    fn item_rows(&self, id: u64, over: bool) -> Div {
        let mut items: Vec<&Job> = self.jobs.items(id).filter(|k| k.state != State::Canceled).collect();
        items.sort_by_key(|k| (over && k.state != State::Failed, k.index));
        div().flex().flex_col().children(items.into_iter().map(|k| {
            let state = match k.state {
                State::Done => "Saved".to_string(),
                State::Running | State::Downloaded => format!("{}%", queue::percent(k).unwrap_or(0)),
                State::Queued => "Waiting".into(),
                State::Paused => "Paused".into(),
                State::Canceled => "Canceled".into(),
                State::Failed => trouble(k.error_code).row.into(),
            };
            div()
                .flex_none()
                .h(px(48.))
                .px(px(4.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(div().w(px(26.)).flex_none().font_family(MONO).text_size(px(12.)).text_color(rgb(T3)).child(format!("{:02}", k.index.unwrap_or(0))))
                .child(div().flex_1().min_w_0().truncate().text_size(px(14.)).child(queue::title(k)))
                .child(div().flex_none().text_size(px(12.5)).text_color(rgb(if k.state == State::Failed { RED_SOFT } else { T3 })).child(state))
        }))
    }

    /// The host and a copy mark: the one place the link is copied from.
    fn copy_link(&mut self, id: &'static str, host: String, url: String, cx: &mut Context<Self>) -> Div {
        div().child(
            div()
                .id(id)
                .role(gpui::Role::Button)
                .aria_label("Copy link")
                .tab_index(0)
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(|s| s.text_color(rgb(ACCENT)))
                .child(host)
                .child(icon("copy", 16., T2))
                .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.copy_url(&url, cx))),
        )
    }

    fn copy_url(&mut self, url: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(url.to_string()));
        self.say("Link copied", false);
        cx.notify();
    }

    fn confirm_cancel(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.queue.ask.take().is_some_and(|(a, at)| a == id && at.elapsed() < ASK) {
            self.act(id, Act::Cancel, cx);
            return;
        }
        self.queue.ask = Some((id, Instant::now()));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ASK).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
        cx.notify();
    }

    /// The saved result: the notched ticket and four tiles. `since` is how long it has been up.
    #[allow(clippy::too_many_arguments)]
    fn result(&mut self, e: &Entry, cw: f32, fit: &Fit, split: bool, since: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let j = e.job.clone();
        let id = j.id;
        let still = self.reduce_motion();
        if !still && since < 1. {
            window.request_animation_frame();
        }
        // Rises 18 px as it fades in, then the tiles follow. GPUI cannot rotate, so the ticket rests level.
        let k = if still { 1. } else { (since / 0.55).clamp(0., 1.) };
        let (ticket_y, ticket_a) = (18. * (1. - ease_in(k)), (k / 0.55).min(1.));
        let k2 = if still { 1. } else { ((since - 0.22) / 0.45).clamp(0., 1.) };
        let (tiles_y, tiles_a) = (8. * (1. - ease_in(k2)), ease_out_css(k2));
        let files: Vec<PathBuf> = match e.items {
            Some(_) => self.jobs.items(id).flat_map(|k| k.results.iter()).map(PathBuf::from).collect(),
            None => j.results.iter().map(PathBuf::from).collect(),
        };
        let main = files.first().cloned();
        let bytes_on_disk = self.jobs.size(e).map(queue::bytes);
        let size_txt = match (e.items, bytes_on_disk) {
            (Some(i), Some(s)) => format!("{} items, {s}", i.saved),
            (Some(i), None) => format!("{} items", i.saved),
            (None, s) => s.unwrap_or_else(|| "—".into()),
        };
        let ext = main.as_ref().and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default();
        let format = match (j.options.mode, j.options.max_height) {
            _ if ext.is_empty() => "—".into(),
            (Mode::Audio, _) => format!("Audio · {ext}"),
            (_, Some(h)) => format!("{ext} · {h}p"),
            _ => ext.clone(),
        };
        let took = fmt_left(j.updated.saturating_sub(j.created) as f64);
        let base = self.out_dir().map(|d| crate::home::base_name(&d)).unwrap_or_default();
        let folder = queue::folder_name(&j, base.rsplit('/').next().unwrap_or(&base)).to_string();
        let (glyph, tc) = vault_ui::type_of(&ext.to_lowercase());
        let width = cw * fit.ticket - 12.;
        let inner = width - 20.;
        let pic_h = (inner * 9. / 16.).round();
        let frame = div().relative().w(px(inner)).h(px(pic_h)).rounded(px(14.)).overflow_hidden();
        let frame = match self.thumbs.get(&j.url).cloned() {
            // A paper grain lies over the picture.
            Some(t) => frame
                .child(img(t).size_full().rounded(px(14.)).object_fit(gpui::ObjectFit::Cover))
                .child(img(self.art.paper(inner, pic_h)).absolute().top_0().left_0().size_full().rounded(px(14.))),
            // No picture: the type's line mark on a soft dark card.
            None => frame
                .bg(linear_gradient(180., linear_color_stop(rgb(0x1d1d1d), 0.), linear_color_stop(rgb(0x161616), 1.)))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(icon(glyph, 40., tc))
                .child(div().font_family(MONO).text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).text_color(rgba_a(tc, 0.9)).child(ext.clone())),
        };
        let page = if split { PANE } else { S1 };
        let row = |k: &'static str, v: Div| div().flex().justify_between().items_center().h(px(18.)).text_size(px(13.)).child(div().text_color(rgb(T3)).child(k)).child(v);
        let mono = |s: String| div().font_family(MONO).text_size(px(12.5)).font_weight(FontWeight::MEDIUM).child(s);
        let link = self.copy_link("jp-copy-t", host_of(&j.url), j.url.clone(), cx);
        // From the ticket's top to the middle of the tear line.
        let tear = 10. + pic_h + 10. + 36. + 15.;
        let notch = || div().absolute().top(px(tear - 10.)).size(px(20.)).rounded(px(10.)).bg(rgb(page));
        let ticket = div()
            .relative()
            .w(px(width))
            .mx_auto()
            .top(px(ticket_y))
            .opacity(ticket_a)
            .p(px(10.))
            .rounded(px(22.))
            .bg(rgb(0x171717))
            .shadow(vec![hairline(rgba_a(0xffffff, 0.07))])
            .child(frame)
            .child(
                div()
                    .pt(px(10.))
                    .px(px(6.))
                    .h(px(46.))
                    .child(div().text_size(px(15.)).line_height(px(18.)).font_weight(FontWeight::SEMIBOLD).truncate().child(queue::title(&j)))
                    .child(div().font_family(MONO).text_size(px(10.5)).line_height(px(16.)).text_color(rgb(T3)).child(when_saved(j.updated))),
            )
            .child(div().mt(px(14.)).mb(px(12.)).mx(px(-10.)).h(px(2.)).child(canvas(|_, _, _| (), |b, _, window, _| paint_tear(b, window)).size_full()))
            .child(
                div()
                    .px(px(6.))
                    .pb(px(4.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(row("Size", mono(size_txt)))
                    .child(row("Format", mono(format)))
                    .child(row("Took", mono(took)))
                    .child(row("Link", link.font_family(MONO).text_size(px(12.5)).font_weight(FontWeight::MEDIUM)))
                    .child(row("Saved to", div().flex().items_center().gap(px(6.)).child(icon("folder", 13., MINI_FOLDER)).child(mono(folder))))
                    .children(queue::subtitles_note(&j.missing_subtitles).map(|n| div().px(px(4.)).text_size(px(12.5)).text_color(rgb(T2)).child(n))),
            )
            .child(notch().left(px(-10.)))
            .child(notch().right(px(-10.)));
        let tile = |id_: &'static str, ic: &str, label: &'static str| {
            div()
                .id(id_)
                .role(gpui::Role::Button)
                .aria_label(label)
                .tab_index(0)
                .flex_1()
                .h(px((width - 24.) / 4.))
                .rounded(px(14.))
                .bg(rgb(0x1a1a1a))
                .shadow(vec![hairline(rgba_a(0xffffff, 0.07))])
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(0x202020)))
                .focus_visible(|s| s.border_2().border_color(rgb(ACCENT)))
                .child(icon(ic, 19., TEXT))
                .child(div().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).child(label))
        };
        const GONE: &str = "The file is no longer there";
        let (m1, m2, m3) = (main.clone(), main.clone(), main);
        let url = j.url.clone();
        let tiles = div()
            .w(px(width))
            .mx_auto()
            .mt(px(14.))
            .relative()
            .top(px(tiles_y))
            .opacity(tiles_a)
            .flex()
            .gap(px(8.))
            .child(tile("t-open", "play", "Open").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| match &m1 {
                Some(p) if p.exists() => cx.open_with_system(p),
                _ => this.say(GONE, true),
            })))
            .child(tile("t-share", "share", "Share").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(p) = &m2 {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(p.display().to_string()));
                    this.say("Copied the file's location", false);
                    cx.notify();
                }
            })))
            .child(tile("t-folder", "folder", "Folder").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| match &m3 {
                Some(p) if p.exists() => cx.reveal_path(p),
                _ => this.say(GONE, true),
            })))
            .child(tile("t-link", "open", "Link").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.copy_url(&url, cx))));
        div().flex().flex_col().child(ticket).child(tiles)
    }

    pub fn control(&mut self, id: u64, word: &str, cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        match core.engine.control(id, word) {
            Ok(()) => {
                if word == "now" {
                    self.queue.boost = Some((id, Instant::now()));
                }
                core.runner.kick()
            }
            Err(e) => self.say(e, true),
        }
        cx.notify();
    }

    pub fn act(&mut self, id: u64, a: Act, cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        if let Some(word) = a.control() {
            match core.engine.control(id, word) {
                Ok(()) if matches!(a, Act::Resume | Act::Retry) => {
                    self.queue.retried(id);
                    core.runner.kick()
                }
                Ok(()) => {}
                Err(e) => self.say(e, true),
            }
        } else if a == Act::OpenLink {
            if let Some(j) = self.jobs.jobs.get(&id) {
                cx.open_url(&j.url);
            }
        } else if a == Act::ChooseFolder {
            self.pick_folder(
                |app, folder, cx| app.folder_chosen(folder, cx),
                cx,
            );
        } else if let Some(path) = self.jobs.jobs.get(&id).and_then(|j| j.results.first()) {
            let p = PathBuf::from(path);
            if a == Act::Open { cx.open_with_system(&p) } else { cx.reveal_path(&p) }
        }
        cx.notify();
    }
}

/// The outlined speed, time left and size strip.
fn strip(cells: Vec<(&'static str, String)>, pad: f32) -> Div {
    div().flex().border_1().border_color(rgb(LINE)).rounded(px(18.)).children(cells.into_iter().enumerate().map(|(i, (k, v))| {
        div()
            .flex_1()
            .min_w_0()
            .py(px(pad))
            .px(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .when(i > 0, |d| d.border_l_1().border_color(rgb(LINE)))
            .child(div().text_size(px(12.)).text_color(rgb(T3)).child(k))
            .child(div().font_family(MONO).text_size(px(14.5)).font_weight(FontWeight::MEDIUM).truncate().child(v))
    }))
}

/// The stages as a timeline: done ones filled, the current one a ring with a halo.
fn timeline(steps: &[(&'static str, Stage)], at: usize, failed: bool) -> Div {
    let n = steps.len();
    div().flex().children(steps.iter().enumerate().map(|(i, (name, _))| {
        let (done, current) = (i < at, i == at);
        let edge = if failed { RED } else { TEXT };
        let dot = if done {
            div().size(px(9.)).rounded(px(4.5)).bg(rgb(TEXT))
        } else if current {
            div()
                .size(px(9.))
                .relative()
                .child(div().absolute().top(px(-4.)).left(px(-4.)).size(px(17.)).rounded(px(8.5)).bg(rgba_a(edge, 0.12)))
                .child(div().absolute().top_0().left_0().size_full().rounded(px(4.5)).border_2().border_color(rgb(edge)).bg(rgb(S1)))
        } else {
            div().size(px(9.)).rounded(px(4.5)).bg(rgb(0x1d1d1d)).border_1().border_color(rgb(0x3a3a3a))
        };
        // The line from this dot to the next.
        let line = (i + 1 < n).then(|| div().absolute().top(px(4.)).left(gpui::relative(0.5)).w_full().px(px(7.)).child(div().h(px(1.5)).bg(rgb(if done { 0x8a8a8a } else { 0x2c2c2c }))));
        let colour = match () {
            _ if current && failed => RED_SOFT,
            _ if current => TEXT,
            _ if done => T2,
            _ => T3,
        };
        div()
            .relative()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .children(line)
            .child(dot)
            .child(div().text_size(px(12.5)).text_color(rgb(colour)).when(current, |d| d.font_weight(FontWeight::MEDIUM)).child(*name))
    }))
}

fn paint_ring(b: Bounds<gpui::Pixels>, ring: &Ring, t: f32, window: &mut Window) {
    let z = f32::from(b.size.width) / 220.;
    let (cx, cy) = (f32::from(b.origin.x) + 110. * z, f32::from(b.origin.y) + 110. * z);
    let mut dot = |x: f32, y: f32, r: f32, c: [f32; 3], a: f32| {
        let (x, y, r) = (cx + x * z, cy + y * z, r * z);
        window.paint_quad(fill(Bounds { origin: point(px(x - r), px(y - r)), size: size(px(r * 2.), px(r * 2.)) }, rgb3(c, a)).corner_radii(px(r)));
    };
    let (white, lit) = ([255.; 3], hex3(TEXT));
    let pulse = 0.65 + 0.35 * (t * TAU).cos();
    let turn = |i: usize, n: usize| -FRAC_PI_2 + i as f32 / n as f32 * TAU;
    let around = |i: usize, n: usize, r: f32| (turn(i, n).cos() * r, turn(i, n).sin() * r);
    match ring {
        Ring::Ripple { p, bps, running, failed } => {
            const R: f32 = 74.8;
            let w = t * (1. + (*bps as f32 / 2e6).min(3.)) * 1.2;
            let mut y = 4.;
            while y < 220. {
                let mut x = 4. + (y / 7.) % 2. * 3.5;
                while x < 220. {
                    let d = (x - 110f32).hypot(y - 110.);
                    if d < 107. && (d - R).abs() > 9. {
                        let r = if *running { 0.6 + ((d - R).abs() / 7. - w * 2.).sin().max(0.) * 0.9 } else { 0.8 };
                        dot(x - 110., y - 110., r, white, 0.165);
                    }
                    x += 7.;
                }
                y += 7.;
            }
            let n = p * 48.;
            for i in 0..48 {
                let (x, y) = around(i, 48, R);
                let (c, a) = if i < n as usize {
                    (if *failed { hex3(0x8a8a8a) } else { lit }, 1.)
                } else if i == n as usize && *p < 1. && *failed {
                    (hex3(RED), 1.)
                } else if i == n as usize && *p < 1. {
                    (lit, if *running { pulse } else { 1. })
                } else {
                    (white, 0.133)
                };
                dot(x, y, 3.5, c, a);
            }
        }
        Ring::Clock { secs } => {
            let now = (secs % 60.) as usize;
            for i in 0..60 {
                let hour = i % 5 == 0;
                let (c, a, w) = match i {
                    _ if i < now => (hex3(0xffb3ad), 1., if hour { 2.4 } else { 1.6 }),
                    _ if i == now => (hex3(RED), 1., 3.),
                    _ => (white, 0.133, if hour { 2.4 } else { 1.6 }),
                };
                // A radial tick, drawn as dots close enough to read as a line.
                let from = 88. - if hour { 12. } else { 6. };
                let mut r = from;
                while r <= 88. {
                    let (x, y) = around(i, 60, r);
                    dot(x, y, w / 2., c, a);
                    r += 0.75;
                }
            }
        }
        Ring::Items { p, states, running } => {
            let n = p * 72.;
            for i in 0..72 {
                let (x, y) = around(i, 72, 70.);
                let (c, a) = if i < n as usize {
                    (lit, 1.)
                } else if i == n as usize && *p < 1. && *running {
                    (lit, pulse)
                } else {
                    (white, 0.133)
                };
                dot(x, y, 1.6, c, a);
            }
            let count = states.len().max(1);
            let r = (94. * std::f32::consts::PI / count as f32 * 0.8).min(3.8);
            for (i, state) in states.iter().enumerate() {
                let (x, y) = around(i, count, 94.);
                let (c, a) = match state {
                    State::Failed => (hex3(RED), 1.),
                    State::Done => (lit, 1.),
                    State::Running | State::Downloaded => (lit, if *running { pulse } else { 1. }),
                    _ => (white, 0.133),
                };
                dot(x, y, r, c, a);
            }
        }
    }
}

/// The dotted tear line across the ticket.
fn paint_tear(b: Bounds<gpui::Pixels>, window: &mut Window) {
    let mut x = f32::from(b.origin.x) + 4.;
    while x < f32::from(b.origin.x + b.size.width) {
        let c = Bounds { origin: point(px(x - 1.2), b.origin.y - px(0.2)), size: size(px(2.4), px(2.4)) };
        window.paint_quad(fill(c, rgb(0x3a3a3a)).corner_radii(px(1.2)));
        x += 8.;
    }
}

/// The still dot grid behind the result (radius 1.15 px, every 20 px, 7 % white): across the whole
/// page, fading out softly at its edges.
fn paint_still_dots(b: Bounds<gpui::Pixels>, window: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let mut y = 10.;
    while y < h {
        let mut x = 10.;
        while x < w {
            let a = 0.07 * sm(0., 110., x.min(w - x).min(y).min(h - y));
            if a > 0.003 {
                window.paint_quad(fill(Bounds { origin: point(px(x0 + x - 1.15), px(y0 + y - 1.15)), size: size(px(2.3), px(2.3)) }, rgba_a(0xffffff, a)).corner_radii(px(1.15)));
            }
            x += 20.;
        }
        y += 20.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(state: State, p: Option<f32>) -> Job {
        let mut j: Job = serde_json::from_value(serde_json::json!({
            "id": 1, "kind": "download", "url": "https://example.com/1", "options": {}, "state": "queued",
            "title": null, "site": "example", "folder": null, "index": null, "parent": null, "created": 0, "updated": 0,
            "progress": null, "bytes": 0, "error": null, "attempts": 0, "formats": [], "output": null, "results": []
        }))
        .unwrap();
        j.state = state;
        j.progress = p;
        j
    }

    #[test]
    fn the_timeline_shows_only_the_steps_a_download_takes() {
        let mut j = job(State::Running, Some(0.5));
        assert_eq!((steps(&j).len(), step(&j), caption(&j, "")), (5, 1, "Getting the picture".into()));
        j.stage = Some(Stage::Joining);
        assert_eq!(step(&j), 3);
        j.formats = vec!["22".into()];
        assert_eq!((steps(&j).len(), step(&j)), (3, 2), "one file has nothing to join");
        j.options.mode = Mode::Audio;
        j.stage = Some(Stage::Audio);
        assert_eq!((steps(&j).len(), step(&j)), (3, 1), "sound alone never shows a picture");
        j.state = State::Done;
        assert_eq!(step(&j), 3);
        let mut stopped = job(State::Failed, Some(0.8));
        stopped.bytes = 53_000_000;
        assert_eq!((step(&stopped), caption(&stopped, "")), (2, "Stopped, kept 53.0 MB".into()));
        assert_eq!((of_total(93_000_000, 212_000_000), of_total(197_000, 12_900_000), of_total(250_000_000, 1_400_000_000)), ("93/212 MB".into(), "0/12.9 MB".into(), "0.2/1.4 GB".into()));
    }

    #[test]
    fn speed_comes_from_size_growth() {
        let mut s = Speed::default();
        let t0 = Instant::now();
        s.sample(State::Running, 0, t0);
        s.sample(State::Running, 1_000_000, t0 + Duration::from_secs(1));
        assert!((s.bps - 1e6).abs() < 1.);
        s.sample(State::Paused, 1_000_000, t0 + Duration::from_secs(2));
        assert_eq!(s.bps, 0.);
        assert_eq!(fmt_left(75.), "1:15");
        assert_eq!(rate(0.), "—");
    }
}
