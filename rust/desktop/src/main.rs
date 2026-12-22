//! stash for the desktop: a GPUI window over the shared Rust engine, in the same process.
//!
//!   stash          open the window (data in the platform's app-data folder, or $STASH_DATA)
//!
//! The engine runs on its own threads (see `bridge::Runner`); the window follows it through the
//! engine's change feed. Closing the window quits: running downloads resume on the next start.

// Release builds on Windows are GUI apps without a console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod field;
mod gfx;
mod glyph;
mod grow;
mod home;
mod icons;
mod jobpage;
mod news;
mod onboarding;
mod queue;
mod queue_ui;
mod rail;
mod rules_ui;
mod settings_ui;
mod theme;
mod timing;
mod ui;
mod vault_sheets;
mod vault_ui;

use stash_engine::{Caps, Engine, finalize};
use gpui::{App, AppContext, AssetSource, Bounds, SharedString, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const APP_ID: &str = "dev.stash.desktop";
/// The app's name, lowercase everywhere (docs/DESIGN.md).
pub const APP_NAME: &str = "stash";

/// Geist and Geist Mono (SIL OFL 1.1, see assets/fonts/OFL.txt), bundled so every platform gets them.
const FONTS: [&[u8]; 6] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
    // The wordmark's face, the one the web app ships (SIL OFL, licence beside it).
    include_bytes!("../../../web/app/assets/fonts/BricolageGrotesque.ttf"),
];

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(icons::load(path))
    }
    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(icons::names().filter(|p| p.starts_with(path)).map(SharedString::from).collect())
    }
}

/// Lock the data folder, open the engine and start its worker thread.
fn start() -> Result<(Arc<ui::Core>, std::fs::File), String> {
    let data = bridge::data_dir();
    let lock = bridge::lock_data_dir(&data)?;
    let (settings, warning) = bridge::Settings::load(&data);
    let ffmpeg = finalize::find_ffmpeg();
    let engine = Arc::new(Engine::open(&data, Caps { ffmpeg: ffmpeg.is_some(), ..Caps::default() })?);
    let settings = Arc::new(Mutex::new(settings));
    let runner = bridge::Runner::start(engine.clone(), settings.clone(), ffmpeg.clone());
    Ok((Arc::new(ui::Core { engine, runner, settings, data, ffmpeg, warning }), lock))
}

fn main() {
    let started = start();
    if let Err(e) = &started {
        eprintln!("stash: {e}");
    }
    // The lock lives as long as the process; the window shows a startup error instead of a blank app.
    let (core, _lock) = match started {
        Ok((core, lock)) => (Ok(core), Some(lock)),
        Err(e) => (Err(e), None),
    };
    gpui_platform::application().with_assets(Assets).run(move |cx: &mut App| {
        if let Err(e) = cx.text_system().add_fonts(FONTS.iter().map(|f| Cow::Borrowed(*f)).collect()) {
            eprintln!("stash: cannot load the bundled fonts: {e:#}");
        }
        cx.set_app_identity(APP_ID, APP_NAME);
        ui::bind_keys(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        if let Ok(core) = &core {
            let core = core.clone();
            cx.on_app_quit(move |_| {
                core.runner.quit(&core.engine, Duration::from_secs(3));
                async {}
            })
            .detach();
        }
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            // No name in the title strip; the app id still names it in task switchers.
            titlebar: Some(TitlebarOptions::default()),
            app_id: Some(APP_ID.into()),
            window_min_size: Some(size(px(760.), px(600.))),
            ..Default::default()
        };
        let core = core.clone();
        let opened = cx.open_window(options, move |window, cx| cx.new(|cx| ui::StashApp::new(core, window, cx)));
        cx.spawn(async move |_| {
            if let Err(e) = opened.await {
                eprintln!("stash: cannot open the window: {e:#}");
                std::process::exit(1);
            }
        })
        .detach();
        cx.activate(true);
    });
}
