//! Streaming animated-GIF writer behind `Core.gifBegin/gifFrame/gifEnd`. The Android finaliser decodes
//! the X MP4 with MediaCodec and passes ARGB frames here, so only one frame is held in memory.

use gif::{Encoder, Frame, Repeat};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// NeuQuant speed: the crate's recommended quality/speed trade-off.
const SPEED: i32 = 10;
const TRAILER: u8 = 0x3B;

struct Session {
    enc: Encoder<BufWriter<File>>,
    path: PathBuf,
    width: u16,
    height: u16,
    delay: u16,
}

static SESSIONS: Mutex<BTreeMap<i64, Session>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicI64 = AtomicI64::new(1);
static LAST_ERROR: Mutex<String> = Mutex::new(String::new());

fn sessions() -> MutexGuard<'static, BTreeMap<i64, Session>> {
    SESSIONS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Open `path` for a loop-forever GIF of `width` x `height`. Frames get `delay_cs` centiseconds.
pub fn begin(path: &str, width: i32, height: i32, delay_cs: i32) -> Result<i64, String> {
    let dim = |v: i32| u16::try_from(v).ok().filter(|&d| d > 0).ok_or_else(|| format!("GIF size {v} is outside 1–65535"));
    let (width, height) = (dim(width)?, dim(height)?);
    let delay = u16::try_from(delay_cs).map_err(|_| format!("GIF frame delay {delay_cs} is outside 0–65535 centiseconds"))?;
    let path = PathBuf::from(path);
    let file = File::create(&path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let mut enc = Encoder::new(BufWriter::new(file), width, height, &[]).map_err(|e| e.to_string())?;
    enc.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    sessions().insert(id, Session { enc, path, width, height, delay });
    Ok(id)
}

/// `begin` for the JNI side: 0 is the handle of a failed begin, and `end(0)` reports its error.
pub fn begin_or_record(path: &str, width: i32, height: i32, delay_cs: i32) -> i64 {
    begin(path, width, height, delay_cs).unwrap_or_else(|e| {
        *LAST_ERROR.lock().unwrap_or_else(PoisonError::into_inner) = e;
        0
    })
}

/// Append one frame of `width * height` pixels in Android's `0xAARRGGBB` order.
pub fn frame(handle: i64, argb: &[i32]) -> Result<(), String> {
    let mut sessions = sessions();
    let s = sessions.get_mut(&handle).ok_or("unknown or closed GIF handle")?;
    let n = s.width as usize * s.height as usize;
    if argb.len() != n {
        return Err(format!("GIF frame has {} pixels, expected {n}", argb.len()));
    }
    let mut rgba: Vec<u8> = argb
        .iter()
        .flat_map(|&p| {
            let p = p as u32;
            [(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]
        })
        .collect();
    let mut frame = Frame::from_rgba_speed(s.width, s.height, &mut rgba, SPEED);
    frame.delay = s.delay;
    s.enc.write_frame(&frame).map_err(|e| e.to_string())
}

/// Close the file and return `{path, bytes}`. `end(0)` returns the error of the last failed `begin`.
pub fn end(handle: i64) -> Result<Value, String> {
    let Some(s) = sessions().remove(&handle) else {
        if handle == 0 {
            return Err(LAST_ERROR.lock().unwrap_or_else(PoisonError::into_inner).clone());
        }
        return Err("unknown or closed GIF handle".into());
    };
    let Session { enc, path, .. } = s;
    // The encoder writes its trailer on drop and ignores write errors, so check the last byte below.
    drop(enc);
    let mut f = File::open(&path).map_err(|e| e.to_string())?;
    let bytes = f.metadata().map_err(|e| e.to_string())?.len();
    let mut last = [0_u8];
    f.seek(SeekFrom::End(-1)).and_then(|_| f.read_exact(&mut last)).map_err(|_| "GIF file is empty or truncated".to_string())?;
    if last[0] != TRAILER {
        return Err(format!("GIF file is incomplete after writing to {}", path.display()));
    }
    Ok(json!({ "path": path.to_string_lossy(), "bytes": bytes }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gif::{ColorOutput, DecodeOptions};

    #[test]
    fn three_frames_round_trip_with_loop_and_delay() {
        let path = std::env::temp_dir().join(format!("gifenc-{}.gif", std::process::id()));
        let path_str = path.to_string_lossy().into_owned();
        let h = begin(&path_str, 4, 2, 7).unwrap();
        let colours = [0xFFFF0000_u32, 0xFF00FF00, 0xFF0000FF];
        for c in colours {
            frame(h, &[c as i32; 8]).unwrap();
        }
        let out = end(h).unwrap();
        assert_eq!(out["path"], path_str);
        assert!(out["bytes"].as_u64().unwrap() > 0);

        let mut opts = DecodeOptions::new();
        opts.set_color_output(ColorOutput::RGBA);
        let mut dec = opts.read_info(File::open(&path).unwrap()).unwrap();
        assert_eq!((dec.width(), dec.height(), dec.repeat()), (4, 2, Repeat::Infinite));
        let mut seen = Vec::new();
        while let Some(f) = dec.read_next_frame().unwrap() {
            assert_eq!(f.delay, 7);
            seen.push(f.buffer[..4].to_vec());
        }
        assert_eq!(seen.len(), 3);
        // The colours survive quantisation exactly: a solid frame has a single palette entry.
        assert_eq!(seen[0], vec![255, 0, 0, 255]);
        assert_eq!(seen[2], vec![0, 0, 255, 255]);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn bad_handles_and_inputs_are_errors_not_undefined() {
        let dir = std::env::temp_dir().join(format!("gifenc-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.gif").to_string_lossy().into_owned();
        assert!(begin(&path, 0, 2, 1).unwrap_err().contains("outside"));
        assert!(begin(&path, 2, 70_000, 1).unwrap_err().contains("outside"));
        assert!(begin(&path, 2, 2, -1).unwrap_err().contains("delay"));
        assert!(begin(&dir.join("missing").join("x.gif").to_string_lossy(), 2, 2, 1).unwrap_err().contains("cannot create"));

        assert_eq!(begin_or_record(&dir.join("missing").join("y.gif").to_string_lossy(), 2, 2, 1), 0);
        assert!(end(0).unwrap_err().contains("cannot create"));

        let h = begin(&path, 2, 2, 1).unwrap();
        assert!(frame(h, &[0; 3]).unwrap_err().contains("expected 4"));
        assert!(frame(h + 1000, &[0; 4]).is_err());
        end(h).unwrap();
        assert!(end(h).is_err(), "double end");
        assert!(frame(h, &[0; 4]).is_err(), "frame after end");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
