//! What the Vault page lists: the real folders and files inside the output folder. Folders are
//! real directories (playlists get one from the engine); nothing here is a placeholder.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, PartialEq)]
pub struct Folder {
    pub name: String,
    pub path: PathBuf,
    /// Visible entries inside, for the label under the folder.
    pub items: usize,
}

#[derive(Debug, PartialEq)]
pub struct File {
    pub name: String,
    pub path: PathBuf,
    /// Lower-case extension, etched on the sleeve; empty when the file has none.
    pub ext: String,
    pub size: u64,
    modified: SystemTime,
}

#[derive(Debug, Default, PartialEq)]
pub struct Listing {
    pub folders: Vec<Folder>,
    pub files: Vec<File>,
}

/// Hidden names and the finaliser's in-progress files (`.dlpart-…`) are not shown.
fn visible(name: &str) -> bool {
    !name.starts_with('.')
}

/// Folders by name, files newest first. A missing folder is an empty listing: the output folder
/// is created on the first save.
pub fn list(dir: &Path) -> Result<Listing, String> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Listing::default()),
        Err(e) => return Err(format!("cannot open {}: {e}", dir.display())),
    };
    let mut out = Listing::default();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(meta) = e.metadata() else { continue };
        if !visible(&name) {
            continue;
        }
        let path = e.path();
        if meta.is_dir() {
            let items = std::fs::read_dir(&path).map(|r| r.flatten().filter(|x| visible(&x.file_name().to_string_lossy())).count()).unwrap_or(0);
            out.folders.push(Folder { name, path, items });
        } else if meta.is_file() {
            let ext = path.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            out.files.push(File { name, path, ext, size: meta.len(), modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH) });
        }
    }
    out.folders.sort_by_key(|f| f.name.to_lowercase());
    out.files.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.name.cmp(&b.name)));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_real_folders_and_files_and_hides_partials() {
        let d = std::env::temp_dir().join(format!("stash-vault-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("Learn Rust/sub")).unwrap();
        std::fs::write(d.join("Learn Rust/01 - Intro.mp4"), b"v").unwrap();
        std::fs::write(d.join("Learn Rust/.dlpart-1-0.mp4"), b"x").unwrap();
        std::fs::create_dir_all(d.join("audio")).unwrap();
        std::fs::write(d.join("Clip.WEBM"), b"12345").unwrap();
        std::fs::write(d.join(".dlpart-9-9.mp4"), b"x").unwrap();
        std::fs::write(d.join("README"), b"r").unwrap();
        let l = list(&d).unwrap();
        assert_eq!(l.folders.iter().map(|f| (f.name.as_str(), f.items)).collect::<Vec<_>>(), vec![("audio", 0), ("Learn Rust", 2)]);
        let mut files: Vec<_> = l.files.iter().map(|f| (f.name.as_str(), f.ext.as_str(), f.size)).collect();
        files.sort();
        assert_eq!(files, vec![("Clip.WEBM", "webm", 5), ("README", "", 1)]);
        assert_eq!(list(&d.join("missing")).unwrap(), Listing::default());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
