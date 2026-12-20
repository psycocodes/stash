//! The Vault listing: the real folders and files inside the base folder, with each folder's rule and
//! colour from `vault.json`. Paths from clients are checked so nothing outside the base folder is read.

use crate::rules::{MediaType, Rule, Tree};
use serde::Serialize;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderEntry {
    pub name: String,
    /// Path below the base folder, with `/` separators.
    pub path: String,
    /// Visible entries inside.
    pub items: usize,
    /// Bytes of the visible files directly inside.
    pub size: u64,
    /// The `vault.json` folder this directory is, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<Rule>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    /// Lower-case extension, empty when the file has none.
    pub ext: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub media: Option<MediaType>,
    pub size: u64,
    /// Seconds since the Unix epoch.
    pub modified: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Listing {
    pub path: String,
    pub folders: Vec<FolderEntry>,
    pub files: Vec<FileEntry>,
}

/// Hidden names and the finaliser's in-progress files (`.dlpart-…`) are not shown.
fn visible(name: &str) -> bool {
    !name.starts_with('.')
}

/// A relative path below the base folder, normalised to `a/b`, or `None` when it would leave the
/// base folder (`..`, an absolute path, a drive prefix) or names a hidden entry.
pub fn clean_rel(rel: &str) -> Option<String> {
    let rel = rel.trim().replace('\\', "/");
    let mut parts = Vec::new();
    for c in Path::new(&rel).components() {
        match c {
            Component::Normal(p) => {
                let p = p.to_str()?;
                if p.starts_with('.') || p.contains(':') {
                    return None;
                }
                parts.push(p.to_string());
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

fn tree_folder<'a>(tree: &'a Tree, rel: &str) -> Option<&'a crate::rules::Folder> {
    tree.folders
        .iter()
        .find(|f| tree.path(f.id).is_some_and(|p| p.eq_ignore_ascii_case(rel)))
}

/// List `rel` (below `base`): folders by name, files newest first. A folder that exists only in
/// `vault.json` (made in the app, nothing saved to it yet) is listed too. A missing directory is empty.
pub fn list(base: &Path, rel: &str, tree: &Tree) -> Result<Listing, String> {
    let rel = clean_rel(rel).ok_or("That folder is outside the base folder")?;
    let dir: PathBuf = if rel.is_empty() {
        base.to_path_buf()
    } else {
        base.join(&rel)
    };
    let mut out = Listing {
        path: rel.clone(),
        ..Listing::default()
    };
    let join = |name: &str| {
        if rel.is_empty() {
            name.to_string()
        } else {
            format!("{rel}/{name}")
        }
    };
    match std::fs::read_dir(&dir) {
        Ok(rd) => {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if !visible(&name) {
                    continue;
                }
                let Ok(meta) = e.metadata() else { continue };
                let path = e.path();
                if meta.is_dir() {
                    let (items, size) = std::fs::read_dir(&path)
                        .map(|r| {
                            r.flatten()
                                .filter(|x| visible(&x.file_name().to_string_lossy()))
                                .fold((0, 0), |(n, s), x| {
                                    (
                                        n + 1,
                                        s + x
                                            .metadata()
                                            .ok()
                                            .filter(|m| m.is_file())
                                            .map_or(0, |m| m.len()),
                                    )
                                })
                        })
                        .unwrap_or((0, 0));
                    let p = join(&name);
                    let f = tree_folder(tree, &p);
                    out.folders.push(FolderEntry {
                        name,
                        path: p,
                        items,
                        size,
                        id: f.map(|f| f.id),
                        rule: f.and_then(|f| f.rule.clone()),
                        colour: f.and_then(|f| f.colour.clone()),
                    });
                } else if meta.is_file() {
                    let ext = path
                        .extension()
                        .map(|x| x.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    let modified = meta
                        .modified()
                        .unwrap_or(SystemTime::UNIX_EPOCH)
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs());
                    out.files.push(FileEntry {
                        path: join(&name),
                        media: MediaType::of_extension(&ext),
                        name,
                        ext,
                        size: meta.len(),
                        modified,
                    });
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot open the folder: {e}")),
    }
    // Folders made in the app before anything was saved into them.
    let parent = if rel.is_empty() {
        None
    } else {
        tree_folder(tree, &rel).map(|f| f.id)
    };
    if rel.is_empty() || parent.is_some() {
        for f in tree.children(parent) {
            let name = crate::jobs::sanitize(&f.name);
            if !out
                .folders
                .iter()
                .any(|x| x.name.eq_ignore_ascii_case(&name))
            {
                out.folders.push(FolderEntry {
                    path: join(&name),
                    name,
                    items: 0,
                    size: 0,
                    id: Some(f.id),
                    rule: f.rule.clone(),
                    colour: f.colour.clone(),
                });
            }
        }
    }
    out.folders.sort_by_key(|f| f.name.to_lowercase());
    out.files.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::RuleChoice;

    #[test]
    fn paths_stay_inside() {
        assert_eq!(clean_rel("").as_deref(), Some(""));
        assert_eq!(clean_rel("a/./b/").as_deref(), Some("a/b"));
        assert_eq!(clean_rel("a\\b").as_deref(), Some("a/b"));
        for bad in [
            "..",
            "a/../../etc",
            "/etc",
            ".hidden",
            "a/.dlpart-1",
            "C:/x",
            "c:x",
        ] {
            assert_eq!(clean_rel(bad), None, "{bad}");
        }
    }

    #[test]
    fn lists_folders_files_and_rules() {
        let d = std::env::temp_dir().join(format!("stash-vault-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("YouTube")).unwrap();
        std::fs::write(d.join("YouTube/a.mp4"), b"12345").unwrap();
        std::fs::write(d.join("YouTube/.dlpart-1-0.mp4"), b"x").unwrap();
        std::fs::write(d.join("song.M4A"), b"123").unwrap();
        let mut t = Tree::default();
        t.create(None, "YouTube", &RuleChoice::Auto, Some("poster-1".into()))
            .unwrap();
        t.create(None, "Music", &RuleChoice::Auto, None).unwrap();
        let l = list(&d, "", &t).unwrap();
        let names: Vec<_> = l
            .folders
            .iter()
            .map(|f| {
                (
                    f.name.as_str(),
                    f.items,
                    f.size,
                    f.rule.as_ref().map(|r| r.label()),
                )
            })
            .collect();
        assert_eq!(
            names,
            vec![
                ("Music", 0, 0, Some("audio".into())),
                ("YouTube", 1, 5, Some("youtube".into()))
            ]
        );
        assert_eq!(l.files[0].media, Some(MediaType::Audio));
        assert_eq!(l.files[0].ext, "m4a");
        let inner = list(&d, "YouTube", &t).unwrap();
        assert_eq!(inner.files.len(), 1);
        assert_eq!(inner.files[0].path, "YouTube/a.mp4");
        assert!(list(&d, "../", &t).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
