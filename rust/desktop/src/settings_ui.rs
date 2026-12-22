//! Settings (artifact `settings`, "decided"): grouped cards with a small label above each, rows with
//! an icon tile, a title and one line under it. Downloads at once is a stepper (default 3) and
//! really sets how many worker threads download. The base folder defaults to Downloads/Stash and
//! changes through the system folder picker; quality and audio go to the engine's preferences.
//! Choices are made in a dialog in the middle of the window, as is the one question the app asks by
//! itself: where to save when the folder can no longer be opened.
//! Rows the desktop has nothing real behind (Wi-Fi only, battery, tab bar style) are left out.

use crate::grow::Grow;
use crate::bridge::MAX_WORKERS;
use crate::queue_ui::RAIL;
use crate::theme::*;
use crate::queue::Act;
use crate::ui::{Tap, StashApp, Tab, icon};
use crate::vault_sheets::dialog;
use stash_engine::jobs::Kind;
use stash_engine::{ErrorCode, Mode, State, extract};
use gpui::{ClickEvent, Context, Div, FontWeight, Stateful, Task, Window, div, prelude::*, px};
use std::path::{Path, PathBuf};
use std::time::Instant;

const COFFEE_URL: &str = "https://buymeacoffee.com/gmohikshitg";
const REPO_URL: &str = "https://github.com/psycocodes/stash";
/// The card shows once, after this many saves.
const COFFEE_SAVES: usize = 50;

fn coffee_due(saves: usize, answered: bool) -> bool {
    saves >= COFFEE_SAVES && !answered
}

/// What a dialog asks.
#[derive(Clone, Copy)]
pub enum Pick {
    Quality,
    Mode,
    Base,
    /// The folder stash saves to can no longer be opened.
    Lost,
}

pub struct Asking {
    what: Pick,
    opened: Instant,
    closing: Option<Instant>,
    grow: Grow,
}

/// The lost folder is asked about once, until nothing is failed for it any more.
pub fn ask_about_folder(newly_lost: bool, any_lost: bool, asked: &mut bool) -> bool {
    *asked &= any_lost;
    let ask = newly_lost && !*asked;
    *asked |= ask;
    ask
}

#[derive(Default)]
pub struct SettingsUi {
    pub ask: Option<Asking>,
    pub asked_lost: bool,
    /// Bytes in the base folder, measured in the background.
    pub space: Option<(std::path::PathBuf, u64)>,
    space_task: Option<Task<()>>,
    pub toggled: std::collections::HashMap<&'static str, Instant>,
}

fn dir_size(p: &Path, depth: usize) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_file() => m.len(),
            Ok(m) if m.is_dir() && depth < 8 => dir_size(&e.path(), depth + 1),
            _ => 0,
        })
        .sum()
}

pub fn quality_label(h: Option<u32>) -> String {
    match h {
        None => "Best, no limit".into(),
        Some(h) => format!("Best, up to {h}p"),
    }
}

impl StashApp {
    fn toggle_view(&self, key: &'static str, on: bool) -> Div {
        let k = self.settings_ui.toggled.get(key).map(|t| (t.elapsed().as_secs_f32() / 0.25).min(1.)).unwrap_or(1.);
        let k = if self.reduce_motion() { 1. } else { ease_in(k) };
        let x = if on { 3. + 16. * k } else { 19. - 16. * k };
        div()
            .w(px(42.))
            .h(px(26.))
            .flex_none()
            .rounded(px(13.))
            .relative()
            .bg(rgb(if on { TEXT } else { 0x2a2a2a }))
            .child(div().absolute().top(px(3.)).left(px(x)).size(px(20.)).rounded(px(10.)).bg(rgb(if on { 0x111111 } else { 0x8a8a8a })))
    }

    pub fn page_settings(&mut self, w: f32, _h: f32, cx: &mut Context<Self>) -> Div {
        let Ok(core) = self.core.clone() else { return div() };
        let prefs = self.jobs.prefs.clone();
        let s = core.settings.lock().unwrap().clone();
        if self.settings_ui.space.as_ref().is_none_or(|(p, _)| *p != s.out_dir) && self.settings_ui.space_task.is_none() {
            let dir = s.out_dir.clone();
            self.settings_ui.space_task = Some(cx.spawn(async move |this, cx| {
                let d2 = dir.clone();
                let n = cx.background_spawn(async move { dir_size(&d2, 0) }).await;
                let _ = this.update(cx, |app, cx| {
                    app.settings_ui.space = Some((dir, n));
                    app.settings_ui.space_task = None;
                    cx.notify();
                });
            }));
        }
        let col_w = (w - RAIL - 40.).min(620.);
        let workers = s.workers;
        let stepper = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(99.))
            .bg(rgb(S3))
            .flex_none()
            .child(step_btn("w-less", "−").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_settings(|s| s.workers = workers.saturating_sub(1).max(1), cx))))
            .child(div().min_w(px(22.)).text_center().font_family(MONO).font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child(workers.to_string()))
            .child(step_btn("w-more", "+").on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_settings(|s| s.workers = (workers + 1).min(MAX_WORKERS), cx))));
        let warn = (workers > 5).then(|| "More than 5 at once can make your computer warm and slow, and some sites slow you down.");
        let ask = |what: Pick| move |this: &mut StashApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<StashApp>| this.ask(what, cx);
        let chev = || div().text_size(px(18.)).text_color(rgb(T3)).child("›");
        let rules = core.engine.folders().folders.iter().filter(|f| f.rule.is_some()).count();
        let out = s.out_dir.clone();
        let is_default = out == crate::bridge::default_out_dir();
        let space = self.settings_ui.space.as_ref().map(|(_, n)| crate::queue::bytes(*n)).unwrap_or_else(|| "Measuring…".into());
        let ffmpeg = core.ffmpeg.is_some();
        let data = core.data.clone();
        let toggle = |this: &StashApp, key: &'static str, on: bool| this.toggle_view(key, on);
        let mut downloads = vec![row("dl-once", "home", "At once", "How many download at the same time", Some(stepper)).into_any()];
        if let Some(w_) = warn {
            downloads.push(div().px(px(12.)).pb(px(10.)).text_size(px(11.5)).text_color(rgb(0xffb36e)).child(w_).into_any());
        }
        downloads.push(row("dl-quality", "quality", "Video quality", &quality_label(prefs.max_height), Some(chev())).cursor_pointer().on_tap(cx.listener(ask(Pick::Quality))).into_any());
        downloads.push(
            row("dl-mode", "music", "Saves as", if prefs.mode == Mode::Audio { "Audio only (M4A or the site's own audio)" } else { "Video with its sound" }, Some(chev()))
                .cursor_pointer()
                .on_tap(cx.listener(ask(Pick::Mode)))
                .into_any(),
        );
        downloads.extend([
            row("dl-subs", "subs", "Subtitles", "Keep subtitle tracks as files beside the video", Some(toggle(self, "subs", prefs.subtitles)))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings_ui.toggled.insert("subs", Instant::now());
                    this.set_prefs(|o| o.subtitles = !o.subtitles, cx)
                }))
                .into_any(),
            row(
                "dl-compat",
                "quality",
                "Plays everywhere",
                if ffmpeg { "Turn files into H.264 + AAC (uses ffmpeg)" } else { "Needs ffmpeg on this computer" },
                Some(toggle(self, "compat", prefs.compat)),
            )
            .cursor_pointer()
            .on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.settings_ui.toggled.insert("compat", Instant::now());
                this.set_prefs(|o| o.compat = !o.compat, cx)
            }))
            .into_any(),
        ]);
        let saving = vec![
            row("sv-base", "folder", "Base folder", &format!("{}{}", out.display(), if is_default { " · default" } else { "" }), Some(chev()))
                .cursor_pointer()
                .on_tap(cx.listener(ask(Pick::Base)))
                .into_any(),
            row("sv-rules", "rule", "Folder rules", &format!("{rules} rule{} · where each site goes", if rules == 1 { "" } else { "s" }), Some(chev()))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.show(Tab::Vault, window, cx);
                    this.open_rules(window, cx);
                }))
                .into_any(),
            row("sv-rows", "clock", "Finished rows in the Queue", "Stay until you clear them · the files are never touched", None).into_any(),
        ];
        let notify = vec![
            row("n-done", "ok", "When a download finishes", "A notification with its name", Some(toggle(self, "done", s.notify_done)))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings_ui.toggled.insert("done", Instant::now());
                    this.set_settings(|s| s.notify_done = !s.notify_done, cx)
                }))
                .into_any(),
            row("n-fail", "err", "When something fails", "Says why in plain words", Some(toggle(self, "fail", s.notify_fail)))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings_ui.toggled.insert("fail", Instant::now());
                    this.set_settings(|s| s.notify_fail = !s.notify_fail, cx)
                }))
                .into_any(),
        ];
        let look = vec![
            row("lf-sound", "sound", "Sounds", "Soft clicks, and a sound when something is stashed, saved or stuck", Some(toggle(self, "sounds", s.sounds)))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings_ui.toggled.insert("sounds", Instant::now());
                    this.set_settings(|s| s.sounds = !s.sounds, cx)
                }))
                .into_any(),
            row("lf-motion", "motion", "Less motion", "Turns every animation off", Some(toggle(self, "motion", s.reduce_motion)))
                .cursor_pointer()
                .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings_ui.toggled.insert("motion", Instant::now());
                    this.set_settings(|s| s.reduce_motion = !s.reduce_motion, cx)
                }))
                .into_any(),
        ];
        let privacy = vec![row("pv-local", "lock", "Everything stays on this computer", "No account, nothing sent anywhere but the site", None).into_any()];
        let storage = vec![
            row("st-space", "disk", "Space used", &format!("{space} in {}", out.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), Some(chev()))
                .cursor_pointer()
                .on_tap(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    let _ = std::fs::create_dir_all(&out);
                    cx.open_with_system(&out)
                }))
                .into_any(),
            row("st-data", "engine", "App data", &data.display().to_string(), Some(chev())).cursor_pointer().on_tap(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_with_system(&data))).into_any(),
        ];
        let about = vec![
            row("ab-version", "info", "Version", &format!("stash {} · desktop", env!("CARGO_PKG_VERSION")), None).into_any(),
            row("ab-engine", "engine", "Engine", &format!("{} · {} sites · runs on this computer", stash_engine::VERSION, extract::SITES.len()), None).into_any(),
            row("ab-licenses", "doc", "Licenses", "Geist, Geist Mono and Bricolage Grotesque (SIL OFL 1.1), GPUI (Apache-2.0)", None).into_any(),
            row("ab-github", "link", "GitHub", "The source, and what is new", Some(chev())).cursor_pointer().on_tap(cx.listener(|_, _: &ClickEvent, _, cx| cx.open_url(REPO_URL))).into_any(),
            row("ab-coffee", "mug", "Buy me a coffee", "stash is free. Tips keep it going.", Some(chev())).cursor_pointer().on_tap(cx.listener(|_, _: &ClickEvent, _, cx| cx.open_url(COFFEE_URL))).into_any(),
        ];
        let downloads_group = group("DOWNLOADS", downloads);
        div().size_full().flex().justify_center().pl(px(72.)).child(
            div()
                .id("settings-scroll")
                .w(px(col_w))
                .h_full()
                .overflow_y_scroll()
                .pt(px(16.))
                .pb(px(48.))
                .child(div().mt(px(6.)).mb(px(8.)).text_size(px(26.)).font_weight(FontWeight::SEMIBOLD).child("Settings"))
                .child(downloads_group)
                .child(group("SAVING", saving))
                .child(group("NOTIFICATIONS", notify))
                .child(group("LOOK & FEEL", look))
                .child(group("PRIVACY", privacy))
                .child(group("STORAGE", storage))
                .child(group("ABOUT", about)),
        )
    }
}

impl StashApp {
    pub fn ask(&mut self, what: Pick, cx: &mut Context<Self>) {
        self.settings_ui.ask = Some(Asking { what, opened: Instant::now(), closing: None, grow: Grow::default() });
        cx.notify();
    }

    pub fn close_ask(&mut self, cx: &mut Context<Self>) {
        if self.reduce_motion() {
            self.settings_ui.ask = None;
        } else if let Some(a) = &mut self.settings_ui.ask {
            a.closing.get_or_insert_with(Instant::now);
        }
        cx.notify();
    }

    /// The new place to save to, after the old one was lost: everything it stopped starts again.
    pub fn folder_chosen(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.set_settings(|s| s.out_dir = folder, cx);
        self.vault.rel.clear();
        let lost: Vec<u64> = self.jobs.jobs.values().filter(|j| j.state == State::Failed && j.error_code == Some(ErrorCode::FolderLost)).map(|j| j.id).collect();
        for id in lost {
            self.act(id, Act::Retry, cx);
        }
    }

    pub fn ask_overlay(&mut self, w: f32, h: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        if self.settings_ui.ask.as_ref().is_some_and(|a| a.closing.is_some_and(|at| at.elapsed().as_secs_f32() >= 0.26)) {
            self.settings_ui.ask = None;
        }
        let Asking { what, opened, closing, .. } = *self.settings_ui.ask.as_ref()?;
        let core = self.core.clone().ok()?;
        let prefs = self.jobs.prefs.clone();
        let heading = |title: &str, note: &str| {
            div()
                .px(px(6.))
                .pt(px(6.))
                .mb(px(14.))
                .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).child(title.to_string()))
                .child(div().mt(px(4.)).text_size(px(12.5)).text_color(rgb(T3)).child(note.to_string()))
        };
        // One choice among a few: picking it saves it and closes the dialog.
        let option = |i: usize, title: &str, sub: &str, on: bool, set: Box<dyn Fn(&mut stash_engine::Options)>, cx: &mut Context<Self>| {
            choice(("pick", i), None, title, sub, on, if on { "✓" } else { "" }).on_tap(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_prefs(|o| set(o), cx);
                this.close_ask(cx);
            }))
        };
        let mut foot = None;
        let (head, body) = match what {
            Pick::Quality => {
                let mut body = div();
                for (i, h) in [None, Some(2160), Some(1440), Some(1080), Some(720), Some(480)].into_iter().enumerate() {
                    let name = h.map_or("Best".to_string(), |h| format!("{h}p"));
                    body = body.child(option(i, &name, &quality_label(h), prefs.max_height == h, Box::new(move |o| o.max_height = h), cx));
                }
                (heading("Video quality", "The most stash saves. A smaller limit means smaller files."), body)
            }
            Pick::Mode => {
                let mut body = div();
                for (i, (mode, title, sub)) in [(Mode::Video, "Video", "Video with its sound"), (Mode::Audio, "Audio only", "M4A or the site's own audio")].into_iter().enumerate() {
                    body = body.child(option(i, title, sub, prefs.mode == mode, Box::new(move |o| o.mode = mode), cx));
                }
                (heading("Saves as", "What new downloads are saved as."), body)
            }
            Pick::Base => {
                let out = core.settings.lock().unwrap().out_dir.clone();
                let place = if out == crate::bridge::default_out_dir() { "Default · on this computer" } else { "On this computer" };
                let body = div()
                    .child(choice(("base", 0), Some("folder"), &out.display().to_string(), place, true, "✓"))
                    .child(choice(("base", 1), Some("folder"), "Choose another folder…", "Opens your system's folder picker", false, "›").on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.pick_folder(
                            |app, p, cx| {
                                app.folder_chosen(p, cx);
                                app.close_ask(cx);
                                app.say("New downloads save there", false);
                            },
                            cx,
                        )
                    })))
                    .child(div().mt(px(10.)).mx(px(4.)).text_size(px(11.5)).text_color(rgb(T3)).child("Changing it only affects new downloads. What you already have stays where it is."));
                (heading("Base folder", "Everything stash saves goes in here. Folder rules sort it into folders inside."), body)
            }
            Pick::Lost => {
                let words = crate::queue::trouble(Some(ErrorCode::FolderLost));
                let pill = |id: &'static str, label: &'static str| div().id(id).role(gpui::Role::Button).h(px(34.)).px(px(16.)).flex().items_center().rounded(px(17.)).text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).cursor_pointer().child(label);
                foot = Some(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(8.))
                        .child(pill("lost-later", "Not now").bg(rgb(0x1d1d1d)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| this.close_ask(cx))))
                        .child(pill("lost-choose", "Choose folder").bg(rgb(TEXT)).text_color(rgb(INK)).on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.pick_folder(
                                |app, p, cx| {
                                    app.folder_chosen(p, cx);
                                    app.close_ask(cx);
                                },
                                cx,
                            )
                        }))),
                );
                (heading(words.row, words.page), div())
            }
        };
        let still = self.reduce_motion();
        let grow = &mut self.settings_ui.ask.as_mut()?.grow;
        let (veil, panel) = dialog(w, h, opened, closing, still, window, grow, head, body, foot);
        let panel = panel.bg(rgb(0x181818)).on_click(|_, _, cx| cx.stop_propagation());
        Some(veil.on_tap(cx.listener(|this, _: &ClickEvent, _, cx| this.close_ask(cx))).child(panel))
    }
}

/// A row in a dialog: a title, one line under it, and a mark on the right.
fn choice(id: (&'static str, usize), ic: Option<&str>, title: &str, sub: &str, on: bool, mark: &str) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(11.))
        .min_h(px(52.))
        .rounded(px(16.))
        .when(on, |d| d.bg(rgb(0x222222)))
        .cursor_pointer()
        .children(ic.map(|ic| div().size(px(30.)).flex_none().rounded(px(10.)).bg(rgb(0x1f1f1f)).flex().items_center().justify_center().child(icon(ic, 16., T2))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_size(px(14.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).truncate().child(title.to_string()))
                .child(div().text_size(px(11.5)).line_height(px(15.)).text_color(rgb(T3)).truncate().child(sub.to_string())),
        )
        .child(div().flex_none().text_size(px(18.)).text_color(rgb(T3)).child(mark.to_string()))
}

impl StashApp {
    /// Once, on Home above the bar; either button puts it away for good.
    pub fn coffee_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        // shortcut: saves are counted from the history, so clearing it delays the card; keep a count if that matters.
        let saves = self.jobs.jobs.values().filter(|j| j.kind == Kind::Download && j.state == State::Done).count();
        let answered = self.core.as_ref().ok()?.settings.lock().unwrap().coffee_answered;
        if !coffee_due(saves, answered) {
            return None;
        }
        let button = |id: &'static str, label: &'static str, bg: u32, c: u32| div().id(id).role(gpui::Role::Button).tab_index(0).h(px(40.)).px(px(16.)).flex_none().flex().items_center().rounded(px(20.)).bg(rgb(bg)).text_color(rgb(c)).text_size(px(14.)).font_weight(FontWeight::MEDIUM).cursor_pointer().child(label);
        let answer = |open: bool| {
            move |this: &mut StashApp, _: &ClickEvent, _: &mut gpui::Window, cx: &mut Context<StashApp>| {
                if open {
                    cx.open_url(COFFEE_URL);
                }
                this.set_settings(|s| s.coffee_answered = true, cx);
            }
        };
        Some(
            div()
                .pl(px(18.))
                .pr(px(12.))
                .py(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(24.))
                .bg(rgb(S2))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(format!("{saves} saves with stash")))
                        .child(div().text_size(px(13.)).text_color(rgb(T2)).child("It is free. A coffee keeps it going.")),
                )
                .child(button("coffee-no", "Not now", S3, TEXT).on_tap(cx.listener(answer(false))))
                .child(button("coffee-yes", "Buy me a coffee", TEXT, INK).on_tap(cx.listener(answer(true)))),
        )
    }
}

fn step_btn(id: &'static str, label: &str) -> Stateful<Div> {
    div().id(id).size(px(28.)).rounded(px(14.)).flex().items_center().justify_center().text_size(px(16.)).cursor_pointer().hover(|s| s.bg(rgb(0x2e2e2e))).child(label.to_string())
}

/// A settings row: icon tile, title, one line, the control on the right.
fn row(id: &'static str, ic: &str, title: &str, sub: &str, right: Option<Div>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(12.))
        .min_h(px(52.))
        .child(div().size(px(30.)).flex_none().rounded(px(10.)).bg(rgb(0x1f1f1f)).flex().items_center().justify_center().child(icon(ic, 16., T2)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_size(px(14.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).child(title.to_string()))
                .child(div().text_size(px(11.5)).line_height(px(15.)).text_color(rgb(T3)).truncate().child(sub.to_string())),
        )
        .children(right)
}

/// A group: the mono label, then its rows in one rounded card with hairlines between them.
fn group(label: &str, rows: Vec<gpui::AnyElement>) -> Div {
    let mut card = div().rounded(px(20.)).bg(rgb(S2)).overflow_hidden();
    for (i, r) in rows.into_iter().enumerate() {
        card = card.child(div().when(i > 0, |d| d.border_t_1().border_color(rgba_a(0xffffff, 0.04))).child(r));
    }
    div()
        .mt(px(16.))
        .child(div().ml(px(6.)).mb(px(6.)).font_family(MONO).text_size(px(10.)).font_weight(FontWeight::MEDIUM).text_color(rgb(T3)).child(label.to_string()))
        .child(card)
}

#[cfg(test)]
mod tests {
    #[test]
    fn quality_reads_like_the_artifact() {
        assert_eq!(super::quality_label(Some(1080)), "Best, up to 1080p");
        assert_eq!(super::quality_label(None), "Best, no limit");
    }

    #[test]
    fn the_lost_folder_is_asked_about_once() {
        use super::ask_about_folder;
        let mut asked = false;
        assert!(ask_about_folder(true, true, &mut asked));
        assert!(!ask_about_folder(true, true, &mut asked), "a second job failing the same way");
        assert!(!ask_about_folder(false, false, &mut asked));
        assert!(ask_about_folder(true, true, &mut asked), "lost again after it was put right");
    }

    #[test]
    fn the_coffee_card_waits_for_fifty_saves() {
        use super::coffee_due;
        assert!(!coffee_due(49, false));
        assert!(coffee_due(50, false));
        assert!(!coffee_due(50, true), "answered once");
    }
}
