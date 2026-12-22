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
use crate::news::News;
use crate::onboarding::Onboarding;
use crate::queue::Jobs;
use crate::rail::Rail;
use crate::settings_ui::{Pick, SettingsUi, ask_about_folder};
use crate::theme::*;
use crate::vault_ui::VaultUi;
use stash_engine::jobs::Kind;
use stash_engine::{Engine, ErrorCode, State};
use gpui::{
    App, ClickEvent, Context, Div, ElementId, ExternalPaths, FocusHandle, FontWeight, Image, ImageFormat, KeyBinding, RenderImage, SharedString, Stateful,
    MouseButton, MouseMoveEvent, MouseUpEvent, Subscription, SystemNotification, Window, actions, div, prelude::*, px, svg,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long the feed waits for an engine change before checking again. `wait_changes` returns as
/// soon as something changes (progress is published at most twice a second).
const FEED_WAIT: Duration = Duration::from_millis(700);

actions!(stash, [ShowHome, ShowQueue, ShowVault, ShowSettings, PasteLink, Quit, FocusNext, FocusPrev]);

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
        // GPUI moves no focus on its own.
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrev, None),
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
    balls: HashMap<u32, Arc<RenderImage>>,
    blobs: HashMap<u32, Arc<RenderImage>>,
    blurred: HashMap<String, Option<Arc<RenderImage>>>,
    meshes: HashMap<(u32, u32), Arc<RenderImage>>,
    papers: HashMap<(u32, u32), Arc<RenderImage>>,
    marbles: HashMap<(String, u32), Option<Arc<RenderImage>>>,
    /// Pictures no longer cached, to be taken out of the GPU's atlas at the next frame.
    pub dropped: Vec<Arc<RenderImage>>,
}

impl Art {
    fn new() -> Art {
        Art {
            grain: gfx::to_render(gfx::grain(140, 140, 7, 0.8 * 0.4)),
            balls: HashMap::new(),
            blobs: HashMap::new(),
            blurred: HashMap::new(),
            meshes: HashMap::new(),
            papers: HashMap::new(),
            marbles: HashMap::new(),
            dropped: vec![],
        }
    }

    /// A lit marble ball in colour `c` (`0xRRGGBB`).
    pub fn ball(&mut self, c: u32) -> Arc<RenderImage> {
        self.balls.entry(c).or_insert_with(|| gfx::to_render(gfx::ball(hex3(c), 96))).clone()
    }

    /// The blurred, darkened form of the thumbnail fetched for `url`.
    pub fn blurred(&mut self, url: &str, thumb: &Image) -> Option<Arc<RenderImage>> {
        self.blurred.entry(url.to_string()).or_insert_with(|| gfx::blurred(&thumb.bytes).map(gfx::to_render)).clone()
    }

    /// The halftone for a card of this size, at 2x for sharp screens.
    pub fn mesh(&mut self, w: f32, h: f32) -> Arc<RenderImage> {
        let size = (w.round() as u32, h.round() as u32);
        if self.meshes.len() > 8 {
            self.dropped.extend(self.meshes.drain().map(|m| m.1)); // a window being resized makes a new size every frame
        }
        self.meshes.entry(size).or_insert_with(|| gfx::to_render(gfx::mesh(size.0, size.1, 2))).clone()
    }

    /// Paper grain for the picture on a ticket, `w` by `h`.
    pub fn paper(&mut self, w: f32, h: f32) -> Arc<RenderImage> {
        let size = (w.round() as u32, h.round() as u32);
        if self.papers.len() > 4 {
            self.dropped.extend(self.papers.drain().map(|p| p.1));
        }
        self.papers.entry(size).or_insert_with(|| gfx::to_render(gfx::grain(size.0, size.1, 11, 0.16))).clone()
    }

    /// The marble made from the picture fetched for `url`, in `n` turning frames (1: still).
    pub fn marble(&mut self, url: &str, thumb: &Image, n: u32) -> Option<Arc<RenderImage>> {
        if self.marbles.len() > 24 {
            self.dropped.extend(self.marbles.drain().filter_map(|m| m.1));
        }
        self.marbles.entry((url.to_string(), n)).or_insert_with(|| gfx::marble(&thumb.bytes, 192, n)).clone()
    }

    /// Forget the turning frames of `url`: a few megabytes that one spin needed.
    pub fn stop_marble(&mut self, url: &str, n: u32) {
        self.dropped.extend(self.marbles.remove(&(url.to_string(), n)).flatten());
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
    /// Small pictures of links and downloads, by URL.
    pub thumbs: HashMap<String, Arc<Image>>,
    /// Downloads whose picture was already asked for: while it ran, and once saved.
    pictured: HashSet<(u64, bool)>,
    /// Links the last stash left out, until the note is closed.
    pub skipped: Vec<String>,
    pub skipped_all: bool,
    pub queue: crate::queue_ui::QueueUi,
    pub vault: VaultUi,
    pub settings_ui: SettingsUi,
    pub toast: Option<(SharedString, bool, Instant)>,
    pub rail: Rail,
    /// When the page on screen came up, for its 200 ms fade.
    pub page_at: Instant,
    /// Endings waiting to be told, and when sounds may play.
    pub news: News,
    news_task: Option<gpui::Task<()>>,
    /// The window has focus: the only time a sound plays.
    active: bool,
    /// `STASH_FRAMES=1`: print the time between frames.
    frames: Option<Instant>,
    _subs: Vec<Subscription>,
}

impl StashApp {
    pub fn new(core: Result<Arc<Core>, String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let link = Field::new(cx.focus_handle());
        let app = cx.entity().downgrade();
        cx.on_system_notification_response(move |r, cx| {
            let _ = app.update(cx, |app, cx| app.notified(&r.tag, cx));
        });
        let subs = vec![cx.observe_window_activation(window, |this, window, cx| {
            this.active = window.is_window_active();
            if this.active {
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
        if let Ok(c) = &core {
            crate::news::clicks(c.settings.lock().unwrap().sounds.then(|| c.data.clone()));
        }
        let mut app = StashApp {
            core,
            tab: Tab::Home,
            focus,
            art: Art::new(),
            onboarding: None,
            home: Home::new(draft, cx),
            link,
            jobs: Jobs::default(),
            speed: HashMap::new(),
            thumbs: HashMap::new(),
            pictured: HashSet::new(),
            skipped: vec![],
            skipped_all: false,
            queue: Default::default(),
            vault: VaultUi::default(),
            settings_ui: SettingsUi::default(),
            toast,
            rail: Rail::default(),
            page_at: Instant::now(),
            news: News::default(),
            news_task: None,
            active: window.is_window_active(),
            frames: std::env::var_os("STASH_FRAMES").map(|_| Instant::now()),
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

    fn feed(&mut self, changes: stash_engine::jobs::Changes, cx: &mut Context<Self>) {
        let now = Instant::now();
        for j in &changes.jobs {
            self.speed.entry(j.id).or_default().sample(j.state, j.bytes, now);
        }
        let newly_lost = changes.jobs.iter().any(|j| {
            j.state == State::Failed && j.error_code == Some(ErrorCode::FolderLost) && self.jobs.jobs.get(&j.id).is_some_and(|old| old.state != State::Failed)
        });
        let finished = self.jobs.apply(changes);
        let any_lost = self.jobs.jobs.values().any(|j| j.state == State::Failed && j.error_code == Some(ErrorCode::FolderLost));
        if ask_about_folder(newly_lost, any_lost, &mut self.settings_ui.asked_lost) && self.onboarding.is_none() {
            self.ask(Pick::Lost, cx);
        }
        if !self.busy() && finished.is_empty() {
            self.news.idle();
        }
        let ended = !finished.is_empty();
        let base = self.out_dir().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
        self.news.add(finished.into_iter().map(|f| crate::news::Finished { folder: f.folder.or_else(|| Some(base.clone())), ..f }).collect(), now);
        self.wait_for_news(cx);
        self.load_pictures(cx);
        self.queue.on_feed(&self.jobs, now);
        if ended || self.tab == Tab::Vault {
            self.refresh_vault(cx);
        }
        cx.notify();
    }

    /// Something is running or waiting to run.
    fn busy(&self) -> bool {
        self.jobs.jobs.values().any(|j| j.kind == Kind::Download && matches!(j.state, State::Queued | State::Running | State::Downloaded))
    }

    /// Sleeps until the gathered endings are due; asking again replaces the wait.
    fn wait_for_news(&mut self, cx: &mut Context<Self>) {
        self.news_task = self.news.due().map(|at| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(at.saturating_duration_since(Instant::now())).await;
                let _ = this.update(cx, |app, cx| app.tell(cx));
            })
        });
    }

    fn tell(&mut self, cx: &mut Context<Self>) {
        let (messages, sound) = self.news.tick(Instant::now(), self.busy());
        let Ok(core) = self.core.clone() else { return };
        let (done, fail) = {
            let s = core.settings.lock().unwrap();
            (s.notify_done, s.notify_fail)
        };
        for m in messages.into_iter().filter(|m| if m.failed { fail } else { done }) {
            cx.show_system_notification(SystemNotification { tag: m.tag.into(), title: m.title.into(), body: m.body.into(), actions: vec![] });
        }
        self.sound(sound);
        self.wait_for_news(cx);
    }

    /// Out of onboarding the rail slides in from the left once the coin has opened.
    fn rail_enter(&self) -> f32 {
        self.home.from.map_or(1., |_| ease_in(prog(self.home.bloom.elapsed().as_secs_f32(), 0.6, 0.56)))
    }

    /// A notification was clicked: its download's page, or the Queue when it spoke for several.
    fn notified(&mut self, tag: &str, cx: &mut Context<Self>) {
        cx.activate(true);
        let Some(window) = cx.windows().first().copied() else { return };
        let id = tag.rsplit('-').next().and_then(|n| n.parse::<u64>().ok());
        let app = cx.entity();
        // The window cannot be borrowed while this update runs.
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                window.activate_window();
                app.update(cx, |app, cx| {
                    app.show(Tab::Queue, window, cx);
                    if let Some(id) = id.filter(|id| app.jobs.jobs.contains_key(id)) {
                        app.queue.open(id);
                    }
                    cx.notify();
                });
            });
        });
    }

    /// Plays it if sounds are on and the window has focus.
    pub fn sound(&mut self, sound: Option<crate::news::Sound>) {
        let Ok(core) = &self.core else { return };
        if let Some(s) = sound.filter(|_| self.active && core.settings.lock().unwrap().sounds) {
            crate::news::play(s, &core.data);
        }
    }

    /// The engine's cached picture for each download that has one, read off the UI thread.
    fn load_pictures(&mut self, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        let wanted: Vec<(u64, String)> = self
            .jobs
            .jobs
            .values()
            // A playlist's items are not listed, so they need no picture.
            .filter(|j| j.parent.is_none() && (j.thumbnail.is_some() || j.state == State::Done))
            .filter(|j| !self.thumbs.contains_key(&j.url) && self.pictured.insert((j.id, j.state == State::Done)))
            .map(|j| (j.id, j.url.clone()))
            .collect();
        for (id, url) in wanted {
            let core = core.clone();
            cx.spawn(async move |this, cx| {
                let bytes = cx.background_spawn(async move { core.engine.thumb_job(id, core.ffmpeg.as_deref()) }).await;
                if let Some(i) = bytes.and_then(picture) {
                    let _ = this.update(cx, |app, cx| {
                        app.thumbs.insert(url, Arc::new(i));
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    pub fn show(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.onboarding.is_some() {
            return;
        }
        if tab == Tab::Vault {
            // The rail's Vault is the Vault, not the Rules page under it.
            self.vault.rules = None;
        }
        if tab != self.tab {
            self.page_at = Instant::now();
            self.toast = None;
            self.vault.close_overlays();
            self.queue.menu = None;
            self.settings_ui.ask = None;
            if tab == Tab::Vault {
                self.vault.appear = Some(Instant::now());
                self.vault.empty_since = Instant::now();
            }
        }
        self.tab = tab;
        self.home.picker = None;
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
        if s.workers != before {
            core.engine.set_slots(s.workers);
        }
        let saved = s.save(&core.data);
        crate::news::clicks(s.sounds.then(|| core.data.clone()));
        drop(s);
        if let Err(e) = saved {
            self.say(e, true);
        }
        if more {
            core.runner.kick();
        }
        cx.notify();
    }

    pub fn set_prefs(&mut self, f: impl FnOnce(&mut stash_engine::Options), cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        let mut o = core.engine.prefs();
        f(&mut o);
        match core.engine.set_prefs(o.clone()) {
            Ok(()) => {
                self.home.reset(o);
                self.link_changed(cx);
            }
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
}

// ---- small building blocks shared by the pages ----

/// Bytes from the engine's thumbnail cache as a picture GPUI can draw.
pub fn picture(bytes: Vec<u8>) -> Option<Image> {
    let format = ImageFormat::from_mime_type(stash_engine::thumbs::image_type(&bytes)?)?;
    Some(Image::from_bytes(format, bytes))
}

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

/// The mono section label (`.sec`): 10 px, upper case.
/// A click that also makes the tap sound.
pub trait Tap: Sized {
    fn on_tap(self, then: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}

impl Tap for Stateful<Div> {
    fn on_tap(self, then: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(move |e, window, cx| {
            crate::news::click(crate::news::Sound::Tap);
            then(e, window, cx)
        })
    }
}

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
        if let Some(last) = &mut self.frames {
            let now = Instant::now();
            let ms = now.duration_since(*last).as_secs_f32() * 1000.;
            eprintln!("frame {ms:.1} ms");
            *last = now;
        }
        for old in self.art.dropped.drain(..) {
            let _ = window.drop_image(old);
        }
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
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            // Leaving an open list of choices closes it, then moves on from its column.
            .on_action(cx.listener(|this, _: &FocusNext, w, cx| {
                this.close_picker(w, cx);
                w.focus_next(cx);
            }))
            .on_action(cx.listener(|this, _: &FocusPrev, w, cx| {
                this.close_picker(w, cx);
                w.focus_prev(cx);
            }))
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, window, cx| {
                // Focus is on the root, so the first run's keys are taken here.
                if this.onboarding.is_some() {
                    this.onboarding_key(e, window, cx);
                } else if e.keystroke.key == "escape" {
                    this.escape(window, cx);
                }
            }));
        // A field that has gone takes the focus with it; without one, keys reach nothing.
        if window.focused(cx).is_none() {
            self.focus.focus(window, cx);
        }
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
        self.tick_rail(window);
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
        let asking = self.ask_overlay(w, h, window, cx);
        // A page comes in over 200 ms and fades under a rail drag.
        let fade = ease_out_css(prog(self.page_at.elapsed().as_secs_f32(), 0., 0.2));
        if fade < 1. {
            window.request_animation_frame();
        }
        let alpha = fade * self.rail.page_alpha();
        base.on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.import(paths.paths().to_vec(), cx)))
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| this.rail_move(e, h, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(move |this, e: &MouseUpEvent, window, cx| this.rail_up(e, h, window, cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(move |this, e: &MouseUpEvent, window, cx| this.rail_up(e, h, window, cx)))
            .child(page.opacity(alpha))
            .children(self.rail_peek(w, h))
            .child(self.rail_view(h, cx).opacity(self.rail_enter()).left(px(8. - 30. * (1. - self.rail_enter()))))
            .children(overlay)
            .children(asking)
            .when_some(toast, |d, (msg, bad, at)| {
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
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(msg)
                            // A folder just removed can be brought back from its own toast.
                            .when(self.vault.over.removed.as_ref().is_some_and(|r| r.at == at), |d| {
                                d.child(div().id("undo").role(gpui::Role::Button).font_weight(FontWeight::BOLD).child("Undo").on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.undo_remove(cx);
                                })))
                            })
                            .on_tap(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.toast = None;
                                cx.notify();
                            })),
                    ),
                )
            })
    }
}
