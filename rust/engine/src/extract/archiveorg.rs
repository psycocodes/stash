//! Internet Archive items (archive.org/details/<id>) through the public metadata API.
//!
//! Independent implementation; yt-dlp's `archiveorg.py` (Unlicense) was read for the item model:
//! every original media file is one entry, its derivatives (other encodings) are extra formats.
//! Verified live on 2026-12-15. Items that need a login ("access restricted") fail honestly.

use super::{encode_path, file_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry};
use serde_json::Value;

pub const NAME: &str = "archiveorg";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www."), "archive.org")
}

/// `(item id, file name)` from /details/<id>[/<file>] or /embed/<id>[/<file>].
pub fn item_ref(url: &str) -> Option<(String, Option<String>)> {
    let u = url::Url::parse(url).ok()?;
    let mut segs = u.path_segments()?;
    if !matches!(segs.next()?, "details" | "embed") {
        return None;
    }
    let id = segs.next().filter(|s| !s.is_empty())?.to_string();
    let rest: Vec<String> = segs
        .filter(|s| !s.is_empty())
        .map(|s| url::form_urlencoded::parse(format!("x={}", s.replace('+', "%2B")).as_bytes()).next().map_or(String::new(), |(_, v)| v.into_owned()))
        .collect();
    Some((id, (!rest.is_empty()).then(|| rest.join("/"))))
}

fn ext_of(name: &str) -> String {
    ytdlp_utils::determine_ext(name, "")
}

/// Media files (known audio/video extensions, not thumbnails), grouped under their original.
fn groups(files: &[Value]) -> Vec<(String, Vec<&Value>)> {
    let mut out: Vec<(String, Vec<&Value>)> = Vec::new();
    for f in files {
        let name = f["name"].as_str().unwrap_or("");
        let ext = ext_of(name);
        if !ytdlp_utils::KNOWN_EXTENSIONS.contains(&ext.as_str()) || matches!(ext.as_str(), "m3u8" | "mpd" | "smil" | "f4m") {
            continue;
        }
        let original = match f["source"].as_str() {
            Some("original") => name,
            _ => f["original"].as_str().unwrap_or(name),
        };
        match out.iter_mut().find(|(o, _)| o == original) {
            Some((_, v)) => v.push(f),
            None => out.push((original.to_string(), vec![f])),
        }
    }
    out
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(ytdlp_utils::parse_duration))
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    if url::Url::parse(url).is_ok_and(|u| u.path().starts_with("/download/")) {
        return super::generic::extract(http, url, opts, 0);
    }
    let (id, file) = item_ref(url).ok_or("Unsupported archive.org link: expected archive.org/details/<item>")?;
    let d = http.get_json(&format!("https://archive.org/metadata/{}", encode_path(&id)), &[])?;
    if d.as_object().is_none_or(|o| o.is_empty()) || d["is_dark"].as_bool() == Some(true) {
        return Err(format!("archive.org has no public item named {id}"));
    }
    let meta = &d["metadata"];
    let item_title = meta["title"].as_str().unwrap_or(&id).to_string();
    let creator = meta["creator"].as_str().map(str::to_string);
    let files = d["files"].as_array().cloned().unwrap_or_default();
    let groups = groups(&files);
    let chosen = match &file {
        Some(name) => groups.iter().find(|(o, fs)| o == name || fs.iter().any(|f| f["name"].as_str() == Some(name))),
        None if groups.len() == 1 => groups.first(),
        None => None,
    };
    let Some((original, fs)) = chosen else {
        if groups.is_empty() || file.is_some() {
            let what = if meta["access-restricted-item"].as_str() == Some("true") { "is restricted to signed-in users" } else { "has no downloadable audio or video" };
            return Err(format!("This archive.org item {what}"));
        }
        return Ok(Extracted::Playlist(Playlist {
            id: id.clone(),
            title: item_title,
            extractor: NAME.into(),
            entries: groups
                .iter()
                .map(|(o, fs)| PlaylistEntry { kind: None,
                    url: format!("https://archive.org/details/{}/{}", encode_path(&id), encode_path(o)),
                    title: fs.iter().find_map(|f| f["title"].as_str()).map(str::to_string),
                    thumbnail: None,
                    duration: None,
                })
                .collect(),
            thumbnail: None,
        }));
    };
    let formats: Vec<Format> = fs
        .iter()
        .map(|f| {
            let name = f["name"].as_str().unwrap_or("");
            let mut fmt = file_format(
                &format!("{}-{}", f["format"].as_str().unwrap_or("file"), ext_of(name)),
                &format!("https://archive.org/download/{}/{}", encode_path(&id), encode_path(name)),
                &ext_of(name),
            );
            fmt.height = num(&f["height"]).map(|h| h as u32).filter(|&h| h > 0);
            fmt.filesize = num(&f["size"]).map(|s| s as u64);
            fmt.preferred = f["source"].as_str() == Some("original");
            fmt
        })
        .collect();
    let first = fs.first().copied().unwrap_or(&Value::Null);
    let title = match first["title"].as_str() {
        Some(t) if groups.len() > 1 => t.to_string(),
        _ if groups.len() > 1 => original.clone(),
        _ => item_title,
    };
    Ok(Extracted::Media(Media {
        id: if groups.len() > 1 { format!("{id}/{original}") } else { id.clone() },
        title,
        uploader: first["artist"].as_str().map(str::to_string).or(creator).or_else(|| meta["uploader"].as_str().map(str::to_string)),
        // Derivatives' lengths can disagree with the original's (which may be a non-media .shn); the original wins.
        duration: files.iter().filter(|f| f["name"].as_str() == Some(original)).chain(fs.iter().copied()).find_map(|f| num(&f["length"])).map(|s| s.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: Some(format!("https://archive.org/services/img/{}", encode_path(&id))),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs_and_groups() {
        assert_eq!(item_ref("https://archive.org/details/Cops1922"), Some(("Cops1922".into(), None)));
        assert_eq!(
            item_ref("https://archive.org/details/album_x/01%20Song%20A.mp3"),
            Some(("album_x".into(), Some("01 Song A.mp3".into())))
        );
        assert_eq!(item_ref("https://archive.org/search?query=x"), None);
        let files: Vec<Value> = serde_json::from_str(
            r#"[{"name":"Cops-v2.mp4","source":"original","format":"MPEG4","height":"480"},
                {"name":"Cops-v2.ogv","source":"derivative","original":"Cops-v2.mp4"},
                {"name":"t/Cops-v2_000001.jpg","source":"derivative","original":"Cops-v2.mp4"},
                {"name":"Cops1922_meta.xml","source":"original"}]"#,
        )
        .unwrap();
        let g = groups(&files);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].0, "Cops-v2.mp4");
        assert_eq!(g[0].1.len(), 2);
    }
}
