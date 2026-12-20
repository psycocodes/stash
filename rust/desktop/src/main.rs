//! Stash for the desktop: a GPUI window over the shared Rust engine, in the same process.
//!
//!   stash          open the window (data in the platform's app-data folder, or $STASH_DATA)
//!
//! The engine runs on its own threads (see `bridge::Runner`); the window follows it through the
//! engine's change feed. Closing the window quits: running downloads resume on the next start.

// Release builds on Windows are GUI apps without a console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod card;
mod queue;
mod ui;
mod vault;

use download_engine::{Caps, Engine, finalize};
use gpui::{App, AppContext, AssetSource, Bounds, SharedString, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const APP_ID: &str = "dev.download.stash";

/// Geist and Geist Mono (SIL OFL 1.1, see assets/fonts/OFL.txt), bundled so every platform gets them.
const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
];

const ICONS: [(&str, &[u8]); 5] = [
    ("icons/stash.svg", include_bytes!("../assets/icons/stash.svg")),
    ("icons/queue.svg", include_bytes!("../assets/icons/queue.svg")),
    ("icons/vault.svg", include_bytes!("../assets/icons/vault.svg")),
    ("icons/settings.svg", include_bytes!("../assets/icons/settings.svg")),
    ("icons/paste.svg", include_bytes!("../assets/icons/paste.svg")),
];

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS.iter().find(|(p, _)| *p == path).map(|(_, b)| Cow::Borrowed(*b)))
    }
    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(ICONS.iter().filter(|(p, _)| p.starts_with(path)).map(|(p, _)| SharedString::from(*p)).collect())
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
        cx.set_app_identity(APP_ID, "Stash");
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
        let bounds = Bounds::centered(None, size(px(1120.), px(760.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some("Stash".into()), ..Default::default() }),
            app_id: Some(APP_ID.into()),
            window_min_size: Some(size(px(720.), px(520.))),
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
