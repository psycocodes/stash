//! The Download page (artifact `download-page`): what one download is doing. While it runs: the
//! Ripple ring of dots around its ball, the big number, the five stages as a centred timeline, the
//! speed / time left / size strip, where it saves, Pause and Cancel. When it is saved: the Notched
//! ticket with the Full frame picture, coming in with Slide up, and four square tiles (Open hands the
//! file to the system's default app) over the faint still dot grid ("Yours": 2.3 px dots every 20 px
//! at 7 %). A failure gives one small shake, then the note slides up; Retry glows back.

use crate::queue::{self, Act};
use crate::theme::*;
use crate::ui::{StashApp, icon, round};
use crate::vault_ui;
use download_engine::{Job, Kind, State};
use gpui::{Bounds, ClickEvent, Context, Div, FontWeight, ObjectFit, Window, canvas, div, fill, img, point, prelude::*, px, size};
use std::path::PathBuf;
use std::time::{Duration, Instant};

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

/// The five stages of a video download, and which one is current (5 = all done). The thresholds
/// are the artifact's: Details until 4 %, the picture until 72 %, then the sound.
pub const STAGES: [&str; 5] = ["Details", "Picture", "Sound", "Joining", "Saving"];

pub fn stage(j: &Job) -> usize {
    match j.state {
        State::Queued => 0,
        State::Running | State::Paused | State::Failed | State::Canceled => match j.progress {
            Some(p) if p >= 0.72 => 2,
            Some(p) if p >= 0.04 => 1,
            _ if j.bytes > 0 => 1,
            _ => 0,
        },
        State::Downloaded => 3,
        State::Done => 5,
    }
}

pub fn caption(j: &Job) -> &'static str {
    match (j.state, stage(j)) {
        (State::Queued, _) if j.priority => "Doing this first",
        (State::Queued, _) => "Waiting its turn",
        (State::Paused, _) => "Paused",
        (State::Failed, _) => "Stopped",
        (State::Canceled, _) => "Canceled",
        (State::Downloaded, _) => "Joining picture and sound",
        (State::Done, _) => "Saved",
        (_, 0) => "Reading the page",
        (_, 1) => "Getting the picture",
        _ => "Getting the sound",
    }
}

pub fn state_label(j: &Job) -> &'static str {
    if j.live && j.state == State::Running {
        return "Recording";
    }
    match j.state {
        State::Queued => "Waiting",
        State::Running => "Downloading",
        State::Paused => "Paused",
        State::Downloaded => "Saving",
        State::Done => "Saved",
        State::Failed => "Stopped",
        State::Canceled => "Canceled",
    }
}

pub fn fmt_left(secs: f64) -> String {
    let s = secs.round() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub fn rate(bps: f64) -> String {
    if bps <= 0. { "—".into() } else { format!("{}/s", queue::bytes(bps as u64)) }
}

/// Type colour of a job, from its file extension (video when unknown).
pub fn type_colour(j: &Job) -> u32 {
    let ext = j.output.as_ref().map(|o| o.ext.as_str()).unwrap_or(if j.options.mode == download_engine::Mode::Audio { "m4a" } else { "mp4" });
    vault_ui::type_of(ext).1
}

impl StashApp {
    /// The page for job `id` in a column `cw` wide. `back` shows the back button (narrow windows).
    pub fn job_page(&mut self, id: u64, cw: f32, ph: f32, back: bool, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(j) = self.jobs.entry(id).map(|e| e.job) else {
            return div().size_full().flex().items_center().justify_center().text_color(rgb(T3)).child("This download is no longer in the Queue.");
        };
        let still = self.reduce_motion();
        let header = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(px(44.))
            .child(if back {
                round("jp-back", "back", "Back to the Queue", 38.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.queue.selected = None;
                    cx.notify();
                }))
            } else {
                div().id("jp-back-space").size(px(38.))
            })
            .child(div().flex_1().text_center().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).text_color(rgb(if j.live { RED_SOFT } else { TEXT })).child(state_label(&j)))
            .child(round("jp-more", "more", "More", 38.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.queue.more_open = !this.queue.more_open;
                cx.notify();
            })));
        let more = self.queue.more_open.then(|| {
            let url = j.url.clone();
            div()
                .absolute()
                .right(px(0.))
                .top(px(48.))
                .w(px(200.))
                .p(px(6.))
                .rounded(px(18.))
                .bg(rgb(0x1b1b1b))
                .border_1()
                .border_color(rgb(0x2a2a2a))
                .shadow(vec![drop_shadow(rgba_a(0, 0.6), 20., 40., 0.)])
                .child(menu_item("jp-copy", "link", "Copy link").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(url.clone()));
                    this.queue.more_open = false;
                    this.say("Copied the link", false);
                    cx.notify();
                })))
                .child(menu_item("jp-remove", "x", "Remove from the Queue").text_color(rgb(0xff8f84)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.queue.more_open = false;
                    this.act(id, Act::Remove, cx);
                    this.queue.selected = None;
                })))
        });
        let body = if j.state == State::Done { self.result(&j, cw, ph, still, window, cx) } else { self.progress_page(&j, cw, still, window, cx) };
        div().w(px(cw)).h_full().flex().flex_col().relative().child(header).child(body).children(more)
    }

    fn progress_page(&mut self, j: &Job, cw: f32, still: bool, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let id = j.id;
        let opened = self.queue.opened_at.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        // Every page slides in: 28 px from the right with a fade, 340 ms.
        let (enter_a, enter_x) = if still { (1., 0.) } else { (ease_out_css((opened / 0.34).min(1.)), 28. * (1. - ease_in((opened / 0.34).min(1.)))) };
        let p = j.progress.unwrap_or(0.);
        let st = stage(j);
        let failed = matches!(j.state, State::Failed | State::Canceled);
        let speed = self.speed_of(id);
        let total = j.progress.filter(|p| *p > 0.01).map(|p| j.bytes as f64 / p as f64);
        let left = match (total, speed > 0.) {
            (Some(t), true) => fmt_left((t - j.bytes as f64).max(0.) / speed),
            _ => "—".into(),
        };
        let size_txt = match total {
            Some(t) if !j.live => format!("{}/{}", queue::bytes(j.bytes), queue::bytes(t as u64)),
            _ => queue::bytes(j.bytes),
        };
        let site = j.site.clone().unwrap_or_else(|| "link".into());
        let mut sub = vec![site.clone()];
        if let Some(h) = j.options.max_height {
            sub.push(format!("{h}p"));
        }
        if let Some(o) = &j.output {
            sub.push(o.ext.to_uppercase());
        }
        if let Some(t) = total {
            sub.push(queue::bytes(t as u64));
        }
        // The ring: a ball (the real thumbnail when Home read one, otherwise a marble in the type colour).
        let thumb = self.thumbs.get(&j.url).cloned();
        let tc = type_colour(j);
        let ball = self.art.ball(tc);
        let ring_t = if still { 0. } else { self.queue.started.elapsed().as_secs_f32() };
        if !still {
            window.request_animation_frame();
        }
        let ring_live = j.state == State::Running;
        let ring_red = failed || j.live;
        let shake = match self.queue.failed_at.get(&id) {
            Some(at) if !still && at.elapsed() < Duration::from_millis(420) => {
                let k = at.elapsed().as_secs_f32() / 0.42;
                (k * std::f32::consts::PI * 4.).sin() * 6. * (1. - k)
            }
            _ => 0.,
        };
        let ring_size = 200.;
        let ring = div()
            .relative()
            .mx_auto()
            .mt(px(8.))
            .size(px(ring_size))
            .child(
                canvas(
                    move |_, _, _| (),
                    move |b, _, window, _| paint_ring(b, p, ring_t, speed, ring_live, ring_red, window),
                )
                .absolute().top_0().left_0()
                .size_full(),
            )
            .child({
                let d = 112.;
                let pic = div().absolute().left(px((ring_size - d) / 2.)).top(px((ring_size - d) / 2.)).size(px(d)).rounded(px(d / 2.)).overflow_hidden();
                match thumb {
                    Some(t) => pic.child(img(t).size_full().rounded(px(d / 2.)).object_fit(ObjectFit::Cover)).shadow(vec![drop_shadow(rgba_a(0, 0.6), 14., 30., 0.)]),
                    None => pic.child(img(ball).size_full()),
                }
            });
        let pct = if j.live { queue::bytes(j.bytes) } else { format!("{}", (p * 100.).floor() as u32) };
        let big = div()
            .mt(px(10.))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .flex()
                    .items_end()
                    .font_family(MONO)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if failed { RED_SOFT } else { TEXT }))
                    .child(div().text_size(px(40.)).line_height(px(40.)).child(pct))
                    .when(!j.live, |d| d.child(div().text_size(px(18.)).line_height(px(22.)).text_color(rgb(T3)).child("%"))),
            )
            .child(div().mt(px(6.)).text_size(px(12.5)).text_color(rgb(T2)).child(caption(j)));
        let timeline = timeline(st, failed);
        let strip = div()
            .w_full()
            .mt(px(18.))
            .flex()
            .border_1()
            .border_color(rgb(LINE))
            .rounded(px(18.))
            .overflow_hidden()
            .children([("SPEED", rate(speed)), ("LEFT", left), ("SIZE", size_txt)].into_iter().enumerate().map(|(i, (k, v))| {
                div()
                    .flex_1()
                    .min_w_0()
                    .py(px(11.))
                    .px(px(8.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .when(i > 0, |d| d.border_l_1().border_color(rgb(LINE)))
                    .child(div().mb(px(4.)).font_family(MONO).text_size(px(9.)).font_weight(FontWeight::MEDIUM).text_color(rgb(T3)).child(k))
                    .child(div().font_family(MONO).text_size(px(12.5)).font_weight(FontWeight::MEDIUM).truncate().child(v))
            }));
        let folder = j.folder.clone().unwrap_or_else(|| "Vault".into());
        let saves = div()
            .w_full()
            .mt(px(8.))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.5))
            .text_color(rgb(T2))
            .child("Saves to")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icon("folder", 16., self.vault.folder_tint(&folder)))
                    .child(div().text_color(rgb(TEXT)).font_weight(FontWeight::MEDIUM).child(folder.rsplit('/').next().unwrap_or(&folder).to_string())),
            );
        let note = j.error.clone().filter(|_| failed).map(|e| {
            let at = self.queue.failed_at.get(&id).map(|a| a.elapsed().as_secs_f32()).unwrap_or(9.);
            let k = if still { 1. } else { ((at - 0.42) / 0.34).clamp(0., 1.) };
            div()
                .w_full()
                .mt(px(14. + 12. * (1. - ease_in(k))))
                .opacity(ease_out_css(k))
                .px(px(14.))
                .py(px(12.))
                .rounded(px(16.))
                .bg(rgb(0x1d1213))
                .border_1()
                .border_color(rgb(0x3a1d1f))
                .text_size(px(13.))
                .text_color(rgb(0xffb3ad))
                .child(e)
        });
        let btn = |id_: &'static str, label: &str, kind: u8| {
            div()
                .id(id_)
                .flex_1()
                .h(px(44.))
                .rounded(px(22.))
                .bg(rgb(match kind {
                    1 => TEXT,
                    _ => 0x1e1e1e,
                }))
                .text_color(rgb(match kind {
                    1 => INK,
                    2 => RED_SOFT,
                    _ => TEXT,
                }))
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(13.5))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.opacity(0.9))
                .child(label.to_string())
        };
        let mut buttons = div().w(px(cw * 0.82)).mx_auto().mt(px(14.)).flex().gap(px(10.));
        match j.state {
            State::Running if j.live => {
                buttons = buttons.child(btn("jp-stop", "Stop and keep", 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.control(id, "stop", cx))));
            }
            State::Running | State::Queued => {
                buttons = buttons
                    .child(btn("jp-pause", "Pause", 0).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Pause, cx))))
                    .child(btn("jp-cancel", "Cancel", 2).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Cancel, cx))));
            }
            State::Paused => {
                buttons = buttons
                    .child(btn("jp-resume", "Resume", 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Resume, cx))))
                    .child(btn("jp-cancel", "Cancel", 2).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Cancel, cx))));
            }
            State::Failed | State::Canceled => {
                buttons = buttons
                    .child(btn("jp-retry", "Retry", 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, Act::Retry, cx))))
                    .child(btn("jp-remove", "Remove", 0).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.act(id, Act::Remove, cx);
                        this.queue.selected = None;
                    })));
            }
            _ => {}
        }
        if matches!(j.state, State::Queued) && !j.priority {
            buttons = buttons.child(
                btn("jp-now", "Do it now", 0).child(div().ml(px(6.)).child(icon("bolt", 14., TEXT))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.control(id, "now", cx))),
            );
        }
        div()
            .relative()
            .w_full()
            .ml(px(enter_x + shake))
            .opacity(enter_a)
            .flex()
            .flex_col()
            .items_center()
            .child(div().mt(px(6.)).text_center().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).line_height(px(22.)).child(queue::title(j)))
            .child(div().mt(px(3.)).text_center().font_family(MONO).text_size(px(11.)).text_color(rgb(T3)).child(sub.join(" · ")))
            .child(ring)
            .child(big)
            .child(timeline)
            .child(strip)
            .child(saves)
            .children(note)
            .child(buttons)
    }

    /// The saved result: the Notched ticket and four tiles over the faint still dots.
    fn result(&mut self, j: &Job, cw: f32, ph: f32, still: bool, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let id = j.id;
        let since = self.queue.result_at.get(&id).map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.);
        if !still && since < 1.6 {
            window.request_animation_frame();
        }
        // Slide up: 700 ms from 56 px lower (and, on the phone, 6° more tilt; GPUI cannot rotate,
        // so the ticket rests level). Opacity reaches 1 at 55 %.
        let k = if still { 1. } else { (since / 0.7).min(1.) };
        let tk_y = 56. * (1. - ease_in(k));
        let tk_a = (k / 0.55).min(1.);
        let k2 = if still { 1. } else { ((since - 0.5) / 0.45).clamp(0., 1.) };
        let tiles_y = 8. * (1. - ease_in(k2));
        let tiles_a = ease_out_css(k2);
        let files: Vec<PathBuf> = j.results.iter().map(PathBuf::from).collect();
        let main = files.first().cloned();
        let size_txt = self.jobs.sizes.get(&id).map(|n| queue::bytes(*n)).unwrap_or_else(|| "—".into());
        let ext = main.as_ref().and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default();
        let fmt = match j.options.max_height {
            Some(h) if j.options.mode == download_engine::Mode::Video => format!("{ext} · {h}p"),
            _ => ext.clone(),
        };
        let took = fmt_left(j.updated.saturating_sub(j.created) as f64);
        let when = clock_time(j.updated);
        let folder = j.folder.clone().unwrap_or_else(|| "Vault".into());
        let folder_name = folder.rsplit('/').next().unwrap_or(&folder).to_string();
        let site = j.site.clone().unwrap_or_else(|| if j.kind == Kind::Import { "Imported".into() } else { "link".into() });
        let thumb = self.thumbs.get(&j.url).cloned();
        let tint = self.vault.folder_tint(&folder);
        let (glyph, tc) = vault_ui::type_of(&ext.to_lowercase());
        let inner = cw - 12. - 20.;
        let frame = div().relative().w(px(inner)).h(px(inner * 9. / 16.)).rounded(px(14.)).overflow_hidden();
        let frame = match thumb {
            Some(t) => frame.child(img(t).size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)),
            // No picture: the Line card art (type icon in its colour on a soft dark card).
            None => frame
                .bg(gpui::linear_gradient(180., gpui::linear_color_stop(rgb(0x1d1d1d), 0.), gpui::linear_color_stop(rgb(0x161616), 1.)))
                .shadow(vec![hairline(rgba_a(0xffffff, 0.07))])
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(div().absolute().top(px(0.)).left(px(inner * 0.3)).w(px(inner * 0.4)).h(px(2.)).rounded_b(px(2.)).bg(rgba_a(tc, 0.85)))
                .child(icon(glyph, 44., tc))
                .child(div().font_family(MONO).text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).text_color(rgba_a(tc, 0.9)).child(ext.clone())),
        };
        let row = |k: &str, v: Div| div().flex().justify_between().items_center().text_size(px(13.)).child(div().text_color(rgb(T3)).child(k.to_string())).child(v);
        let mono = |s: String| div().font_family(MONO).text_size(px(12.5)).font_weight(FontWeight::MEDIUM).child(s);
        let tear_y = 10. + inner * 9. / 16. + 10. + 40. + 14.;
        let ticket = div()
            .relative()
            .w(px(cw - 12.))
            .mx(px(6.))
            .mt(px(tk_y))
            .opacity(tk_a)
            .p(px(10.))
            .rounded(px(22.))
            .bg(rgb(0x171717))
            .shadow(vec![hairline(rgba_a(0xffffff, 0.07))])
            .child(frame)
            .child(
                div()
                    .pt(px(10.))
                    .px(px(6.))
                    .h(px(50.))
                    .child(div().text_size(px(15.)).line_height(px(18.)).truncate().child(queue::title(j)))
                    .child(div().font_family(MONO).text_size(px(10.5)).text_color(rgb(T3)).child(format!("{site} · {when}"))),
            )
            .child(div().mt(px(14.)).mb(px(12.)).mx(px(-10.)).h(px(2.)).child(canvas(|_, _, _| (), |b, _, window, _| {
                let mut x = f32::from(b.origin.x) + 4.;
                while x < f32::from(b.origin.x + b.size.width) {
                    let c = Bounds { origin: point(px(x - 1.2), b.origin.y - px(0.2)), size: size(px(2.4), px(2.4)) };
                    window.paint_quad(fill(c, rgb(0x3a3a3a)).corner_radii(px(1.2)));
                    x += 8.;
                }
            }).size_full()))
            .child(
                div()
                    .px(px(6.))
                    .pb(px(4.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(row("Size", mono(size_txt)))
                    .child(row("Format", mono(if fmt.is_empty() { "—".into() } else { fmt })))
                    .child(row("Took", mono(took)))
                    .child(row("Saved to", div().flex().items_center().gap(px(6.)).child(icon("folder", 13., tint)).child(mono(folder_name)))),
            )
            // The notches: round cuts at both ends of the tear line, in the page colour.
            .child(div().absolute().left(px(-10.)).top(px(tear_y - 9.)).size(px(20.)).rounded(px(10.)).bg(rgb(S1)))
            .child(div().absolute().right(px(-10.)).top(px(tear_y - 9.)).size(px(20.)).rounded(px(10.)).bg(rgb(S1)));
        let tile = |id_: &'static str, ic: &str, label: &str| {
            div()
                .id(id_)
                .flex_1()
                .h(px((cw - 12. - 24.) / 4.))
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
                .child(icon(ic, 19., TEXT))
                .child(div().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).child(label.to_string()))
        };
        let (m1, m2, m3) = (main.clone(), main.clone(), main.clone());
        let url = j.url.clone();
        let tiles = div()
            .w(px(cw - 12.))
            .mx(px(6.))
            .mt(px(14. + tiles_y))
            .opacity(tiles_a)
            .flex()
            .gap(px(8.))
            .child(tile("t-open", "play", "Open").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| match &m1 {
                Some(p) if p.exists() => cx.open_with_system(p),
                _ => this.say("The file is no longer there", true),
            })))
            .child(tile("t-share", "share", "Share").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(p) = &m2 {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(p.display().to_string()));
                    this.say("Copied the file's location", false);
                }
            })))
            .child(tile("t-folder", "folder", "Folder").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| match &m3 {
                Some(p) if p.exists() => this.act(id, Act::Reveal, cx),
                _ => this.say("The file is no longer there", true),
            })))
            .child(tile("t-link", "open", "Link").on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&url))));
        div()
            .relative()
            .w_full()
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            .child(div().absolute().left(px(-16.)).right(px(-16.)).top(px(-64.)).h(px(ph)).child(canvas(|_, _, _| (), |b, _, window, _| paint_still_dots(b, window)).size_full()))
            .child(ticket)
            .child(tiles)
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
                move |app, folder, cx| {
                    app.set_settings(|s| s.out_dir = folder, cx);
                    app.act(id, Act::Retry, cx);
                },
                cx,
            );
        } else if let Some(path) = self.jobs.jobs.get(&id).and_then(|j| j.results.first()) {
            let p = PathBuf::from(path);
            if a == Act::Open { cx.open_with_system(&p) } else { cx.reveal_path(&p) }
        }
        cx.notify();
    }
}

fn menu_item(id: &'static str, ic: &str, label: &str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(12.))
        .p(px(10.))
        .rounded(px(12.))
        .text_size(px(13.5))
        .cursor_pointer()
        .hover(|s| s.bg(rgba_a(0xffffff, 0.05)))
        .child(icon(ic, 16., T2))
        .child(label.to_string())
}

/// The five stages as a centred timeline: done dots filled, the current one a ring.
fn timeline(st: usize, failed: bool) -> Div {
    let mut row = div().w_full().mt(px(16.)).flex().justify_between().relative();
    let line = div().absolute().left(px(28.)).right(px(28.)).top(px(5.)).h(px(1.)).bg(rgb(0x3a3a3a));
    row = row.child(line);
    for (i, name) in STAGES.iter().enumerate() {
        let done = i < st;
        let cur = i == st;
        let dot = div()
            .size(px(11.))
            .rounded(px(6.))
            .bg(rgb(if done { TEXT } else { S1 }))
            .border_2()
            .border_color(rgb(if done || cur { if cur && failed { RED_SOFT } else { TEXT } } else { 0x3a3a3a }));
        row = row.child(
            div()
                .w(px(56.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(dot)
                .child(div().text_size(px(11.)).text_color(rgb(if cur { TEXT } else { T3 })).child(name.to_string())),
        );
    }
    row
}

/// The Ripple ring: 60 dots round the ball, lit up to the progress, with faint dots outside that
/// ripple outward while data comes in (faster when the download is faster).
fn paint_ring(b: Bounds<gpui::Pixels>, p: f32, t: f32, bps: f64, live: bool, red: bool, window: &mut Window) {
    let (cx, cy) = (f32::from(b.origin.x + b.size.width / 2.), f32::from(b.origin.y + b.size.height / 2.));
    let n = 60;
    let r = 74.;
    let lit = (p * n as f32).floor() as i32;
    let on = if red { hex3(RED_SOFT) } else { hex3(TEXT) };
    for i in 0..n {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::TAU;
        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
        let (c, alpha, rad) = if i < lit {
            (on, 1., 2.1)
        } else if i == lit && live {
            (on, 0.55 + 0.45 * (t * 6.).sin().abs(), 2.1)
        } else {
            (hex3(0xffffff), 0.14, 1.7)
        };
        window.paint_quad(fill(Bounds { origin: point(px(x - rad), px(y - rad)), size: size(px(rad * 2.), px(rad * 2.)) }, rgb3(c, alpha)).corner_radii(px(rad)));
    }
    // The field: rings of faint dots, a wave moving outward.
    let speed = (1. + (bps / 2e6).min(3.)) as f32;
    for ring in 0..3 {
        let rr = 88. + ring as f32 * 9.;
        let count = (rr * std::f32::consts::TAU / 7.) as i32;
        for i in 0..count {
            let a = i as f32 / count as f32 * std::f32::consts::TAU;
            let wave = if live { ((rr - 80.) / 30. - t * 0.6 * speed).rem_euclid(1.) } else { 0.5 };
            let alpha = 0.06 + if live { 0.16 * (1. - (wave - 0.5).abs() * 2.).max(0.) } else { 0.04 };
            let (x, y) = (cx + a.cos() * rr, cy + a.sin() * rr);
            window.paint_quad(fill(Bounds { origin: point(px(x - 1.), px(y - 1.)), size: size(px(2.), px(2.)) }, rgba_a(0xffffff, alpha)).corner_radii(px(1.)));
        }
    }
}

/// The faint still dot grid behind the result ("Yours": radius 1.15 px, every 20 px, 7 % white),
/// fading toward the bottom and cleared in an ellipse round the ticket and tiles.
fn paint_still_dots(b: Bounds<gpui::Pixels>, window: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let (ex, ey) = (0.52 * w + 1., 0.36 * h + 1.);
    let mut y = 10.;
    while y < h {
        let v = 1. - sm(0.25, 0.95, y / h);
        let mut x = 10.;
        while x < w {
            let dx = (x - w * 0.5) / ex;
            let dy = (y - h * 0.54) / ey;
            let r = (dx * dx + dy * dy).sqrt();
            let a = 0.07 * v * sm(0.82, 1., r);
            if a > 0.003 {
                window.paint_quad(fill(Bounds { origin: point(px(x0 + x - 1.15), px(y0 + y - 1.15)), size: size(px(2.3), px(2.3)) }, rgba_a(0xffffff, a)).corner_radii(px(1.15)));
            }
            x += 20.;
        }
        y += 20.;
    }
}

/// "14:03 today", "yesterday 14:03" or "Dec 18, 14:03" in the system's time zone.
fn clock_time(unix: u64) -> String {
    let tz = jiff::tz::TimeZone::system();
    let Ok(t) = jiff::Timestamp::from_second(unix as i64) else { return String::new() };
    let z = t.to_zoned(tz.clone());
    let today = jiff::Zoned::now().with_time_zone(tz).date();
    let hm = z.strftime("%H:%M").to_string();
    match (today - z.date()).get_days() {
        0 => format!("{hm} today"),
        1 => format!("yesterday {hm}"),
        _ => format!("{}, {hm}", z.strftime("%b %-d")),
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
    fn stages_follow_the_artifact_thresholds() {
        assert_eq!(stage(&job(State::Queued, None)), 0);
        assert_eq!(stage(&job(State::Running, Some(0.02))), 0);
        assert_eq!(stage(&job(State::Running, Some(0.5))), 1);
        assert_eq!(stage(&job(State::Running, Some(0.8))), 2);
        assert_eq!(stage(&job(State::Downloaded, Some(1.))), 3);
        assert_eq!(stage(&job(State::Done, Some(1.))), 5);
        assert_eq!(caption(&job(State::Running, Some(0.5))), "Getting the picture");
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
