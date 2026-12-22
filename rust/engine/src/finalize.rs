//! Filesystem finaliser for desktop platforms (Linux, Windows).
//! Android has its own finaliser in Kotlin (MediaMuxer + Storage Access Framework).

use crate::jobs::{Cut, ExpectedMedia, Output, Role};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// `dir/stem.ext`, or `dir/stem (n).ext` when that name is taken.
pub fn unique_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let name = |n: u32| if n == 0 { format!("{stem}.{ext}") } else { format!("{stem} ({n}).{ext}") };
    (0..).map(|n| dir.join(name(n))).find(|p| !p.exists()).unwrap()
}

fn ffmpeg(bin: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new(bin).arg("-hide_banner").arg("-loglevel").arg("error").arg("-y").args(args).output().map_err(|e| format!("cannot run ffmpeg: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!("ffmpeg failed: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

fn audio_ext(codec: &str) -> &str {
    match codec {
        "aac" => "m4a",
        "opus" => "ogg",
        _ => "mka",
    }
}

/// Copy the first audio track of `source` into a temp file in `dir`; returns it and its extension.
fn extract_audio(bin: &Path, source: &str, dir: &Path) -> Result<(PathBuf, String), String> {
    let copy = ["-i", source, "-map", "0:a:0", "-c", "copy"];
    // The framecrc header identifies the copied stream even on installs without ffprobe.
    let header = ffmpeg(bin, &[&copy[..], &["-frames:a", "0", "-f", "framecrc", "pipe:1"]].concat())
        .map_err(|e| format!("Could not read the audio track: {e}"))?;
    let header = String::from_utf8_lossy(&header);
    let codec = header.lines().find_map(|line| line.strip_prefix("#codec_id 0: ")).ok_or("ffmpeg did not report the audio codec")?;
    let ext = audio_ext(codec.trim());
    let tmp = partial_path(dir, ext);
    let path = tmp.to_string_lossy();
    if let Err(e) = ffmpeg(bin, &[&copy[..], &[path.as_ref()]].concat()) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Could not extract audio: {e}"));
    }
    Ok((tmp, ext.to_string()))
}

const NO_GIF: &str = "saved as MP4 without sound, GIF needs ffmpeg";

/// A looping GIF of the silent video `source`, with a palette of its own.
fn to_gif(bin: &Path, source: &str, to: &Path) -> Result<(), String> {
    let filter = "[0:v:0]split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle";
    ffmpeg(bin, &["-i", source, "-filter_complex", filter, "-loop", "0", &to.to_string_lossy()]).map(|_| ())
}

fn size(path: &str) -> u64 {
    std::fs::metadata(path).map_or(0, |m| m.len())
}

/// Temp files carry this prefix, so a sweep can tell them from the user's own files.
const PARTIAL: &str = ".dlpart-";

/// A fresh temp name beside the final files (same folder, so the rename is atomic); the extension
/// is kept because ffmpeg picks the container from it.
fn partial_path(dir: &Path, ext: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    dir.join(format!("{PARTIAL}{}-{}.{ext}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)))
}

/// Give the finished temp file `tmp` its final name `dir/stem.ext` (or `stem (n).ext`). The final
/// file only ever appears complete, and two jobs finishing together never pick the same name.
fn publish(tmp: &Path, dir: &Path, stem: &str, ext: &str) -> Result<PathBuf, String> {
    static NAMING: Mutex<()> = Mutex::new(());
    let _g = NAMING.lock().unwrap_or_else(|e| e.into_inner());
    let target = unique_path(dir, stem, ext);
    std::fs::rename(tmp, &target).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
    Ok(target)
}

/// Move a downloaded file to `dir/stem.ext`: a rename on the same filesystem, otherwise a copy to a
/// temp name. Either way the file reaches its final name complete.
fn move_file(from: &Path, dir: &Path, stem: &str, ext: &str) -> Result<PathBuf, String> {
    let tmp = partial_path(dir, ext);
    let copied = std::fs::rename(from, &tmp).is_err();
    if copied {
        std::fs::copy(from, &tmp).and_then(|_| std::fs::File::open(&tmp)?.sync_all()).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("cannot write {}: {e}", dir.display())
        })?;
    }
    let target = publish(&tmp, dir, stem, ext)?;
    if copied {
        let _ = std::fs::remove_file(from);
    }
    Ok(target)
}

/// Remove temp files that an interrupted run left in `dir` (older than an hour, so one being written
/// by a run in progress stays). Only names with our own prefix are touched.
fn sweep_partials(dir: &Path) {
    let old = |m: &std::fs::Metadata| m.modified().ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a > Duration::from_secs(3600));
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(PARTIAL)) {
            if e.metadata().is_ok_and(|m| m.is_file() && old(&m)) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

/// Copy the part `cut` out of `whole`, whose first moment is `begins` seconds into the video, to a temp file
/// in `dir`. Returns it with where it really starts: MP4 plays from the exact moment (an edit list hides
/// what comes before), the other video containers from the keyframe before it.
fn cut_out(bin: &Path, ffprobe: Option<&Path>, whole: &Path, begins: f64, cut: &Cut, video: bool, dir: &Path, ext: &str) -> Result<(PathBuf, f64), String> {
    let source = whole.to_string_lossy();
    // Past the end ffmpeg would quietly copy the last keyframe's stretch.
    if let Some(length) = ffprobe.and_then(|p| probe_file(p, whole).ok()).and_then(|p| probe_seconds(&p["format"]["duration"])) {
        crate::part::check_start(cut.start, begins + length)?;
    }
    let from = format!("{:.3}", (cut.start - begins).max(0.0));
    let mut start = cut.start;
    let edit_list = matches!(ext, "mp4" | "m4a" | "mov");
    if video && !edit_list {
        // The first packet ffmpeg will copy.
        let first = ffmpeg(bin, &["-ss", &from, "-copyts", "-i", &source, "-map", "0:v:0", "-c", "copy", "-frames:v", "1", "-f", "framecrc", "pipe:1"])?;
        start = keyframe(&String::from_utf8_lossy(&first)).map_or(start, |t| (begins + t).min(start));
    }
    let length = cut.end.map(|end| format!("{:.3}", end - cut.start));
    crate::storage::preflight(dir, size(&source))?;
    let tmp = partial_path(dir, ext);
    let to = tmp.to_string_lossy();
    let mut args = vec!["-ss", &from, "-i", &source];
    if let Some(length) = &length {
        args.extend(["-t", length]);
    }
    args.extend(["-map", "0:v?", "-map", "0:a?", "-c", "copy"]);
    if ext == "flac" {
        args.extend(["-c:a", "flac"]); // a copy keeps the whole file's length in its header; this loses nothing
    }
    if !edit_list {
        args.extend(["-avoid_negative_ts", "make_zero"]);
    }
    args.push(&to);
    ffmpeg(bin, &args).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok((tmp, start))
}

/// The time of the first video packet in `framecrc` output, in seconds.
fn keyframe(crc: &str) -> Option<f64> {
    let (n, d) = crc.lines().find_map(|l| l.strip_prefix("#tb 0: ")?.split_once('/'))?;
    let mut row = crc.lines().find(|l| l.starts_with("0,"))?.split(',').map(str::trim);
    Some(row.nth(2)?.parse::<f64>().ok()? * n.parse::<f64>().ok()? / d.parse::<f64>().ok()?)
}

pub struct LocalResult {
    pub files: Vec<String>,
    pub note: Option<&'static str>,
}

pub fn local(out: &Output, out_dir: &Path, ffmpeg_bin: Option<&Path>) -> Result<LocalResult, String> {
    let dir = match &out.folder {
        Some(f) => out_dir.join(f),
        None => out_dir.to_path_buf(),
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    sweep_partials(&dir);
    let part = |r: Role| out.parts.iter().find(|p| p.role == r);
    let legacy_pair = part(Role::Video).zip(part(Role::Audio)).map(|_| ExpectedMedia { video: true, audio: true, duration_seconds: None });
    let expected = out.expected_media.as_ref().or(legacy_pair.as_ref());
    let ffprobe = expected.and_then(|_| find_program("ffprobe"));
    let check = |path: &Path| match (expected, ffprobe.as_deref()) {
        (Some(expected), Some(bin)) => validate_file(bin, path, expected),
        _ => Ok(()),
    };
    if out.cut.is_some() && ffmpeg_bin.is_none() {
        return Err("Saving a part needs ffmpeg; install it, or save the whole video".into());
    }
    // MPEG-TS cannot be cut at a keyframe: ffmpeg would begin at the next one.
    let ext = if out.cut.is_some() && out.ext == "ts" { "mp4" } else { out.ext.as_str() };
    let part_start = std::cell::Cell::new(out.cut.map_or(0.0, |c| c.start));
    let check_generated = |path: PathBuf| {
        if let Err(e) = check(&path) {
            let _ = std::fs::remove_file(&path);
            return Err(e);
        }
        Ok(path)
    };
    // Cut the joined file `whole` when only a part is wanted, check it and give it its name.
    let finish = |whole: PathBuf, begins: f64, ext: &str| -> Result<PathBuf, String> {
        let Some((cut, bin)) = out.cut.as_ref().zip(ffmpeg_bin) else {
            return publish(&check_generated(whole)?, &dir, &out.stem, ext);
        };
        let done = cut_out(bin, ffprobe.as_deref(), &whole, begins, cut, expected.is_none_or(|e| e.video), &dir, ext);
        let _ = std::fs::remove_file(&whole);
        let (tmp, start) = done?;
        part_start.set(start);
        let expected = expected.map(|e| ExpectedMedia { duration_seconds: e.duration_seconds.map(|d| d + (cut.start - start).round() as u64), ..e.clone() });
        if let Some((e, bin)) = expected.zip(ffprobe.as_deref()) {
            validate_file(bin, &tmp, &e).inspect_err(|_| {
                let _ = std::fs::remove_file(&tmp);
            })?;
        }
        publish(&tmp, &dir, &out.stem, ext)
    };
    let mut results = Vec::new();
    let mut gif_note = None;
    let main = match (part(Role::Video), part(Role::Audio), part(Role::Media)) {
        (Some(v), Some(a), _) => {
            let bin = ffmpeg_bin.ok_or("ffmpeg is needed to merge separate video and audio streams")?;
            crate::storage::preflight(&dir, size(&v.path) + size(&a.path))?;
            let tmp = partial_path(&dir, ext);
            let t = tmp.to_string_lossy();
            // ffmpeg starts each file at zero, but a part's sound and picture begin at different moments.
            let starts = v.starts.zip(a.starts);
            let begins = starts.map_or(0.0, |(v, a)| v.min(a));
            let offsets = starts.map(|(v, a)| [v, a].map(|t| format!("{:.6}", t - begins)));
            let mut args = Vec::new();
            for (i, path) in [&v.path, &a.path].into_iter().enumerate() {
                if let Some(o) = &offsets {
                    args.extend(["-itsoffset", o[i].as_str()]);
                }
                args.extend(["-i", path]);
            }
            args.extend(["-map", "0:v:0", "-map", "1:a:0", "-c", "copy"]);
            if a.ext == "ts" || a.ext == "aac" {
                args.extend(["-bsf:a", "aac_adtstoasc"]);
            }
            if offsets.is_none() && (v.ext == "ts" || a.ext == "ts") {
                // HLS cut from a longer stream keeps its source clock (Twitch VODs start at 62 s).
                args.extend(["-avoid_negative_ts", "make_zero"]);
            }
            args.push(&t);
            ffmpeg(bin, &args).inspect_err(|_| {
                let _ = std::fs::remove_file(&tmp);
            })?;
            Some(finish(tmp, begins, ext)?)
        }
        (None, Some(a), None) => {
            let bin = ffmpeg_bin.ok_or("Audio-only download needs ffmpeg to extract audio from the video; install ffmpeg and run without --no-ffmpeg")?;
            crate::storage::preflight(&dir, size(&a.path))?;
            let (tmp, ext) = extract_audio(bin, &a.path, &dir)?;
            Some(finish(tmp, a.starts.unwrap_or(0.0), &ext)?)
        }
        (_, _, Some(m)) if out.convert.as_deref() == Some("gif") => {
            let tmp = partial_path(&dir, "gif");
            // Without an ffmpeg that can make GIFs the picture itself is kept: a silent MP4.
            match ffmpeg_bin.map(|bin| to_gif(bin, &m.path, &tmp).and_then(|_| check(&tmp))) {
                Some(Ok(())) => Some(publish(&tmp, &dir, &out.stem, "gif")?),
                failed => {
                    let _ = std::fs::remove_file(&tmp);
                    let source = Path::new(&m.path);
                    check(source)?;
                    gif_note = Some(if failed.is_none() { NO_GIF } else { "saved as MP4 without sound, ffmpeg could not make the GIF" });
                    Some(move_file(source, &dir, &out.stem, &m.ext)?)
                }
            }
        }
        (_, _, Some(m)) => {
            // Fragmented MP4 (concatenated HLS fMP4 segments) keeps the source clock, e.g. a
            // Twitch VOD that "starts" at 62 s; a plain remux makes a regular, zero-based MP4.
            let wanted = ext != m.ext || out.cut.is_some() || fragmented(&m.path);
            match ffmpeg_bin {
                Some(bin) if wanted => {
                    crate::storage::preflight(&dir, size(&m.path))?;
                    let tmp = partial_path(&dir, ext);
                    let t = tmp.to_string_lossy();
                    // Video and audio only: copying a data track (Kick's timed ID3) into MP4 makes
                    // ffmpeg exit 0 with a file that has no moov box.
                    let mut args = vec!["-i", &m.path, "-map", "0:v?", "-map", "0:a?", "-c", "copy"];
                    if m.ext == "ts" {
                        args.extend(["-bsf:a", "aac_adtstoasc", "-avoid_negative_ts", "make_zero"]);
                    }
                    if out.ext == "opus" {
                        args.extend(["-vn"]);
                    }
                    args.push(&t);
                    ffmpeg(bin, &args).inspect_err(|_| {
                        let _ = std::fs::remove_file(&tmp);
                    })?;
                    Some(finish(tmp, m.starts.unwrap_or(0.0), ext)?)
                }
                _ => {
                    // No container change possible or needed: keep the bytes as served.
                    let source = Path::new(&m.path);
                    check(source)?;
                    Some(move_file(source, &dir, &out.stem, &m.ext)?)
                }
            }
        }
        _ => None,
    };
    let stem = main
        .as_ref()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| out.stem.clone());
    if let Some(m) = main {
        results.push(m.to_string_lossy().into_owned());
    }
    for s in out.parts.iter().filter(|p| p.role == Role::Subtitle) {
        let mut file = PathBuf::from(&s.path);
        if let Some(cut) = &out.cut {
            let Some(part) = crate::part::cut_subtitle_file(&file, part_start.get(), cut.end)? else { continue };
            file = part;
        }
        let target = move_file(&file, &dir, &format!("{stem}.{}", s.lang.as_deref().unwrap_or("und")), &s.ext)?;
        results.push(target.to_string_lossy().into_owned());
    }
    if results.is_empty() {
        return Err("Nothing was downloaded".into());
    }
    Ok(LocalResult {
        files: results,
        note: gif_note.or((expected.is_some() && ffprobe.is_none()).then_some("Media validation skipped because ffprobe was not found")),
    })
}

fn validate_file(bin: &Path, path: &Path, expected: &ExpectedMedia) -> Result<(), String> {
    validate_probe(&probe_file(bin, path)?, expected).map_err(|e| format!("Media validation failed: {e}"))
}

fn probe_file(bin: &Path, path: &Path) -> Result<Value, String> {
    let result = Command::new(bin)
        .args(["-v", "error", "-of", "json", "-show_entries", "stream=codec_type,duration:stream_disposition=attached_pic:format=duration", "-i"])
        .arg(path)
        .output()
        .map_err(|e| format!("Media validation failed: cannot run ffprobe: {e}"))?;
    if !result.status.success() {
        return Err(format!("Media validation failed: ffprobe could not read the file ({})", String::from_utf8_lossy(&result.stderr).trim()));
    }
    serde_json::from_slice(&result.stdout).map_err(|e| format!("Media validation failed: invalid ffprobe output ({e})"))
}

fn probe_seconds(value: &Value) -> Option<f64> {
    value.as_str()?.parse::<f64>().ok().filter(|d| d.is_finite() && *d > 0.0)
}

fn validate_probe(probe: &Value, expected: &ExpectedMedia) -> Result<(), String> {
    let streams = probe["streams"].as_array().ok_or("no media tracks found")?;
    let video = streams.iter().any(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"].as_i64() != Some(1));
    let audio = streams.iter().any(|s| s["codec_type"] == "audio");
    if expected.video && !video {
        return Err("missing video track".into());
    }
    if expected.audio && !audio {
        return Err("missing audio track".into());
    }
    if expected.audio && !expected.video && video {
        return Err("audio-only file contains a video track".into());
    }
    if let Some(wanted) = expected.duration_seconds {
        let actual = probe_seconds(&probe["format"]["duration"])
            .or_else(|| streams.iter().filter(|s| s["codec_type"] == "audio" || s["codec_type"] == "video")
                .filter_map(|s| probe_seconds(&s["duration"])).reduce(f64::max))
            .ok_or("could not determine the file duration")?;
        // Allow for rounded site metadata and timing differences introduced by remuxing.
        let tolerance = (wanted as f64 * 0.02).clamp(2.0, 10.0);
        if (actual - wanted as f64).abs() > tolerance {
            return Err(format!("expected about {wanted} s but found {actual:.2} s (tolerance {tolerance:.2} s)"));
        }
    }
    Ok(())
}

fn find_program(name: &str) -> Option<PathBuf> {
    let exe = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(&exe)).find(|p| p.is_file()))
}

/// Locate an ffmpeg executable on PATH.
pub fn find_ffmpeg() -> Option<PathBuf> {
    find_program("ffmpeg")
}

/// Whether an MP4 is fragmented (a `moof` box in its first megabyte).
fn fragmented(path: &str) -> bool {
    use std::io::Read;
    let mut head = Vec::new();
    std::fs::File::open(path).and_then(|f| f.take(1 << 20).read_to_end(&mut head)).is_ok() && head.windows(4).any(|w| w == b"moof")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Part;

    #[test]
    fn audio_copy_uses_a_container_for_the_actual_codec() {
        assert_eq!(audio_ext("aac"), "m4a");
        assert_eq!(audio_ext("opus"), "ogg");
        assert_eq!(audio_ext("ac3"), "mka");
    }

    #[test]
    fn validation_checks_tracks_and_duration() {
        let mut expected = ExpectedMedia { audio: true, video: true, duration_seconds: Some(100) };
        let mut probe = serde_json::json!({
            "streams": [{"codec_type": "video"}, {"codec_type": "audio"}],
            "format": {"duration": "99.5"}
        });
        assert!(validate_probe(&probe, &expected).is_ok());
        expected.video = false;
        assert_eq!(validate_probe(&probe, &expected).unwrap_err(), "audio-only file contains a video track");
        probe["streams"][0]["disposition"] = serde_json::json!({"attached_pic": 1});
        assert!(validate_probe(&probe, &expected).is_ok());
        expected.video = true;
        assert_eq!(validate_probe(&probe, &expected).unwrap_err(), "missing video track");
        expected.video = false;
        probe["format"]["duration"] = Value::String("N/A".into());
        assert_eq!(validate_probe(&probe, &expected).unwrap_err(), "could not determine the file duration");
        probe["streams"][1]["duration"] = Value::String("102".into());
        assert!(validate_probe(&probe, &expected).is_ok());
        probe["streams"][1]["duration"] = Value::String("75".into());
        assert!(validate_probe(&probe, &expected).unwrap_err().contains("expected about 100 s but found 75.00 s"));
        probe["streams"][1]["codec_type"] = Value::String("data".into());
        assert_eq!(validate_probe(&probe, &expected).unwrap_err(), "missing audio track");
    }

    #[test]
    fn long_unicode_title_with_duplicate_and_caption() {
        use crate::jobs::{Part, sanitize};

        let dir = std::env::temp_dir().join(format!("dl-unicode-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let part = |ext: &str, role, lang| {
            let path = dir.join(format!("input.{ext}"));
            std::fs::write(&path, ext).unwrap();
            Part { role, path: path.to_string_lossy().into_owned(), ext: ext.into(), lang, starts: None }
        };
        let out = Output {
            stem: sanitize(&"खेल🏏".repeat(25)),
            ext: "mp4".into(),
            folder: None,
            parts: vec![part("mp4", Role::Media, None), part("vtt", Role::Subtitle, Some("hi".into()))],
            expected_media: None,
            convert: None,
                cut: None,
        };
        std::fs::write(dir.join(format!("{}.mp4", out.stem)), "original").unwrap();
        let files = local(&out, &dir, None).unwrap();
        let base = dir.join(format!("{} (1)", out.stem));
        assert_eq!(std::fs::read_to_string(base.with_extension("mp4")).unwrap(), "mp4");
        assert_eq!(std::fs::read_to_string(base.with_extension("hi.vtt")).unwrap(), "vtt");
        assert_eq!(files.files.len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn tmp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[cfg(unix)]
    fn fake_ffmpeg(dir: &Path, ok: bool) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let bin = dir.join(if ok { "ffmpeg-ok" } else { "ffmpeg-bad" });
        // Writes some output to its last argument, then succeeds or fails like ffmpeg does.
        std::fs::write(&bin, format!("#!/bin/sh\nfor a; do last=$a; done\necho muxed > \"$last\"\nexit {}\n", if ok { 0 } else { 1 })).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        bin
    }

    /// The final name only ever holds a complete file: a failed remux leaves nothing behind, and a
    /// successful one leaves no temp file and never replaces an existing file.
    #[cfg(unix)]
    #[test]
    fn remux_publishes_atomically_and_cleans_up() {
        use crate::jobs::Part;
        let (work, out_dir) = (tmp_dir("remux-work"), tmp_dir("remux-out"));
        let path = work.join("in.ts");
        std::fs::write(&path, "ts").unwrap();
        let part = Part { role: Role::Media, path: path.to_string_lossy().into_owned(), ext: "ts".into(), lang: None, starts: None };
        let out = Output { stem: "clip".into(), ext: "mp4".into(), folder: None, parts: vec![part], expected_media: None, convert: None, cut: None };
        assert!(local(&out, &out_dir, Some(&fake_ffmpeg(&work, false))).is_err());
        assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 0, "no partial or final file after a failed remux");
        std::fs::write(out_dir.join("clip.mp4"), "mine").unwrap();
        let files = local(&out, &out_dir, Some(&fake_ffmpeg(&work, true))).unwrap().files;
        assert_eq!(files, vec![out_dir.join("clip (1).mp4").to_string_lossy()]);
        assert_eq!(std::fs::read_to_string(out_dir.join("clip (1).mp4")).unwrap(), "muxed\n");
        assert_eq!(std::fs::read_to_string(out_dir.join("clip.mp4")).unwrap(), "mine", "an existing file is never replaced");
        assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 2, "no temp file left");
        std::fs::remove_dir_all(work).unwrap();
        std::fs::remove_dir_all(out_dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_first_packet_gives_the_keyframe() {
        let crc = "#software: x\n#tb 0: 1/1000\n#media_type 0: video\n0,      10000,      10000,       40,     5000, 0x1\n";
        assert_eq!(keyframe(crc), Some(10.0));
        assert_eq!(keyframe("#tb 0: 1/1000\n"), None);
    }

    #[test]
    fn a_part_is_cut_out_with_its_subtitles() {
        // Needs the real programs.
        let Some(bin) = find_ffmpeg().filter(|_| find_program("ffprobe").is_some()) else { return };
        let d = tmp_dir("part");
        let (whole, subs) = (d.join("whole.mp4"), d.join("s.vtt"));
        ffmpeg(&bin, &["-f", "lavfi", "-i", "testsrc=s=64x64:r=10:d=12", "-f", "lavfi", "-i", "sine=d=12", "-c:v", "mpeg4", "-g", "20", "-c:a", "aac", &whole.to_string_lossy()]).unwrap();
        std::fs::write(&subs, "WEBVTT\n\n00:01.000 --> 00:02.000\nbefore\n\n00:06.000 --> 00:07.000\ninside\n").unwrap();
        let part = |role, path: &Path, ext: &str| Part { role, path: path.to_string_lossy().into(), ext: ext.into(), lang: Some("en".into()), starts: None };
        let out = |start, end: f64| Output {
            stem: "x".into(), ext: "mp4".into(), folder: None, convert: None,
            parts: vec![part(Role::Media, &whole, "mp4"), part(Role::Subtitle, &subs, "vtt")],
            expected_media: Some(ExpectedMedia { video: true, audio: true, duration_seconds: Some((end - start) as u64) }),
            cut: Some(Cut { start, end: Some(end) }),
        };
        let saved = local(&out(5.0, 9.0), &d.join("out"), Some(&bin)).unwrap().files;
        let length = probe_seconds(&probe_file(&find_program("ffprobe").unwrap(), Path::new(&saved[0])).unwrap()["format"]["duration"]).unwrap();
        assert!((length - 4.0).abs() < 0.2, "{length}");
        let text = std::fs::read_to_string(&saved[1]).unwrap();
        assert!(text.contains("00:00:01.000 --> 00:00:02.000") && !text.contains("before"), "{text}");
        assert!(whole.exists() && std::fs::read_to_string(&subs).unwrap().contains("before"), "a second run must find both whole");
        assert!(local(&out(20.0, 24.0), &d.join("late"), Some(&bin)).err().unwrap().contains("begins after the end"));
        assert!(local(&out(5.0, 9.0), &d.join("none"), None).err().unwrap().contains("needs ffmpeg"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_gif_is_made_or_left_as_the_silent_video() {
        let dir = std::env::temp_dir().join(format!("dl-gif-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (ok, name) in [(Some(true), "post.gif"), (Some(false), "post.mp4"), (None, "post (1).mp4")] {
            let source = dir.join("media.mp4");
            std::fs::write(&source, b"silent").unwrap();
            let out = Output {
                stem: "post".into(),
                ext: "gif".into(),
                folder: None,
                parts: vec![crate::jobs::Part { role: Role::Media, path: source.to_string_lossy().into(), ext: "mp4".into(), lang: None, starts: None }],
                expected_media: None,
                convert: Some("gif".into()),
                cut: None,
            };
            let bin = ok.map(|ok| fake_ffmpeg(&dir, ok));
            let r = local(&out, &dir.join("out"), bin.as_deref()).unwrap();
            assert_eq!(r.files, [dir.join("out").join(name).to_string_lossy()]);
            assert_eq!((r.note.is_some(), r.note == Some(NO_GIF)), (ok != Some(true), ok.is_none()));
        }
        assert_eq!(std::fs::read_dir(dir.join("out")).unwrap().count(), 3, "no temp file stays");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn simultaneous_publishes_get_different_names() {
        let dir = tmp_dir("race");
        let names: Vec<PathBuf> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..8)
                .map(|i| {
                    let dir = &dir;
                    s.spawn(move || {
                        let src = dir.join(format!("src{i}.bin"));
                        std::fs::write(&src, i.to_string()).unwrap();
                        move_file(&src, dir, "same", "mp4").unwrap()
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut contents: Vec<String> = names.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect();
        contents.sort();
        assert_eq!(contents, (0..8).map(|i| i.to_string()).collect::<Vec<_>>(), "every file survived under its own name");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sweep_removes_only_old_partials() {
        let dir = tmp_dir("sweep-partials");
        let old = partial_path(&dir, "mp4");
        let young = partial_path(&dir, "mp4");
        let mine = dir.join("notes.dlpart.mp4");
        for p in [&old, &young, &mine] {
            std::fs::write(p, "x").unwrap();
        }
        let two_hours_ago = std::time::SystemTime::now() - Duration::from_secs(7200);
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(two_hours_ago).unwrap();
        sweep_partials(&dir);
        assert!(!old.exists() && young.exists() && mine.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unique_names() {
        let d = std::env::temp_dir().join(format!("dl-uniq-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(unique_path(&d, "a", "mp4"), d.join("a.mp4"));
        std::fs::write(d.join("a.mp4"), b"x").unwrap();
        assert_eq!(unique_path(&d, "a", "mp4"), d.join("a (1).mp4"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
