//! Filesystem finaliser for desktop platforms (Linux, Windows).
//! Android has its own finaliser in Kotlin (MediaMuxer + Storage Access Framework).

use crate::jobs::{Output, Role};
use std::path::{Path, PathBuf};
use std::process::Command;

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

fn extract_audio(bin: &Path, source: &str, dir: &Path, stem: &str) -> Result<PathBuf, String> {
    let copy = ["-i", source, "-map", "0:a:0", "-c", "copy"];
    // The framecrc header identifies the copied stream even on installs without ffprobe.
    let header = ffmpeg(bin, &[&copy[..], &["-frames:a", "0", "-f", "framecrc", "pipe:1"]].concat())
        .map_err(|e| format!("Could not read the audio track: {e}"))?;
    let header = String::from_utf8_lossy(&header);
    let codec = header.lines().find_map(|line| line.strip_prefix("#codec_id 0: ")).ok_or("ffmpeg did not report the audio codec")?;
    let target = unique_path(dir, stem, audio_ext(codec.trim()));
    let path = target.to_string_lossy();
    if let Err(e) = ffmpeg(bin, &[&copy[..], &[path.as_ref()]].concat()) {
        let _ = std::fs::remove_file(&target);
        return Err(format!("Could not extract audio: {e}"));
    }
    Ok(target)
}

fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::rename(from, to).or_else(|_| std::fs::copy(from, to).map(|_| ()).and_then(|_| std::fs::remove_file(from))).map_err(|e| format!("cannot write {}: {e}", to.display()))
}

pub fn local(out: &Output, out_dir: &Path, ffmpeg_bin: Option<&Path>) -> Result<Vec<String>, String> {
    let dir = match &out.folder {
        Some(f) => out_dir.join(f),
        None => out_dir.to_path_buf(),
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let part = |r: Role| out.parts.iter().find(|p| p.role == r);
    let mut results = Vec::new();
    let main = match (part(Role::Video), part(Role::Audio), part(Role::Media)) {
        (Some(v), Some(a), _) => {
            let bin = ffmpeg_bin.ok_or("ffmpeg is needed to merge separate video and audio streams")?;
            let target = unique_path(&dir, &out.stem, &out.ext);
            let t = target.to_string_lossy();
            let mut args = vec!["-i", &v.path, "-i", &a.path, "-map", "0:v:0", "-map", "1:a:0", "-c", "copy"];
            if a.ext == "ts" || a.ext == "aac" {
                args.extend(["-bsf:a", "aac_adtstoasc"]);
            }
            if v.ext == "ts" || a.ext == "ts" {
                // HLS cut from a longer stream keeps its source clock (Twitch VODs start at 62 s).
                args.extend(["-avoid_negative_ts", "make_zero"]);
            }
            args.push(&t);
            ffmpeg(bin, &args)?;
            Some(target)
        }
        (None, Some(a), None) => {
            let bin = ffmpeg_bin.ok_or("Audio-only download needs ffmpeg to extract audio from the video; install ffmpeg and run without --no-ffmpeg")?;
            Some(extract_audio(bin, &a.path, &dir, &out.stem)?)
        }
        (_, _, Some(m)) => {
            // Fragmented MP4 (concatenated HLS fMP4 segments) keeps the source clock, e.g. a
            // Twitch VOD that "starts" at 62 s; a plain remux makes a regular, zero-based MP4.
            let wanted = out.ext != m.ext || fragmented(&m.path);
            match ffmpeg_bin {
                Some(bin) if wanted => {
                    let target = unique_path(&dir, &out.stem, &out.ext);
                    let t = target.to_string_lossy();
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
                    ffmpeg(bin, &args)?;
                    Some(target)
                }
                _ => {
                    // No container change possible or needed: keep the bytes as served.
                    let target = unique_path(&dir, &out.stem, &m.ext);
                    move_file(Path::new(&m.path), &target)?;
                    Some(target)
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
        let target = unique_path(&dir, &format!("{stem}.{}", s.lang.as_deref().unwrap_or("und")), &s.ext);
        move_file(Path::new(&s.path), &target)?;
        results.push(target.to_string_lossy().into_owned());
    }
    if results.is_empty() {
        return Err("Nothing was downloaded".into());
    }
    Ok(results)
}

/// Locate an ffmpeg executable on PATH.
pub fn find_ffmpeg() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(exe)).find(|p| p.is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_copy_uses_a_container_for_the_actual_codec() {
        assert_eq!(audio_ext("aac"), "m4a");
        assert_eq!(audio_ext("opus"), "ogg");
        assert_eq!(audio_ext("ac3"), "mka");
    }

    #[test]
    fn long_unicode_title_with_duplicate_and_caption() {
        use crate::jobs::{Part, sanitize};

        let dir = std::env::temp_dir().join(format!("dl-unicode-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let part = |ext: &str, role, lang| {
            let path = dir.join(format!("input.{ext}"));
            std::fs::write(&path, ext).unwrap();
            Part { role, path: path.to_string_lossy().into_owned(), ext: ext.into(), lang }
        };
        let out = Output {
            stem: sanitize(&"खेल🏏".repeat(25)),
            ext: "mp4".into(),
            folder: None,
            parts: vec![part("mp4", Role::Media, None), part("vtt", Role::Subtitle, Some("hi".into()))],
        };
        std::fs::write(dir.join(format!("{}.mp4", out.stem)), "original").unwrap();
        let files = local(&out, &dir, None).unwrap();
        let base = dir.join(format!("{} (1)", out.stem));
        assert_eq!(std::fs::read_to_string(base.with_extension("mp4")).unwrap(), "mp4");
        assert_eq!(std::fs::read_to_string(base.with_extension("hi.vtt")).unwrap(), "vtt");
        assert_eq!(files.len(), 2);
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

/// Whether an MP4 is fragmented (a `moof` box in its first megabyte).
fn fragmented(path: &str) -> bool {
    use std::io::Read;
    let mut head = Vec::new();
    std::fs::File::open(path).and_then(|f| f.take(1 << 20).read_to_end(&mut head)).is_ok() && head.windows(4).any(|w| w == b"moof")
}
