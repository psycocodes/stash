//! JNI bridge for `dev.download.app.Core`. Every call takes and returns JSON strings, so the
//! Kotlin side never mirrors engine types. Errors come back as `{"error": "..."}`.

use download_engine::{Caps, Engine, Options};
use jni::JNIEnv;
use jni::objects::{JClass, JIntArray, JString};
use jni::sys::{jdouble, jint, jlong, jstring};
use serde_json::{Value, json};
use std::sync::OnceLock;

mod folders;
mod gifenc;
mod share;

static ENGINE: OnceLock<Engine> = OnceLock::new();

const ANDROID_CAPS: Caps = Caps { media_muxer: true, av1_mux: false, ffmpeg: false };

fn engine() -> Result<&'static Engine, String> {
    ENGINE.get().ok_or_else(|| "engine not initialised".to_string())
}

fn arg(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(Into::into).unwrap_or_default()
}

fn respond(env: &mut JNIEnv, f: impl FnOnce() -> Result<Value, String> + std::panic::UnwindSafe) -> jstring {
    let v = match std::panic::catch_unwind(f) {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => json!({ "error": e }),
        Err(_) => json!({ "error": "internal error in download engine" }),
    };
    env.new_string(v.to_string()).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn options(s: &str) -> Result<Options, String> {
    if s.trim().is_empty() {
        return engine().map(|e| e.prefs());
    }
    let o: Options = serde_json::from_str(s).map_err(|e| format!("bad options: {e}"))?;
    o.validate()?;
    Ok(o)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_init(mut env: JNIEnv, _: JClass, dir: JString, caps: JString) -> jstring {
    let (dir, caps) = (arg(&mut env, &dir), arg(&mut env, &caps));
    respond(&mut env, move || {
        if ENGINE.get().is_none() {
            let caps: Caps = if caps.is_empty() { ANDROID_CAPS } else {
                serde_json::from_str(&caps).map_err(|e| format!("bad caps: {e}"))?
            };
            let e = Engine::open(std::path::Path::new(&dir), caps)?;
            let _ = ENGINE.set(e);
        }
        Ok(json!({ "version": download_engine::VERSION }))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_preview(mut env: JNIEnv, _: JClass, text: JString, opts: JString) -> jstring {
    let (text, opts) = (arg(&mut env, &text), arg(&mut env, &opts));
    respond(&mut env, move || {
        let c = engine()?.preview(&text, &options(&opts)?)?;
        let sites: Vec<_> = c.urls.iter().map(|u| download_engine::extract::site_for(u)).collect();
        Ok(json!({ "command": c, "sites": sites }))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_probeShare(mut env: JNIEnv, _: JClass, url: JString, opts: JString) -> jstring {
    let (url, opts) = (arg(&mut env, &url), arg(&mut env, &opts));
    respond(&mut env, move || share::probe(&url, &options(&opts)?))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_safeName(mut env: JNIEnv, _: JClass, name: JString) -> jstring {
    let name = arg(&mut env, &name);
    env.new_string(download_engine::jobs::sanitize(&name)).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_submit(mut env: JNIEnv, _: JClass, text: JString, opts: JString) -> jstring {
    let (text, opts) = (arg(&mut env, &text), arg(&mut env, &opts));
    respond(&mut env, move || Ok(json!({ "jobs": engine()?.submit(&text, &options(&opts)?)? })))
}

/// Queue every link in `text` with exactly `opts` into `folder` below the base folder; an empty folder
/// lets the Vault rules choose. Answers `{jobs, skipped:[{url, reason}]}`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_stash(mut env: JNIEnv, _: JClass, text: JString, opts: JString, folder: JString) -> jstring {
    let (text, opts, folder) = (arg(&mut env, &text), arg(&mut env, &opts), arg(&mut env, &folder));
    respond(&mut env, move || Ok(json!(engine()?.stash(&text, &options(&opts)?, Some(folder.as_str()))?)))
}

/// What a paste would queue, without asking any site: `{links:[{url, site}], options}`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_links(mut env: JNIEnv, _: JClass, text: JString) -> jstring {
    let text = arg(&mut env, &text);
    respond(&mut env, move || Ok(json!(engine()?.links(&text)?)))
}

/// What a link leads to, read from its site: `{title, site, thumbnail, duration, kind, count}`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_probe(mut env: JNIEnv, _: JClass, url: JString) -> jstring {
    let url = arg(&mut env, &url);
    respond(&mut env, move || Ok(json!(engine()?.probe(&url)?)))
}

/// The Vault folder tree: `{next_id, folders}`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_folders(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || serde_json::to_value(engine()?.folders()).map_err(|e| e.to_string()))
}

/// One folder operation (see `folders.rs`); answers the operation's result plus the new `tree`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_editFolders(mut env: JNIEnv, _: JClass, op: JString) -> jstring {
    let op = arg(&mut env, &op);
    respond(&mut env, move || {
        let op: Value = serde_json::from_str(&op).map_err(|e| format!("bad folder operation: {e}"))?;
        let e = engine()?;
        let mut r = e.edit_folders(|t| folders::apply(t, &op))?;
        r["tree"] = serde_json::to_value(e.folders()).map_err(|e| e.to_string())?;
        Ok(r)
    })
}

/// Where a new download of `url` with media type `kind` (video, audio, photo, gif, playlist, captions; ""
/// for the usual one) is saved: `{folder, id, rule}`. A null folder is the base folder.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_route(mut env: JNIEnv, _: JClass, url: JString, kind: JString) -> jstring {
    let (url, kind) = (arg(&mut env, &url), arg(&mut env, &kind));
    respond(&mut env, move || {
        let media = match kind.as_str() {
            "" => None,
            k => Some(download_engine::rules::MediaType::parse(k).ok_or_else(|| format!("unknown type “{k}”"))?),
        };
        Ok(json!(engine()?.place(&url, media)))
    })
}

/// The folder rules in the order they win.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_rules(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || Ok(json!({ "rules": engine()?.rules() })))
}

/// How many workers run the queue, so "Do it now" knows when it must make room.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_slots(mut env: JNIEnv, _: JClass, n: jint) -> jstring {
    respond(&mut env, move || {
        engine()?.set_slots(n.max(1) as usize);
        Ok(json!({}))
    })
}

/// The Kotlin finaliser reports its stage: `joining` or `saving`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_stage(mut env: JNIEnv, _: JClass, id: jlong, stage: JString) -> jstring {
    let stage = arg(&mut env, &stage);
    respond(&mut env, move || {
        engine()?.stage(id as u64, serde_json::from_value(json!(stage)).map_err(|e| e.to_string())?);
        Ok(json!({}))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_jobs(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || Ok(json!({ "jobs": engine()?.jobs(), "prefs": engine()?.prefs() })))
}

/// Delta feed for polling: `{rev, full, jobs, removed, prefs}`. Start with `since = 0`, then pass the
/// returned `rev`. When `full` is true, replace the whole list with `jobs`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_changes(mut env: JNIEnv, _: JClass, since: jlong) -> jstring {
    respond(&mut env, move || serde_json::to_value(engine()?.changes_since(since.max(0) as u64)).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_setPrefs(mut env: JNIEnv, _: JClass, opts: JString) -> jstring {
    let opts = arg(&mut env, &opts);
    respond(&mut env, move || {
        engine()?.set_prefs(options(&opts)?)?;
        Ok(json!({}))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_control(mut env: JNIEnv, _: JClass, id: jlong, action: JString) -> jstring {
    let action = arg(&mut env, &action);
    respond(&mut env, move || {
        engine()?.control(id as u64, &action)?;
        Ok(json!({}))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_runNext(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || Ok(json!({ "ran": engine()?.run_next() })))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_ready(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || Ok(json!({ "jobs": engine()?.ready() })))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_finalized(mut env: JNIEnv, _: JClass, id: jlong, result: JString) -> jstring {
    let result = arg(&mut env, &result);
    respond(&mut env, move || {
        let v: Value = serde_json::from_str(&result).map_err(|e| e.to_string())?;
        let files = v["files"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        engine()?.finalized(id as u64, files, v["error"].as_str().map(str::to_string));
        Ok(json!({}))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_recordImport(mut env: JNIEnv, _: JClass, result: JString) -> jstring {
    let result = arg(&mut env, &result);
    respond(&mut env, move || {
        let v: Value = serde_json::from_str(&result).map_err(|e| e.to_string())?;
        let files = v["files"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let j = engine()?.record_import(v["title"].as_str().unwrap_or("Shared file"), files, v["error"].as_str().map(str::to_string));
        Ok(json!({ "job": j }))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_clearFinished(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || {
        engine()?.clear_finished();
        Ok(json!({}))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_hasWork(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || Ok(json!({ "work": engine()?.has_work() })))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_sites(mut env: JNIEnv, _: JClass) -> jstring {
    respond(&mut env, || Ok(json!(download_engine::extract::SITES.iter().map(|(s, d)| json!({"site": s, "status": d})).collect::<Vec<_>>())))
}

/// Returns a GIF handle (> 0), or 0 on failure; `gifEnd(0)` then reports the error.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_gifBegin(mut env: JNIEnv, _: JClass, path: JString, width: jint, height: jint, delay_cs: jint) -> jlong {
    let path = arg(&mut env, &path);
    std::panic::catch_unwind(move || gifenc::begin_or_record(&path, width, height, delay_cs)).unwrap_or(0)
}

/// One frame of `width * height` ARGB ints (`Bitmap.getPixels` order).
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_gifFrame(mut env: JNIEnv, _: JClass, handle: jlong, argb: JIntArray) -> jstring {
    let pixels = env.get_array_length(&argb).and_then(|n| {
        let mut buf = vec![0; n as usize];
        env.get_int_array_region(&argb, 0, &mut buf).map(|()| buf)
    }).map_err(|e| e.to_string());
    respond(&mut env, move || {
        gifenc::frame(handle, &pixels?)?;
        Ok(json!({}))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_gifEnd(mut env: JNIEnv, _: JClass, handle: jlong) -> jstring {
    respond(&mut env, move || gifenc::end(handle))
}

/// Write the subtitles in `path` that are said from `from` to `to` seconds (negative: the end) to a file beside
/// it, moved to begin at zero: `{path}`, or null when nothing is said.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_download_app_Core_cutSubtitle(mut env: JNIEnv, _: JClass, path: JString, from: jdouble, to: jdouble) -> jstring {
    let path = arg(&mut env, &path);
    respond(&mut env, move || Ok(json!({ "path": download_engine::part::cut_subtitle_file(path.as_ref(), from, (to >= 0.0).then_some(to))? })))
}
