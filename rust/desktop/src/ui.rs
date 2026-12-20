//! The window. Onboarding runs first (once); after it, a rail of four icon tabs (Home, Queue,
//! Vault, Settings) floats at the left edge over one page at a time. The look comes from the locked
//! artifacts (see docs/DESIGN.md and docs/DESKTOP-SCREENS.md); each page lives in its own module.
//! Rendering only reads `StashApp`'s copies; engine calls happen in handlers, background tasks, or
//! the feed task that keeps the job list current.

use crate::bridge::{self, Runner, Settings};
use crate::field::Field;
use crate::gfx;
use crate::home::Home;
use crate::icons;
use crate::onboarding::Onboarding;
use crate::queue::Jobs;
use crate::settings_ui::SettingsUi;
use crate::theme::*;
use crate::vault_ui::VaultUi;
use download_engine::Engine;
use gpui::{
    App, ClickEvent, Context, Div, ElementId, ExternalPaths, FocusHandle, FontWeight, Image, KeyBinding, RenderImage, SharedString, Stateful,
    Subscription, SystemNotification, Window, actions, div, prelude::*, px, svg,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long the feed waits for an engine change before checking again. `wait_changes` returns as
/// soon as something changes (progress is published at most twice a second).
const FEED_WAIT: Duration = Duration::from_millis(700);

actions!(stash, [ShowHome, ShowQueue, ShowVault, ShowSettings, PasteLink, Quit]);

#[cfg(target_os = "macos")]
pub const KEYS: [&str; 6] = ["cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-v", "cmd-q"];
#[cfg(not(target_os = "macos"))]
pub const KEYS: [&str; 6] = ["ctrl-1", "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-v", "ctrl-q"];

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(KEYS[0], ShowHome, None),
        KeyBinding::new(KEYS[1], ShowQueue, None),
        KeyBinding::new(KEYS[2], ShowVault, None),
        KeyBinding::new(KEYS[3], ShowSettings, None),
        KeyBinding::new(KEYS[4], PasteLink, None),
        KeyBinding::new(KEYS[5], Quit, None),
    ]);
}

/// Engine, worker thread and desktop settings, shared by the window and background tasks.
pub struct Core {
    pub engine: Arc<Engine>,
    pub runner: Runner,
    pub settings: Arc<Mutex<Settings>>,
    pub data: PathBuf,
    pub ffmpeg: Option<PathBuf>,
    /// A problem found at startup that did not stop the app (an unreadable settings file).
    pub warning: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    Home,
    Queue,
    Vault,
    Settings,
}

/// Pictures made once on the CPU (see `gfx`), shared by the pages.
pub struct Art {
    pub grain: Arc<RenderImage>,
    pub vignette: Arc<RenderImage>,
    pub patch: Arc<RenderImage>,
    pub disc: Arc<Image>,
    /// The owner's sad open box for an empty Vault (from the Vault artifact).
    pub empty: Arc<Image>,
    balls: HashMap<u32, Arc<RenderImage>>,
    blobs: HashMap<u32, Arc<RenderImage>>,
}

impl Art {
    fn new() -> Art {
        // Onboarding vignette: clear centre to --e (34 % at softness 45), then .35, .75 and black.
        let e = 0.34;
        let vignette = gfx::radial(
            400,
            200,
            &[gfx::Stop(0., [0.; 3], 0.), gfx::Stop(e, [0.; 3], 0.), gfx::Stop(e + (1. - e) * 0.364, [0.; 3], 0.35), gfx::Stop(e + (1. - e) * 0.727, [0.; 3], 0.75), gfx::Stop(1., [0.; 3], 1.)],
        );
        // Text patch behind onboarding labels: radial(closest-side, .88, .72 at 60 %, transparent).
        let patch = gfx::radial(240, 150, &[gfx::Stop(0., [0.; 3], 0.88), gfx::Stop(0.6, [0.; 3], 0.72), gfx::Stop(1., [0.; 3], 0.)]);
        Art {
            grain: gfx::to_render(gfx::grain(140, 7, 0.8 * 0.4)),
            vignette: gfx::to_render(vignette),
            patch: gfx::to_render(patch),
            disc: Arc::new(Image::from_bytes(gpui::ImageFormat::Png, include_bytes!("../assets/disc.png").to_vec())),
            empty: Arc::new(Image::from_bytes(gpui::ImageFormat::Png, include_bytes!("../assets/empty-vault.png").to_vec())),
            balls: HashMap::new(),
            blobs: HashMap::new(),
        }
    }

    /// A lit marble ball in colour `c` (`0xRRGGBB`).
    pub fn ball(&mut self, c: u32) -> Arc<RenderImage> {
        self.balls.entry(c).or_insert_with(|| gfx::to_render(gfx::ball(hex3(c), 96))).clone()
    }

    /// A soft colour blob for the folder posters.
    pub fn blob(&mut self, c: u32) -> Arc<RenderImage> {
        self.blobs.entry(c).or_insert_with(|| gfx::to_render(gfx::blob(hex3(c), 0.68))).clone()
    }
}

pub struct StashApp {
    pub core: Result<Arc<Core>, String>,
    pub tab: Tab,
    pub focus: FocusHandle,
    pub art: Art,
    pub onboarding: Option<Onboarding>,
    pub home: Home,
    pub link: Field,
    pub jobs: Jobs,
    /// Download speed per job, worked out from how fast its size grows (the engine sends none).
    pub speed: HashMap<u64, crate::jobpage::Speed>,
    /// Thumbnails fetched for links pasted on Home, by URL: the only real pictures the app has.
    pub thumbs: HashMap<String, Arc<Image>>,
    pub queue: crate::queue_ui::QueueUi,
    pub vault: VaultUi,
    pub settings_ui: SettingsUi,
    pub toast: Option<(SharedString, bool, Instant)>,
    /// The arrow's height on the onboarding frame, kept for handlers.
    pub onboarding_cy: f32,
    _subs: Vec<Subscription>,
}

impl StashApp {
    pub fn new(core: Result<Arc<Core>, String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let link = Field::new(cx.focus_handle());
        let subs = vec![cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.check_clipboard(cx);
            }
        })];
        if let Ok(core) = &core {
            let engine = core.engine.clone();
            cx.spawn(async move |this, cx| {
                let mut rev = 0;
                let mut first = true;
                loop {
                    let e = engine.clone();
                    let changes = cx.background_spawn(async move { e.wait_changes(rev, FEED_WAIT) }).await;
                    let news = first || changes.full || changes.rev != rev || !changes.jobs.is_empty() || !changes.removed.is_empty();
                    first = false;
                    rev = changes.rev;
                    let alive = if news { this.update(cx, |app, cx| app.feed(changes, cx)).is_ok() } else { this.update(cx, |_, _| ()).is_ok() };
                    if !alive {
                        break; // window closed
                    }
                    cx.background_executor().timer(Duration::from_millis(60)).await;
                }
            })
            .detach();
        }
        let toast = core.as_ref().ok().and_then(|c| c.warning.clone()).map(|w| (w.into(), true, Instant::now()));
        let onboarded = core.as_ref().map(|c| c.settings.lock().unwrap().onboarded).unwrap_or(true);
        let draft = core.as_ref().map(|c| c.engine.prefs()).unwrap_or_default();
        let mut app = StashApp {
            core,
            tab: Tab::Home,
            focus,
            art: Art::new(),
            onboarding: None,
            home: Home::new(draft),
            link,
            jobs: Jobs::default(),
            speed: HashMap::new(),
            thumbs: HashMap::new(),
            queue: Default::default(),
            vault: VaultUi::default(),
            settings_ui: SettingsUi::default(),
            toast,
            onboarding_cy: 0.,
            _subs: subs,
        };
        if !onboarded {
            app.onboarding = Some(Onboarding::new(app.reduce_motion()));
            app.focus.focus(window, cx);
        } else {
            app.link.focus.focus(window, cx);
        }
        app.check_clipboard(cx);
        app
    }

    fn feed(&mut self, changes: download_engine::jobs::Changes, cx: &mut Context<Self>) {
        let now = Instant::now();
        for j in &changes.jobs {
            self.speed.entry(j.id).or_default().sample(j.state, j.bytes, now);
        }
        let finished = self.jobs.apply(changes);
        let (notify_done, notify_fail) = self
            .core
            .as_ref()
            .map(|c| {
                let s = c.settings.lock().unwrap();
                (s.notify_done, s.notify_fail)
            })
            .unwrap_or((true, true));
        for f in &finished {
            if (f.error.is_none() && notify_done) || (f.error.is_some() && notify_fail) {
                cx.show_system_notification(SystemNotification {
                    tag: format!("stash-{}", f.tag).into(),
                    title: f.title.clone().into(),
                    body: f.error.clone().unwrap_or_else(|| "Saved".into()).into(),
                    actions: vec![],
                });
            }
        }
        self.queue.on_feed(&self.jobs, now);
        if !finished.is_empty() || self.tab == Tab::Vault {
            self.refresh_vault(cx);
        }
        cx.notify();
    }

    pub fn show(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.onboarding.is_some() {
            return;
        }
        if tab != self.tab {
            self.toast = None;
            self.vault.close_overlays();
            if tab == Tab::Vault {
                self.vault.appear = Some(Instant::now());
            }
        }
        self.tab = tab;
        if tab == Tab::Vault {
            self.refresh_vault(cx);
        }
        if tab == Tab::Home {
            self.link.focus.focus(window, cx);
            self.check_clipboard(cx);
        } else {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    pub fn reduce_motion(&self) -> bool {
        self.core.as_ref().is_ok_and(|c| c.settings.lock().unwrap().reduce_motion)
    }

    pub fn out_dir(&self) -> Option<PathBuf> {
        self.core.as_ref().ok().map(|c| c.settings.lock().unwrap().out_dir.clone())
    }

    pub fn say(&mut self, msg: impl Into<SharedString>, bad: bool) {
        self.toast = Some((msg.into(), bad, Instant::now()));
    }

    pub fn set_settings(&mut self, f: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        let mut s = core.settings.lock().unwrap();
        let before = s.workers;
        f(&mut s);
        let more = s.workers > before;
        let saved = s.save(&core.data);
        drop(s);
        if let Err(e) = saved {
            self.say(e, true);
        }
        if more {
            core.runner.kick();
        }
        cx.notify();
    }

    pub fn set_prefs(&mut self, f: impl FnOnce(&mut download_engine::Options), cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        let mut o = core.engine.prefs();
        f(&mut o);
        match core.engine.set_prefs(o.clone()) {
            Ok(()) => self.home.draft = o,
            Err(e) => self.say(e, true),
        }
        cx.notify();
    }

    /// The system folder picker (GPUI's native dialog: the XDG portal on Linux, NSOpenPanel on
    /// macOS, IFileDialog on Windows). `then` gets the chosen folder.
    pub fn pick_folder(&mut self, then: impl FnOnce(&mut StashApp, PathBuf, &mut Context<StashApp>) + 'static, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("Save here".into()) });
        cx.spawn(async move |this, cx| {
            let picked = rx.await;
            let _ = this.update(cx, |app, cx| match picked {
                Ok(Ok(Some(paths))) => {
                    if let Some(p) = paths.into_iter().next() {
                        then(app, p, cx);
                    }
                }
                Ok(Err(e)) => {
                    app.say(format!("Could not open the folder picker: {e}"), true);
                    cx.notify();
                }
                _ => {} // cancelled
            });
        })
        .detach();
    }

    pub fn import(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let (Ok(core), Some(out)) = (self.core.clone(), self.out_dir()) else { return };
        cx.spawn(async move |this, cx| {
            let results = cx.background_spawn(async move { paths.iter().map(|p| bridge::import_file(&core.engine, p, &out)).collect::<Vec<_>>() }).await;
            let failed: Vec<String> = results.iter().filter_map(|r| r.as_ref().err().cloned()).collect();
            let _ = this.update(cx, |app, cx| {
                let saved = results.len() - failed.len();
                match failed.first() {
                    Some(e) => app.say(e.clone(), true),
                    None => app.say(format!("Saved {saved} file{} to the Vault", if saved == 1 { "" } else { "s" }), false),
                }
                app.refresh_vault(cx);
                cx.notify();
            });
        })
        .detach();
    }

    // ---- the rail: the onboarding desktop frame's upright tab bar ----

    fn rail(&self, h: f32, cx: &mut Context<Self>) -> Div {
        let badge = self.jobs.badge();
        let item = |tab: Tab, icon: &str, id: &'static str, n: usize, cx: &mut Context<Self>| {
            let on = self.tab == tab;
            let name = match tab {
                Tab::Home => "Home".to_string(),
                Tab::Queue if n > 0 => format!("Queue, {n} in the queue"),
                Tab::Queue => "Queue".to_string(),
                Tab::Vault => "Vault".to_string(),
                Tab::Settings => "Settings".to_string(),
            };
            let key = match tab {
                Tab::Home => KEYS[0],
                Tab::Queue => KEYS[1],
                Tab::Vault => KEYS[2],
                Tab::Settings => KEYS[3],
            };
            div()
                .id(id)
                .role(gpui::Role::Tab)
                .aria_label(name)
                .aria_keyshortcuts(key)
                .relative()
                .size(px(48.))
                .rounded(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(on, |d| d.bg(rgb(S3)))
                .child(svg().path(icons::path(icon)).size(px(20.)).text_color(rgb(if on { TEXT } else { T3 })))
                .when(n > 0, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(4.))
                            .right(px(3.))
                            .min_w(px(16.))
                            .h(px(16.))
                            .px(px(4.))
                            .rounded(px(8.))
                            .bg(rgb(RED))
                            .shadow(vec![drop_shadow(rgb(S1), 0., 0., 2.)])
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0xffffff))
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(n.to_string()),
                    )
                })
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.show(tab, window, cx)))
        };
        div()
            .absolute()
            .left(px(8.))
            .top(px((h / 2. - 106.).max(8.)))
            .w(px(56.))
            .h(px(212.))
            .p(px(4.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .rounded(px(28.))
            .bg(rgb(S2))
            .shadow(vec![hairline(rgba_a(0xffffff, 0.05))])
            .child(item(Tab::Home, "home", "tab-home", 0, cx))
            .child(item(Tab::Queue, "queue", "tab-queue", badge, cx))
            .child(item(Tab::Vault, "vault", "tab-vault", 0, cx))
            .child(item(Tab::Settings, "settings", "tab-settings", 0, cx))
    }
}

// ---- small building blocks shared by the pages ----

/// A round icon button (`.rb`): #232323 disc with a line icon.
pub fn round(id: impl Into<ElementId>, icon: &str, label: &str, size: f32) -> Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label.to_string())
        .size(px(size))
        .flex_none()
        .rounded(px(size / 2.))
        .bg(rgb(S3))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x2a2a2a)))
        .child(svg().path(icons::path(icon)).size(px(18.)).text_color(rgb(TEXT)))
}

/// A text pill button (`.rb` with a label, `.act`).
pub fn pill(id: impl Into<ElementId>, label: impl Into<SharedString>, h: f32) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(h))
        .px(px(if h >= 40. { 14. } else { 10. }))
        .flex_none()
        .rounded(px(h / 2.))
        .bg(rgb(S3))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .text_size(px(if h >= 40. { 12.5 } else { 12. }))
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x2a2a2a)))
        .child(label.into())
}

/// The white primary button.
pub fn white(id: impl Into<ElementId>, label: impl Into<SharedString>, h: f32) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(h))
        .px(px(18.))
        .rounded(px(h / 2.))
        .bg(rgb(TEXT))
        .text_color(rgb(INK))
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.opacity(0.92))
        .child(label.into())
}

/// The mono section label (`.sec`): 10 px, upper case.
pub fn sec_label(text: impl Into<SharedString>) -> Div {
    div().font_family(MONO).text_size(px(10.)).text_color(rgb(T3)).font_weight(FontWeight::MEDIUM).child(text.into().to_uppercase())
}

pub fn icon(name: &str, size: f32, c: u32) -> gpui::Svg {
    svg().path(icons::path(name)).size(px(size)).flex_none().text_color(rgb(c))
}

pub fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n).collect::<String>()) }
}

impl Render for StashApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let (w, h) = (f32::from(size.width), f32::from(size.height));
        let base = div()
            .id("root")
            .key_context("Stash")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(S1))
            .text_color(rgb(TEXT))
            .font_family(SANS)
            .text_size(px(14.))
            .on_action(cx.listener(|this, _: &ShowHome, w, cx| this.show(Tab::Home, w, cx)))
            .on_action(cx.listener(|this, _: &ShowQueue, w, cx| this.show(Tab::Queue, w, cx)))
            .on_action(cx.listener(|this, _: &ShowVault, w, cx| this.show(Tab::Vault, w, cx)))
            .on_action(cx.listener(|this, _: &ShowSettings, w, cx| this.show(Tab::Settings, w, cx)))
            .on_action(cx.listener(|this, _: &PasteLink, w, cx| this.paste(w, cx)))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()));
        if let Err(e) = self.core.as_ref() {
            return base.flex().items_center().justify_center().child(
                div()
                    .max_w(px(520.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(div().text_size(px(20.)).font_weight(FontWeight::SEMIBOLD).child("stash could not start"))
                    .child(div().text_color(rgb(RED_SOFT)).child(e.clone())),
            );
        }
        if self.onboarding.is_some() {
            return base.child(self.render_onboarding(w, h, window, cx));
        }
        let page = match self.tab {
            Tab::Home => self.page_home(w, h, window, cx),
            Tab::Queue => self.page_queue(w, h, window, cx),
            Tab::Vault => self.page_vault(w, h, window, cx),
            Tab::Settings => self.page_settings(w, h, cx),
        };
        // A toast stays 4 s.
        if let Some((_, _, at)) = &self.toast {
            let left = Duration::from_secs(4).saturating_sub(at.elapsed());
            if left.is_zero() {
                self.toast = None;
            } else {
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(left).await;
                    let _ = this.update(cx, |_, cx| cx.notify());
                })
                .detach();
            }
        }
        let toast = self.toast.clone();
        let overlay = self.vault_overlay(w, h, window, cx);
        base.on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.import(paths.paths().to_vec(), cx)))
            .child(page)
            .child(self.rail(h, cx))
            .children(overlay)
            .when_some(toast, |d, (msg, bad, _)| {
                d.child(
                    div().absolute().left(px(0.)).right(px(0.)).bottom(px(28.)).flex().justify_center().child(
                        div()
                            .id("toast")
                            .max_w(px(520.))
                            .px(px(14.))
                            .py(px(9.))
                            .rounded(px(99.))
                            .bg(rgb(if bad { 0x2a1513 } else { TEXT }))
                            .text_color(rgb(if bad { RED_SOFT } else { INK }))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .child(msg)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.toast = None;
                                cx.notify();
                            })),
                    ),
                )
            })
    }
}
