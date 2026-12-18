//! The window: a rail of four line icons (Stash, Queue, Vault, Settings) beside one dark surface.
//! Rendering only reads `StashApp`'s copy of the job list; engine calls happen in event handlers,
//! on background tasks, or in the feed task that keeps the copy current.

use crate::bridge::{self, MAX_WORKERS, Runner, Settings};
use crate::card::{self, Card, Picture};
use crate::queue::{self, Act, Group, Jobs};
use crate::vault;
use download_engine::command::Command;
use download_engine::http::Http;
use download_engine::model::Extracted;
use download_engine::{Engine, Job, Mode, Options, State, extract};
use gpui::{
    App, ClickEvent, Context, Div, ElementId, ExternalPaths, FocusHandle, FontWeight, KeyBinding, KeyDownEvent, PathPromptOptions,
    Image, ImageFormat, SharedString, Stateful, Subscription, SystemNotification, Task, Window, actions, div, prelude::*, px, relative, rgb, rgba,
    svg,
};
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// Decided design language (Stash artifacts): dark and minimal; red only for live and failures.
const S1: u32 = 0x111111;
const S2: u32 = 0x181818;
const S3: u32 = 0x232323;
const PILL: u32 = 0x262626;
const LINE: u32 = 0x2C2C2C;
const TEXT: u32 = 0xF2F2F0;
const T2: u32 = 0xA3A3A3;
const T3: u32 = 0x7F7F7F;
const RED: u32 = 0xE5484D;
const MONO: &str = "Geist Mono";

/// How often the feed task asks the engine for changes. The engine updates progress every 500 ms;
/// Android polls the same feed every 700 ms.
const FEED_EVERY: Duration = Duration::from_millis(700);

actions!(stash, [ShowStash, ShowQueue, ShowVault, ShowSettings, PasteLink, Quit]);

#[cfg(target_os = "macos")]
const KEYS: [&str; 6] = ["cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-v", "cmd-q"];
#[cfg(not(target_os = "macos"))]
const KEYS: [&str; 6] = ["ctrl-1", "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-v", "ctrl-q"];

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(KEYS[0], ShowStash, None),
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

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Stash,
    Queue,
    Vault,
    Settings,
}

/// A fetched thumbnail and when it arrived.
type Thumb = (Arc<Image>, Instant);

enum Probe {
    Idle,
    Loading(String),
    Ready(String, Box<Extracted>),
    Failed(String, String),
}

pub struct StashApp {
    core: Result<Arc<Core>, String>,
    tab: Tab,
    focus: FocusHandle,
    link_focus: FocusHandle,
    /// The link box. Typed or pasted text: links plus words such as "as music" or "720p".
    input: String,
    /// Caret position in `input`, a byte offset on a character boundary.
    cursor: usize,
    /// The probed link's thumbnail, fetched in the background; `None` inside while it loads or
    /// when there is none. The instant is when it arrived, for the halftone reveal.
    thumb: Option<(String, Option<Thumb>)>,
    thumb_task: Option<Task<()>>,
    /// When the probe answered, for the number tick.
    probed_at: Option<Instant>,
    /// Options for the next Stash: the remembered preferences plus the card's switches.
    draft: Options,
    command: Option<Result<Command, String>>,
    probe: Probe,
    probe_task: Option<Task<()>>,
    /// A link found on the clipboard when the window was activated.
    clip: Option<String>,
    clip_seen: Option<String>,
    jobs: Jobs,
    vault_dir: Option<PathBuf>,
    vault: Result<vault::Listing, String>,
    toast: Option<(SharedString, bool)>,
    _subs: Vec<Subscription>,
}

impl StashApp {
    pub fn new(core: Result<Arc<Core>, String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let link_focus = cx.focus_handle();
        link_focus.focus(window, cx);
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
                    let changes = cx.background_spawn(async move { e.changes_since(rev) }).await;
                    if first || changes.full || changes.rev != rev {
                        first = false;
                        rev = changes.rev;
                        if this.update(cx, |app, cx| app.feed(changes, cx)).is_err() {
                            break; // window closed
                        }
                    }
                    cx.background_executor().timer(FEED_EVERY).await;
                }
            })
            .detach();
        }
        let draft = core.as_ref().map(|c| c.engine.prefs()).unwrap_or_default();
        let toast = core.as_ref().ok().and_then(|c| c.warning.clone()).map(|w| (w.into(), true));
        let mut app = StashApp {
            core,
            tab: Tab::Stash,
            focus,
            link_focus,
            input: String::new(),
            cursor: 0,
            thumb: None,
            thumb_task: None,
            probed_at: None,
            draft,
            command: None,
            probe: Probe::Idle,
            probe_task: None,
            clip: None,
            clip_seen: None,
            jobs: Jobs::default(),
            vault_dir: None,
            vault: Ok(vault::Listing::default()),
            toast,
            _subs: subs,
        };
        app.check_clipboard(cx);
        app
    }

    fn feed(&mut self, changes: download_engine::jobs::Changes, cx: &mut Context<Self>) {
        let finished = self.jobs.apply(changes);
        for f in &finished {
            cx.show_system_notification(SystemNotification {
                tag: format!("stash-{}", f.tag).into(),
                title: f.title.clone().into(),
                body: f.error.clone().unwrap_or_else(|| "Saved".into()).into(),
                actions: vec![],
            });
        }
        if !finished.is_empty() && self.tab == Tab::Vault {
            self.refresh_vault();
        }
        cx.notify();
    }

    fn show(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if tab != self.tab {
            self.toast = None;
        }
        self.tab = tab;
        if tab == Tab::Vault {
            self.refresh_vault();
        }
        if tab == Tab::Stash {
            self.link_focus.focus(window, cx);
        } else {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    fn reduce_motion(&self) -> bool {
        self.core.as_ref().is_ok_and(|c| c.settings.lock().unwrap().reduce_motion)
    }

    fn out_dir(&self) -> Option<PathBuf> {
        self.core.as_ref().ok().map(|c| c.settings.lock().unwrap().out_dir.clone())
    }

    // shortcut: lists the folder on the UI thread; move to background_spawn if big folders stutter.
    fn refresh_vault(&mut self) {
        if let Some(root) = self.out_dir() {
            self.vault = vault::list(self.vault_dir.as_ref().unwrap_or(&root));
        }
    }

    // ---- Stash: link box, preview, submit, imports ----

    fn check_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let link = download_engine::links::extract_links(&text).into_iter().next();
        if link.is_some() && link != self.clip_seen && self.input.is_empty() {
            self.clip = link;
            cx.notify();
        }
    }

    /// Replace the link box text and put the caret at `cursor` (clamped to a character boundary).
    fn edit(&mut self, text: String, cursor: usize, cx: &mut Context<Self>) {
        let mut at = cursor.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        self.cursor = at;
        self.set_input(text, cx);
    }

    fn set_input(&mut self, text: String, cx: &mut Context<Self>) {
        self.input = text;
        self.cursor = self.cursor.min(self.input.len());
        while !self.input.is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
        self.toast = None;
        let Ok(core) = &self.core else { return };
        let cmd = (!self.input.trim().is_empty()).then(|| core.engine.preview(&self.input, &self.draft));
        let first = cmd.as_ref().and_then(|c| c.as_ref().ok()).and_then(|c| c.urls.first().cloned().zip(Some(c.options.clone())));
        let probing = match &self.probe {
            Probe::Loading(u) | Probe::Ready(u, _) | Probe::Failed(u, _) => Some(u.clone()),
            Probe::Idle => None,
        };
        self.command = cmd;
        match first {
            None => {
                self.probe = Probe::Idle;
                self.probe_task = None;
                self.thumb = None;
                self.thumb_task = None;
            }
            Some((url, _)) if probing.as_ref() == Some(&url) => {}
            Some((url, options)) => {
                // Same extractor the download will use; the card shows what the site really returned.
                self.probe = Probe::Loading(url.clone());
                self.thumb = None;
                self.thumb_task = None;
                self.probe_task = Some(cx.spawn(async move |this, cx| {
                    let u = url.clone();
                    let r = cx.background_spawn(async move { extract::extract(&Http::new(), &u, &options) }).await;
                    let _ = this.update(cx, |app, cx| {
                        if matches!(&app.probe, Probe::Loading(x) if *x == url) {
                            app.probed_at = Some(Instant::now());
                            if let Ok(Extracted::Media(m)) = &r
                                && let Some(t) = m.thumbnail.clone()
                            {
                                app.load_thumb(t, cx);
                            }
                            app.probe = match r {
                                Ok(x) => Probe::Ready(url, Box::new(x)),
                                Err(e) => Probe::Failed(url, e),
                            };
                            cx.notify();
                        }
                    });
                }));
            }
        }
        cx.notify();
    }

    /// Fetch the probed link's thumbnail off the UI thread, with the engine's own HTTP client.
    fn load_thumb(&mut self, url: String, cx: &mut Context<Self>) {
        self.thumb = Some((url.clone(), None));
        self.thumb_task = Some(cx.spawn(async move |this, cx| {
            let u = url.clone();
            let image = cx.background_spawn(async move { fetch_image(&u) }).await;
            let _ = this.update(cx, |app, cx| {
                if let (Some((want, slot)), Some(i)) = (&mut app.thumb, image)
                    && *want == url
                {
                    *slot = Some((Arc::new(i), Instant::now()));
                    cx.notify();
                }
            });
        }));
    }

    fn key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if k.modifiers.control || k.modifiers.platform {
            return; // shortcuts are key bindings
        }
        let mut text = self.input.clone();
        let mut at = self.cursor.min(text.len());
        let prev = |s: &str, i: usize| s[..i].char_indices().next_back().map_or(0, |(p, _)| p);
        let next = |s: &str, i: usize| s[i..].chars().next().map_or(i, |c| i + c.len_utf8());
        match k.key.as_str() {
            "backspace" if at > 0 => {
                let p = prev(&text, at);
                text.replace_range(p..at, "");
                at = p;
            }
            "delete" if at < text.len() => {
                let n = next(&text, at);
                text.replace_range(at..n, "");
            }
            "backspace" | "delete" => return,
            "left" | "right" | "home" | "end" => {
                self.cursor = match k.key.as_str() {
                    "left" => prev(&text, at),
                    "right" => next(&text, at),
                    "home" => 0,
                    _ => text.len(),
                };
                return cx.notify();
            }
            "enter" => return self.stash(cx),
            "escape" => {
                text.clear();
                at = 0;
            }
            // shortcut: no IME, selection or mouse placement of the caret; GPUI's EntityInputHandler
            // (examples/input.rs) adds those when typing matters more than pasting.
            _ => match &k.key_char {
                Some(c) if !k.modifiers.alt => {
                    text.insert_str(at, c);
                    at += c.len();
                }
                _ => return,
            },
        }
        self.edit(text, at, cx);
    }

    /// Paste at the caret, with a space between it and any text already there.
    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let text = text.trim().to_string();
        let at = self.cursor.min(self.input.len());
        let (before, after) = self.input.split_at(at);
        let lead = if before.is_empty() || before.ends_with(' ') { "" } else { " " };
        let tail = if after.is_empty() || after.starts_with(' ') { "" } else { " " };
        let joined = format!("{before}{lead}{text}{tail}{after}");
        let cursor = before.len() + lead.len() + text.len();
        self.show(Tab::Stash, window, cx);
        self.clip = None;
        self.edit(joined, cursor, cx);
    }

    fn stash(&mut self, cx: &mut Context<Self>) {
        let Ok(core) = self.core.clone() else { return };
        match core.engine.submit(&self.input, &self.draft) {
            Ok(jobs) => {
                let _ = core.engine.set_prefs(self.draft.clone()); // the share sheet remembers the last choice
                core.runner.kick();
                self.clip_seen = self.clip.take().or_else(|| jobs.first().map(|j| j.url.clone()));
                self.input.clear();
                self.cursor = 0;
                self.command = None;
                self.probe = Probe::Idle;
                self.probe_task = None;
                self.thumb = None;
                self.thumb_task = None;
                let n = jobs.len();
                self.toast = Some((if n == 1 { "Added to the queue".into() } else { format!("Added {n} links to the queue").into() }, false));
            }
            Err(e) => self.toast = Some((e.into(), true)),
        }
        cx.notify();
    }

    fn import(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let (Ok(core), Some(out)) = (self.core.clone(), self.out_dir()) else { return };
        cx.spawn(async move |this, cx| {
            let results = cx.background_spawn(async move { paths.iter().map(|p| bridge::import_file(&core.engine, p, &out)).collect::<Vec<_>>() }).await;
            let failed: Vec<String> = results.iter().filter_map(|r| r.as_ref().err().cloned()).collect();
            let _ = this.update(cx, |app, cx| {
                let saved = results.len() - failed.len();
                app.toast = Some(match failed.first() {
                    Some(e) => (e.clone().into(), true),
                    None => (format!("Saved {saved} file{} to the output folder", if saved == 1 { "" } else { "s" }).into(), false),
                });
                cx.notify();
            });
        })
        .detach();
    }

    // ---- Queue actions ----

    fn act(&mut self, id: u64, a: Act, cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        if let Some(word) = a.control() {
            match core.engine.control(id, word) {
                Ok(()) if matches!(a, Act::Resume | Act::Retry) => core.runner.kick(),
                Ok(()) => {}
                Err(e) => self.toast = Some((e.into(), true)),
            }
        } else if let Some(path) = self.jobs.jobs.get(&id).and_then(|j| j.results.first()) {
            // Viewers are proposed (docs/DESKTOP-SCREENS.md); until then the system app opens the file.
            let p = PathBuf::from(path);
            if a == Act::Open { cx.open_with_system(&p) } else { cx.reveal_path(&p) }
        }
        cx.notify();
    }

    // ---- Settings ----

    fn set_prefs(&mut self, f: impl FnOnce(&mut Options), cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        let mut o = core.engine.prefs();
        f(&mut o);
        match core.engine.set_prefs(o.clone()) {
            Ok(()) => self.draft = o,
            Err(e) => self.toast = Some((e.into(), true)),
        }
        cx.notify();
    }

    fn set_settings(&mut self, f: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let Ok(core) = &self.core else { return };
        let mut s = core.settings.lock().unwrap();
        f(&mut s);
        if let Err(e) = s.save(&core.data) {
            self.toast = Some((e.into(), true));
        }
        drop(s);
        self.vault_dir = None;
        cx.notify();
    }

    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("Save here".into()) });
        cx.spawn(async move |this, cx| {
            let picked = rx.await;
            let _ = this.update(cx, |app, cx| match picked {
                Ok(Ok(Some(paths))) => {
                    if let Some(p) = paths.into_iter().next() {
                        app.set_settings(|s| s.out_dir = p, cx);
                    }
                }
                Ok(Err(e)) => {
                    app.toast = Some((format!("Could not open the folder picker: {e}").into(), true));
                    cx.notify();
                }
                _ => {} // cancelled
            });
        })
        .detach();
    }
}

// ---- Small building blocks ----

fn mono_label(text: impl Into<SharedString>) -> Div {
    div().font_family(MONO).text_size(px(10.)).text_color(rgb(T3)).child(text.into().to_uppercase())
}

fn section(text: &str) -> Div {
    mono_label(text.to_string()).mt(px(22.)).mb(px(8.)).px(px(2.))
}

fn pill(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.))
        .px(px(12.))
        .rounded(px(15.))
        .flex()
        .items_center()
        .text_size(px(12.5))
        .cursor_pointer()
        .bg(rgb(if on { TEXT } else { S3 }))
        .text_color(rgb(if on { 0x0a0a0a } else { TEXT }))
        .hover(|s| s.opacity(0.85))
        .child(label.into())
}

fn bar(progress: f32, track: u32, fill: u32) -> Div {
    div().h(px(2.)).w_full().rounded(px(1.)).bg(rgba(track)).overflow_hidden().child(div().h_full().w(relative(progress.clamp(0.0, 1.0))).bg(rgb(fill)))
}

fn header(title: &str, right: Option<AnyButton>) -> Div {
    div()
        .flex()
        .items_center()
        .min_h(px(44.))
        .mb(px(6.))
        .child(div().flex_1().text_size(px(23.)).font_weight(FontWeight::SEMIBOLD).child(title.to_string()))
        .children(right)
}

type AnyButton = Stateful<Div>;

fn fmt_duration(s: u64) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n).collect::<String>()) }
}

/// Read an image from the web (at most 8 MB) and tell GPUI its format from its first bytes.
fn fetch_image(url: &str) -> Option<Image> {
    let stream = Http::new().open(url, &[], None).ok().filter(|s| (200..300).contains(&s.status))?;
    let mut bytes = Vec::new();
    stream.reader.take(8 << 20).read_to_end(&mut bytes).ok()?;
    let format = match bytes.as_slice() {
        [0xFF, 0xD8, ..] => ImageFormat::Jpeg,
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [b'G', b'I', b'F', ..] => ImageFormat::Gif,
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => ImageFormat::Webp,
        _ => return None, // AVIF and others: keep the halftone field rather than a broken picture
    };
    Some(Image::from_bytes(format, bytes))
}

/// A square that stands where a thumbnail goes: the site or file kind in mono, never a picture.
fn badge(text: &str, size: f32) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(12.))
        .bg(rgb(S3))
        .flex()
        .items_center()
        .justify_center()
        .font_family(MONO)
        .text_size(px(9.5))
        .text_color(rgb(T3))
        .child(short(&text.to_uppercase(), 4))
}

impl StashApp {
    fn rail(&self, cx: &mut Context<Self>) -> Div {
        let needs = self.jobs.needs_you();
        let item = |tab: Tab, icon: &'static str, id: &'static str, badge_n: usize, cx: &mut Context<Self>| {
            let on = self.tab == tab;
            // Icon-only rail: the name is what screen readers announce (AccessKit, GPUI 0.3).
            let name = match tab {
                Tab::Stash => "Stash".to_string(),
                Tab::Queue if badge_n > 0 => format!("Queue, {badge_n} need you"),
                Tab::Queue => "Queue".to_string(),
                Tab::Vault => "Vault".to_string(),
                Tab::Settings => "Settings".to_string(),
            };
            let key = match tab { Tab::Stash => KEYS[0], Tab::Queue => KEYS[1], Tab::Vault => KEYS[2], Tab::Settings => KEYS[3] };
            div()
                .id(id)
                .role(gpui::Role::Tab)
                .aria_label(name)
                .aria_keyshortcuts(key)
                .relative()
                .w(px(52.))
                .h(px(42.))
                .rounded(px(21.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(on, |d| d.bg(rgb(PILL)))
                .hover(|s| s.bg(rgb(PILL)))
                .child(svg().path(icon).size(px(20.)).text_color(rgb(if on { TEXT } else { T3 })))
                .when(badge_n > 0, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(3.))
                            .right(px(8.))
                            .px(px(4.))
                            .rounded(px(7.))
                            .bg(rgb(RED))
                            .text_color(rgb(0xffffff))
                            .font_family(MONO)
                            .text_size(px(9.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(badge_n.to_string()),
                    )
                })
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.show(tab, window, cx)))
        };
        div()
            .w(px(76.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .pt(px(22.))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(logo().mb(px(18.)))
            .child(item(Tab::Stash, "icons/stash.svg", "tab-stash", 0, cx))
            .child(item(Tab::Queue, "icons/queue.svg", "tab-queue", needs, cx))
            .child(item(Tab::Vault, "icons/vault.svg", "tab-vault", 0, cx))
            .child(item(Tab::Settings, "icons/settings.svg", "tab-settings", 0, cx))
    }

    fn row(&self, j: &Job, cx: &mut Context<Self>) -> Div {
        let (meta, failed) = queue::meta(j, self.jobs.sizes.get(&j.id).copied());
        let id = j.id;
        let running = j.state == State::Running;
        let ext = j.output.as_ref().map(|o| o.ext.clone()).or_else(|| j.site.clone()).unwrap_or_else(|| "link".into());
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(9.))
            .px(px(6.))
            .child(badge(&ext, 46.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(px(13.5)).font_weight(FontWeight::MEDIUM).truncate().child(queue::title(j)))
                    .child(div().text_size(px(11.)).mt(px(2.)).truncate().text_color(rgb(if failed { RED } else { T3 })).child(meta))
                    .when_some(j.progress.filter(|_| running), |d, p| d.child(div().mt(px(7.)).child(bar(p, 0x262626ff, TEXT)))),
            )
            .children(queue::actions(j).iter().map(|&a| {
                pill(SharedString::from(format!("act-{id}-{}", a.label())), a.label(), false)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.act(id, a, cx)))
            }))
    }

    fn page_stash(&self, focused: bool, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut page = div().max_w(px(640.)).w_full().mx_auto().child(header("Stash", None));
        if let Some(link) = self.clip.clone() {
            page = page.child(section("From your clipboard")).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .p(px(12.))
                    .rounded(px(16.))
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(0x3a3a3a))
                    .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).text_color(rgb(T2)).child(link.clone()))
                    .child(pill("clip-use", "Use", true).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.clip = None;
                        this.clip_seen = Some(link.clone());
                        this.edit(link.clone(), link.len(), cx);
                    })))
                    .child(pill("clip-no", "Not now", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.clip_seen = this.clip.take();
                        cx.notify();
                    }))),
            );
        }
        page = page.child(section("Link")).child(
            div()
                .id("link-box")
                .track_focus(&self.link_focus)
                .on_key_down(cx.listener(Self::key))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.link_focus.focus(window, cx)))
                .h(px(50.))
                .rounded(px(25.))
                .border_1()
                .border_color(rgb(if focused { 0x5a5a5a } else { LINE }))
                .bg(rgb(S2))
                .flex()
                .items_center()
                .pl(px(18.))
                .pr(px(6.))
                .gap(px(8.))
                .cursor_text()
                .child({
                    // Text before the caret keeps its end in view (it is clipped on the left when long);
                    // text after it is cut at the right. The placeholder sits after the caret.
                    let caret = || div().flex_none().w(px(1.5)).h(px(18.)).mx(px(0.5)).bg(rgb(if focused { TEXT } else { 0x00000000 }));
                    let row = div().flex_1().min_w_0().flex().items_center().overflow_hidden().text_size(px(14.)).whitespace_nowrap();
                    if self.input.is_empty() {
                        row.child(caret()).child(div().min_w_0().truncate().text_color(rgb(T3)).child("Paste a link, or drop a file here"))
                    } else {
                        let (before, after) = self.input.split_at(self.cursor.min(self.input.len()));
                        row.child(div().flex_shrink(1.).min_w_0().overflow_hidden().flex().justify_end().child(div().flex_none().child(before.to_string())))
                            .child(caret())
                            .child(div().flex_1().min_w_0().truncate().child(after.to_string()))
                    }
                })
                .child(
                    div()
                        .id("paste")
                        .role(gpui::Role::Button)
                        .aria_label("Paste link")
                        .aria_keyshortcuts(KEYS[4])
                        .size(px(38.))
                        .rounded(px(19.))
                        .bg(rgb(TEXT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(svg().path("icons/paste.svg").size(px(18.)).text_color(rgb(0x0a0a0a)))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.paste(window, cx))),
                ),
        );
        if let Some(cmd) = &self.command {
            page = page.child(self.preview_card(cmd, window, cx));
        }
        let recent = self.jobs.rows(Group::Done);
        if !recent.is_empty() {
            page = page.child(section("Recent"));
            for j in recent.into_iter().take(3) {
                page = page.child(self.row(j, cx));
            }
        }
        page
    }

    fn preview_card(&self, cmd: &Result<Command, String>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let cmd = match cmd {
            Ok(c) if !c.urls.is_empty() => c,
            Ok(_) => return div().mt(px(10.)).text_size(px(12.5)).text_color(rgb(T3)).child("No link in that text yet."),
            Err(e) => return div().mt(px(10.)).text_size(px(12.5)).text_color(rgb(RED)).child(e.clone()),
        };
        let url = &cmd.urls[0];
        let site = extract::site_for(url).unwrap_or("link").to_string();
        let audio = cmd.options.mode == Mode::Audio;
        let many = cmd.urls.len();
        let (title, sub, label, number, button, problem) = match &self.probe {
            Probe::Ready(_, x) => match x.as_ref() {
                Extracted::Media(m) => {
                    let sub = [m.uploader.clone(), Some(site.clone())].into_iter().flatten().collect::<Vec<_>>().join(" · ");
                    let file = m.filename.is_some() && m.duration.is_none();
                    let (label, number) = match m.duration {
                        Some(d) => ("Length", fmt_duration(d)),
                        None => ("Formats", m.formats.len().to_string()),
                    };
                    let what = if file { "file" } else if audio { "audio" } else { "video" };
                    (m.title.clone(), sub, label, number, format!("Stash {what}"), None)
                }
                Extracted::Playlist(p) => {
                    let n = p.entries.len();
                    let unit = if audio { "tracks" } else { "videos" };
                    (p.title.clone(), format!("Playlist · {site}"), if audio { "Tracks" } else { "Videos" }, n.to_string(), format!("Stash {n} {unit}"), None)
                }
            },
            Probe::Failed(_, e) => (url.clone(), site.clone(), "", String::new(), "Stash anyway".into(), Some(e.clone())),
            Probe::Loading(_) | Probe::Idle => (url.clone(), format!("{site} · looking…"), "", String::new(), "Stash link".into(), None),
        };
        let button = if many > 1 { format!("Stash {many} links") } else { button };
        // Motion: the thumbnail's halftone wipe and the number tick, skipped with reduced motion.
        let still = self.reduce_motion();
        let mut animating = false;
        let mut phase = |since: Option<Instant>| -> f32 {
            match since {
                _ if still => 1.,
                Some(t) => {
                    let p = t.elapsed().as_secs_f32() / card::REVEAL.as_secs_f32();
                    animating |= p < 1.;
                    p.min(1.)
                }
                None => 1.,
            }
        };
        let picture = match self.thumb.as_ref().and_then(|(_, i)| i.clone()) {
            Some((image, at)) => Picture::Image(image, phase(Some(at))),
            None => Picture::Halftone,
        };
        let shown = if still || self.probed_at.is_none() { number.clone() } else { card::tick(&number, self.probed_at.map(|t| t.elapsed()).unwrap_or_default()) };
        phase(self.probed_at);
        if animating {
            window.request_animation_frame();
        }
        let card = div().mt(px(14.)).child(card::render(Card {
            picture,
            stat: (!number.is_empty()).then(|| (label.into(), shown.into())),
            badge: site.clone().into(),
            source: sub.into(),
            meta: button.clone().into(),
            title: title.into(),
            problem: problem.map(Into::into),
            progress: None,
            live: false,
        }));
        let understood = cmd.understood.join(" · ");
        div()
            .child(card)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .mt(px(10.))
                    .child(pill("mode-video", "Video", !audio).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.draft.mode = Mode::Video;
                        let t = this.input.clone();
                        this.set_input(t, cx);
                    })))
                    .child(pill("mode-audio", "Audio", audio).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.draft.mode = Mode::Audio;
                        let t = this.input.clone();
                        this.set_input(t, cx);
                    })))
                    .child(div().flex_1().truncate().text_size(px(11.5)).text_color(rgb(T3)).pl(px(6.)).child(understood)),
            )
            .child(
                div()
                    .id("stash-button")
                    .mt(px(10.))
                    .h(px(44.))
                    .rounded(px(22.))
                    .bg(rgb(TEXT))
                    .text_color(rgb(0x0a0a0a))
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .child(button)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stash(cx))),
            )
    }

    fn page_queue(&self, cx: &mut Context<Self>) -> Div {
        let clear = pill("clear", "Clear finished", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            if let Ok(core) = &this.core {
                core.engine.clear_finished();
            }
            cx.notify();
        }));
        let mut page = div().w_full().max_w(px(760.)).mx_auto().child(header("Queue", Some(clear)));
        if let Some(j) = self.jobs.spotlight() {
            page = page.child(self.spotlight(j));
        }
        let mut any = false;
        for g in Group::ALL {
            let rows = self.jobs.rows(g);
            if rows.is_empty() {
                continue;
            }
            any = true;
            page = page.child(section(&format!("{} · {}", g.label(), rows.len())));
            for j in rows {
                page = page.child(self.row(j, cx));
            }
        }
        if !any {
            page = page.child(div().mt(px(40.)).text_color(rgb(T3)).child("Nothing here yet. Paste a link on Stash to start."));
        }
        page
    }

    fn spotlight(&self, j: &Job) -> Div {
        let parent = j.parent.and_then(|p| self.jobs.jobs.get(&p));
        let (label, number) = match (parent, queue::percent(j)) {
            (Some(p), _) => {
                let (done, total) = self.jobs.children(p.id);
                ("Videos", format!("{done}/{total}"))
            }
            (None, Some(p)) => ("Done", format!("{p}%")),
            (None, None) => ("Saved", queue::bytes(j.bytes)),
        };
        let headline = parent.map(queue::title).unwrap_or_else(|| queue::title(j));
        let (meta, _) = queue::meta(j, None);
        let sub = if parent.is_some() { format!("{} · {meta}", queue::title(j)) } else { meta };
        let site = j.site.clone().unwrap_or_else(|| "link".into());
        // Queue rows carry no thumbnail yet (the engine keeps none per job), so the spotlight uses
        // the halftone field; see docs/DESKTOP-SCREENS.md.
        div().mt(px(6.)).child(card::render(Card {
            picture: Picture::Halftone,
            stat: Some((label.into(), number.into())),
            badge: site.clone().into(),
            source: site.into(),
            meta: sub.into(),
            title: headline.into(),
            problem: None,
            progress: j.progress,
            live: false,
        }))
    }

    fn page_vault(&self, cx: &mut Context<Self>) -> Div {
        let root = self.out_dir().unwrap_or_default();
        let here = self.vault_dir.clone().unwrap_or_else(|| root.clone());
        let open = pill("vault-open", "Open folder", false).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_with_system(&here)));
        let mut page = div().w_full().child(header("Vault", Some(open)));
        if let Some(dir) = &self.vault_dir {
            let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let up = dir.parent().filter(|p| *p != root).map(PathBuf::from);
            page = page.child(
                div()
                    .id("vault-up")
                    .flex()
                    .gap(px(8.))
                    .text_size(px(13.))
                    .text_color(rgb(T2))
                    .cursor_pointer()
                    .child(format!("‹  {name}"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.vault_dir = up.clone();
                        this.refresh_vault();
                        cx.notify();
                    })),
            );
        }
        let listing = match &self.vault {
            Ok(l) => l,
            Err(e) => return page.child(div().mt(px(20.)).text_color(rgb(RED)).child(e.clone())),
        };
        if listing.folders.is_empty() && listing.files.is_empty() {
            return page.child(div().mt(px(40.)).text_color(rgb(T3)).child(format!("Nothing saved here yet. Finished downloads land in {}.", root.display())));
        }
        if !listing.folders.is_empty() {
            page = page.child(section("Folders")).child(div().flex().flex_wrap().gap(px(18.)).children(listing.folders.iter().enumerate().map(|(i, f)| {
                let path = f.path.clone();
                folder(&f.name, f.items).id(("folder", i)).cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.vault_dir = Some(path.clone());
                    this.refresh_vault();
                    cx.notify();
                }))
            })));
        }
        if !listing.files.is_empty() {
            page = page.child(section("Files")).child(div().flex().flex_wrap().gap(px(14.)).children(listing.files.iter().enumerate().map(|(i, f)| {
                let path = f.path.clone();
                sleeve(&f.name, &f.ext, f.size).id(("file", i)).cursor_pointer().on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_with_system(&path)))
            })));
        }
        page
    }

    fn page_settings(&self, cx: &mut Context<Self>) -> Div {
        let Ok(core) = &self.core else { return div() };
        let prefs = self.jobs.prefs.clone();
        let settings = core.settings.lock().unwrap().clone();
        let row = |label: &str, right: Div| div().flex().items_center().justify_between().gap(px(12.)).min_h(px(48.)).px(px(14.)).child(div().text_size(px(13.)).child(label.to_string())).child(right);
        let group = |rows: Vec<Div>| {
            div().rounded(px(14.)).border_1().border_color(rgb(LINE)).overflow_hidden().children(rows.into_iter().enumerate().map(|(i, r)| r.when(i > 0, |r| r.border_t_1().border_color(rgb(LINE)))))
        };
        let segs = |id: &'static str, items: Vec<(&'static str, bool, Setter)>, cx: &mut Context<Self>| {
            let mut d = div().flex().gap(px(6.));
            for (i, (label, on, f)) in items.into_iter().enumerate() {
                d = d.child(pill((id, i), label, on).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let f = f.clone();
                    this.set_prefs(move |o| f(o), cx)
                })));
            }
            d
        };
        let heights: [(&'static str, Option<u32>); 4] = [("Best", None), ("1080p", Some(1080)), ("720p", Some(720)), ("480p", Some(480))];
        let quality = segs("q", heights.iter().map(|&(l, h)| (l, prefs.max_height == h, setter(move |o| o.max_height = h))).collect(), cx);
        let format = segs("f", vec![("Video", prefs.mode == Mode::Video, setter(|o| o.mode = Mode::Video)), ("Audio", prefs.mode == Mode::Audio, setter(|o| o.mode = Mode::Audio))], cx);
        let subs = segs("s", vec![("On", prefs.subtitles, setter(|o| o.subtitles = true)), ("Off", !prefs.subtitles, setter(|o| o.subtitles = false))], cx);
        let compat = segs("c", vec![("Original", !prefs.compat, setter(|o| o.compat = false)), ("H.264 + AAC", prefs.compat, setter(|o| o.compat = true))], cx);
        let out = settings.out_dir.clone();
        let save_to = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .child(div().max_w(px(320.)).truncate().font_family(MONO).text_size(px(11.5)).text_color(rgb(T2)).child(out.display().to_string()))
            .child(pill("folder-change", "Change", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.choose_folder(cx))))
            .child(pill("folder-open", "Open", false).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                let _ = std::fs::create_dir_all(&out);
                cx.open_with_system(&out)
            })));
        let workers = settings.workers;
        let stepper = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(pill("w-less", "−", false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_settings(|s| s.workers = workers.saturating_sub(1).max(1), cx))))
            .child(div().w(px(24.)).text_center().font_family(MONO).child(workers.to_string()))
            .child(pill("w-more", "+", false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_settings(|s| s.workers = (workers + 1).min(MAX_WORKERS), cx))));
        let still = settings.reduce_motion;
        let motion = div()
            .flex()
            .gap(px(6.))
            .child(pill("motion-on", "Full", !still).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_settings(|s| s.reduce_motion = false, cx))))
            .child(pill("motion-off", "Reduced", still).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_settings(|s| s.reduce_motion = true, cx))));
        let value = |s: String| div().max_w(px(380.)).truncate().font_family(MONO).text_size(px(11.5)).text_color(rgb(T2)).child(s);
        let ffmpeg = core.ffmpeg.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "not found: video and audio stay as separate files".into());
        div()
            .w_full()
            .max_w(px(720.))
            .mx_auto()
            .child(header("Settings", None))
            .child(section("Saving"))
            .child(group(vec![row("Save to", save_to)]))
            .child(section("Defaults"))
            .child(group(vec![row("Format", format), row("Quality", quality), row("Subtitles", subs), row("Files", compat)]))
            .child(section("Downloads"))
            .child(group(vec![row("At the same time", stepper)]))
            .child(section("Look"))
            .child(group(vec![row("Motion", motion)]))
            .child(section("About"))
            .child(group(vec![
                row("Stash desktop", value(env!("CARGO_PKG_VERSION").into())),
                row("Engine", value(format!("{} · {} site entries", download_engine::VERSION, extract::SITES.len()))),
                row("ffmpeg", value(ffmpeg)),
                row("Data folder", value(core.data.display().to_string())),
            ]))
    }
}

type Setter = Arc<dyn Fn(&mut Options)>;

fn setter(f: impl Fn(&mut Options) + 'static) -> Setter {
    Arc::new(f)
}

/// The dot mark from the app screens artifact.
fn logo() -> Div {
    const CELLS: [(u8, u8, f32); 10] = [(0, 2, 0.85), (1, 2, 1.0), (2, 2, 1.0), (3, 0, 0.88), (3, 2, 1.0), (3, 4, 0.88), (4, 1, 1.0), (4, 2, 1.0), (4, 3, 1.0), (5, 2, 1.0)];
    let (cell, gap) = (5.0, 1.5);
    div().relative().w(px(5. * cell + 4. * gap)).h(px(6. * cell + 5. * gap)).children(CELLS.iter().map(|&(r, c, o)| {
        div().absolute().top(px(r as f32 * (cell + gap))).left(px(c as f32 * (cell + gap))).size(px(cell)).rounded(px(1.2)).bg(rgb(TEXT)).opacity(o)
    }))
}

/// Frosted folder, approximated: GPUI has no backdrop blur, so the glass is a translucent plate
/// with a light rim (the full look is proposed; see docs/DESKTOP-SCREENS.md).
fn folder(name: &str, items: usize) -> Div {
    let glass = |d: Div| d.bg(rgba(0xffffff14)).border_1().border_color(rgba(0xffffff2e));
    div()
        .w(px(150.))
        .child(
            div()
                .relative()
                .h(px(112.))
                .child(glass(div().absolute().top(px(0.)).left(px(10.)).w(px(56.)).h(px(20.)).rounded_t(px(8.))))
                .child(glass(div().absolute().top(px(14.)).left(px(0.)).right(px(0.)).bottom(px(0.)).rounded(px(14.))))
                .child(glass(div().absolute().top(px(34.)).left(px(0.)).right(px(0.)).bottom(px(0.)).rounded(px(14.))).bg(rgba(0xffffff1c))),
        )
        .child(div().mt(px(8.)).text_size(px(12.5)).font_weight(FontWeight::MEDIUM).truncate().child(name.to_string()))
        .child(div().text_size(px(11.)).text_color(rgb(T3)).child(format!("{items} item{}", if items == 1 { "" } else { "s" })))
}

/// A file in its sleeve: smaller than a folder, the extension etched small at the bottom.
fn sleeve(name: &str, ext: &str, size: u64) -> Div {
    div()
        .w(px(112.))
        .child(
            div()
                .h(px(124.))
                .rounded(px(12.))
                .bg(rgba(0xffffff12))
                .border_1()
                .border_color(rgba(0xffffff2a))
                .flex()
                .flex_col()
                .justify_end()
                .items_center()
                .pb(px(8.))
                .child(div().font_family(MONO).text_size(px(9.5)).text_color(rgba(0xffffff66)).child(if ext.is_empty() { "file".to_string() } else { ext.to_uppercase() })),
        )
        .child(div().mt(px(8.)).text_size(px(12.)).truncate().child(name.to_string()))
        .child(div().text_size(px(11.)).text_color(rgb(T3)).child(queue::bytes(size)))
}

impl Render for StashApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = div()
            .id("root")
            .key_context("Stash")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(rgb(S1))
            .text_color(rgb(TEXT))
            .font_family("Geist")
            .text_size(px(14.))
            .on_action(cx.listener(|this, _: &ShowStash, w, cx| this.show(Tab::Stash, w, cx)))
            .on_action(cx.listener(|this, _: &ShowQueue, w, cx| this.show(Tab::Queue, w, cx)))
            .on_action(cx.listener(|this, _: &ShowVault, w, cx| this.show(Tab::Vault, w, cx)))
            .on_action(cx.listener(|this, _: &ShowSettings, w, cx| this.show(Tab::Settings, w, cx)))
            .on_action(cx.listener(|this, _: &PasteLink, w, cx| this.paste(w, cx)))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()));
        let core_error = self.core.as_ref().err().cloned();
        if let Some(e) = core_error {
            return base.items_center().justify_center().child(
                div()
                    .max_w(px(520.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(div().text_size(px(20.)).font_weight(FontWeight::SEMIBOLD).child("Stash could not start"))
                    .child(div().text_color(rgb(RED)).child(e)),
            );
        }
        let page = match self.tab {
            Tab::Stash => self.page_stash(self.link_focus.is_focused(window), window, cx),
            Tab::Queue => self.page_queue(cx),
            Tab::Vault => self.page_vault(cx),
            Tab::Settings => self.page_settings(cx),
        };
        let toast = self.toast.clone();
        base.on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.import(paths.paths().to_vec(), cx)))
            .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(rgb(0x161616)))
            .child(self.rail(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(div().id("page").flex_1().min_h_0().overflow_y_scroll().px(px(36.)).pt(px(26.)).pb(px(40.)).child(page))
                    .when_some(toast, |d, (msg, bad)| {
                        d.child(
                            div()
                                .id("toast")
                                .mx(px(36.))
                                .mb(px(16.))
                                .px(px(14.))
                                .py(px(10.))
                                .rounded(px(14.))
                                .bg(rgb(S2))
                                .border_1()
                                .border_color(rgb(LINE))
                                .text_size(px(12.5))
                                .text_color(rgb(if bad { RED } else { T2 }))
                                .cursor_pointer()
                                .child(msg)
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.toast = None;
                                    cx.notify();
                                })),
                        )
                    }),
            )
    }
}
