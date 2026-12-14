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

fn ffmpeg(bin: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new(bin).arg("-hide_banner").arg("-loglevel").arg("error").arg("-y").args(args).output().map_err(|e| format!("cannot run ffmpeg: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("ffmpeg failed: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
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
            args.push(&t);
            ffmpeg(bin, &args)?;
            Some(target)
        }
        (_, _, Some(m)) => {
            let wanted = out.ext != m.ext;
            match ffmpeg_bin {
                Some(bin) if wanted => {
                    let target = unique_path(&dir, &out.stem, &out.ext);
                    let t = target.to_string_lossy();
                    let mut args = vec!["-i", &m.path, "-map", "0", "-c", "copy"];
                    if m.ext == "ts" {
                        args.extend(["-bsf:a", "aac_adtstoasc"]);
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
    fn unique_names() {
        let d = std::env::temp_dir().join(format!("dl-uniq-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(unique_path(&d, "a", "mp4"), d.join("a.mp4"));
        std::fs::write(d.join("a.mp4"), b"x").unwrap();
        assert_eq!(unique_path(&d, "a", "mp4"), d.join("a (1).mp4"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
