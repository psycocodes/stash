//! Small pictures for the clients' lists: a job's picture from its site, or one made from a saved file.
//! Kept in `<data>/thumbs`, oldest use first out.

use crate::http::Http;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::SystemTime;

const CACHE_BYTES: u64 = 64 << 20;
/// A site's picture larger than this is not fetched.
const MAX_FETCH: u64 = 3 << 20;
/// Without ffmpeg to shrink it, a picture up to this size is used as it is.
const MAX_AS_IS: u64 = 512 << 10;
/// Longest wanted side, in pixels: a tile on a high-density phone.
const SIDE: u32 = 360;

/// The content type of a picture browsers show, from its first bytes.
pub fn image_type(b: &[u8]) -> Option<&'static str> {
    match b {
        [0xff, 0xd8, 0xff, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

/// A picture as an address a page can show without another request.
pub fn data_url(b: &[u8]) -> Option<String> {
    Some(format!("data:{};base64,{}", image_type(b)?, crate::extract::audiomack::base64_encode(b)))
}

fn head(path: &Path) -> [u8; 16] {
    let mut b = [0; 16];
    let _ = std::fs::File::open(path).and_then(|mut f| f.read(&mut b));
    b
}

pub struct Thumbs {
    dir: PathBuf,
    max: u64,
    /// A page of tiles asks for many at once: a few are made at a time, and the same one only once.
    busy: [Mutex<()>; 4],
}

impl Thumbs {
    pub fn new(data: &Path) -> Thumbs {
        Thumbs { dir: data.join("thumbs"), max: CACHE_BYTES, busy: Default::default() }
    }

    /// The picture at a web address.
    pub fn remote(&self, http: &Http, url: &str, ffmpeg: Option<&Path>) -> Option<Vec<u8>> {
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return None;
        }
        self.cached(&url, |out| {
            let s = http.open(url, &[], None).ok()?;
            if s.status != 200 {
                return None;
            }
            let mut b = Vec::new();
            s.reader.take(MAX_FETCH + 1).read_to_end(&mut b).ok()?;
            if b.len() as u64 > MAX_FETCH {
                return None;
            }
            image_type(&b)?;
            let raw = out.with_extension("raw");
            std::fs::write(&raw, &b).ok()?;
            let made = picture(&raw, out, ffmpeg);
            let _ = std::fs::remove_file(&raw);
            made.then_some(())
        })
    }

    /// A picture of a saved file: a photo or GIF itself, a video's frame, an audio file's cover.
    pub fn file(&self, path: &Path, ffmpeg: Option<&Path>) -> Option<Vec<u8>> {
        let m = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
        self.cached(&(path, m.len(), m.modified().ok()), |out| {
            if !picture(path, out, ffmpeg) {
                std::fs::write(out, b"").ok()?; // remembered, so a file without a picture is not opened again
            }
            Some(())
        })
    }

    /// The bytes kept under `key`, made by `make` the first time. An empty file means there is none.
    fn cached(&self, key: &impl Hash, make: impl FnOnce(&Path) -> Option<()>) -> Option<Vec<u8>> {
        let mut h = std::hash::DefaultHasher::new();
        key.hash(&mut h);
        let hash = h.finish();
        let file = self.dir.join(format!("{hash:016x}"));
        let _one = self.busy[hash as usize % self.busy.len()].lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(f) = std::fs::File::options().append(true).open(&file) {
            let _ = f.set_modified(SystemTime::now());
        } else {
            std::fs::create_dir_all(&self.dir).ok()?;
            let tmp = file.with_extension("tmp");
            if make(&tmp).is_none() {
                let _ = std::fs::remove_file(&tmp);
                return None;
            }
            std::fs::rename(&tmp, &file).ok()?;
            self.prune();
        }
        std::fs::read(&file).ok().filter(|b| !b.is_empty())
    }

    fn prune(&self) {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return };
        let mut all: Vec<(SystemTime, u64, PathBuf)> = rd.flatten().filter_map(|e| e.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len(), e.path())))).collect();
        let mut size: u64 = all.iter().map(|f| f.1).sum();
        if size <= self.max {
            return;
        }
        all.sort();
        for (_, len, path) in all {
            if size <= self.max / 10 * 9 {
                break;
            }
            if std::fs::remove_file(path).is_ok() {
                size -= len;
            }
        }
    }
}

/// Write a small picture of `from` to `out`. Whether there is one.
fn picture(from: &Path, out: &Path, ffmpeg: Option<&Path>) -> bool {
    let image = image_type(&head(from)).is_some();
    if let Some(bin) = ffmpeg {
        // Many videos open on black: a second in is better, where there is one.
        for skip in if image { &["0"][..] } else { &["1", "0"] } {
            let made = Command::new(bin)
                .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-protocol_whitelist", "file", "-ss", skip, "-i"])
                .arg(from)
                .args(["-map", "0:v:0", "-frames:v", "1", "-vf"])
                .arg(format!("scale='min({SIDE},iw)':'min({SIDE},ih)':force_original_aspect_ratio=increase"))
                .args(["-q:v", "4", "-f", "mjpeg"])
                .arg(out)
                .output()
                .is_ok_and(|o| o.status.success());
            if made && image_type(&head(out)).is_some() {
                return true;
            }
        }
    }
    image && std::fs::metadata(from).is_ok_and(|m| m.len() <= MAX_AS_IS) && std::fs::copy(from, out).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_small_pictures_and_stays_under_its_limit() {
        let d = std::env::temp_dir().join(format!("dl-thumbs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let t = Thumbs { max: 5000, ..Thumbs::new(&d) };
        let photo = |n: usize| {
            let p = d.join(format!("{n}.gif"));
            std::fs::write(&p, [b"GIF89a".as_slice(), &vec![n as u8; 1000]].concat()).unwrap();
            p
        };
        for n in 0..12 {
            assert_eq!(t.file(&photo(n), None).unwrap().len(), 1006);
        }
        assert!(crate::storage::dir_size(&d.join("thumbs")) <= 5000);
        assert_eq!(data_url(b"GIF89a").as_deref(), Some("data:image/gif;base64,R0lGODlh"));
        let text = d.join("a.txt");
        std::fs::write(&text, b"words").unwrap();
        assert!(t.file(&text, None).is_none() && t.file(&d.join("gone"), None).is_none());
        assert!(t.remote(&Http::offline(), "file:///etc/passwd", None).is_none());
        std::fs::remove_dir_all(d).unwrap();
    }
}
