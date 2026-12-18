//! BandLab tracks, posts and revisions (`bandlab.com/track/<id>`, `/post/<id>`, `/revision/<id>`,
//! `/embed/?id=<id>`; `?revId=` picks a revision, `?sharedKey=` is a link's own share key): the
//! public M4A mixdown, or the MP4 of a video post. Albums and collections are not supported.
//!
//! BandLab's web API at `www.bandlab.com/api/v1.3` answers unauthenticated reads with the web
//! client's own id headers. A post's `track.sample.audioUrl` or `revision.mixdown.file` is a plain
//! file on `static.bandlab.com`. Private posts answer 403/404 and fail with that reason.
//!
//! Independent implementation; yt-dlp's `bandlab.py` (Unlicense) was read for the endpoints and fields.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "bandlab";

const API: &str = "https://www.bandlab.com/api/v1.3";
/// The web client's own request headers; the API answers every other client with 401.
const HEADERS: [(&str, &str); 4] =
    [("Accept", "application/json"), ("Referer", "https://www.bandlab.com/"), ("x-client-id", "BandLab-Web"), ("x-client-version", "10.1.124")];

static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f_-]+$").unwrap());
static SHARED_KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_-]+$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "bandlab.com" | "www.bandlab.com")
}

#[derive(Debug, PartialEq)]
struct Link {
    /// The post or revision id from the path (or the embed's `id`).
    id: String,
    /// A revision named by the link (`/revision/<id>`, `revId=` or the embed id), read from the revisions API.
    revision: Option<String>,
    shared_key: Option<String>,
}

fn link(url: &str) -> Result<Link, String> {
    let bad = || "Unsupported BandLab link: expected bandlab.com/track/<id>, /post/<id>, /revision/<id> or /embed/?id=<id>".to_string();
    let u = url::Url::parse(url).map_err(|_| bad())?;
    let q = |name: &str| u.query_pairs().find(|(k, _)| k == name).map(|(_, v)| v.into_owned());
    let segs: Vec<&str> = u.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    let (id, mut revision) = match segs.as_slice() {
        ["track" | "post", id] => (id.to_string(), q("revId").or_else(|| q("id"))),
        ["revision", id] => (id.to_string(), Some(id.to_string())),
        ["embed"] => {
            let id = q("id").ok_or_else(bad)?;
            (id.clone(), Some(id))
        }
        _ => return Err(bad()),
    };
    if !ID.is_match(&id) {
        return Err(bad());
    }
    revision = revision.filter(|r| ID.is_match(r));
    Ok(Link { id, revision, shared_key: q("sharedKey").filter(|k| SHARED_KEY.is_match(k)) })
}

fn s(v: &Value) -> Option<String> {
    v.as_str().filter(|x| !x.is_empty()).map(str::to_string)
}

/// A file `Media` for a record; `duration` (seconds, fractional) and `thumb` are the record's own fields.
fn base(id: &str, page: &str, v: &Value, (ext, url, title): (&str, &str, String), (duration, thumb): (&Value, &Value)) -> Media {
    Media {
        id: id.to_string(),
        title,
        uploader: s(&v["creator"]["name"]).or_else(|| s(&v["creator"]["username"])),
        duration: duration.as_f64().map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: s(thumb),
        formats: vec![file_format(ext, url, ext)],
        subtitles: vec![],
        filename: None, live: false,
    }
}

/// A revision record (from `/revisions/<id>` or a post's `revision`): its mixdown file.
fn revision_media(r: &Value, fallback_id: &str, page: &str) -> Result<Media, String> {
    let file = s(&r["mixdown"]["file"]).ok_or("This BandLab revision has no mixdown audio")?;
    let id = s(&r["revisionId"]).or_else(|| s(&r["id"])).unwrap_or_else(|| fallback_id.to_string());
    let title = s(&r["song"]["name"]).unwrap_or_else(|| "BandLab revision".into());
    Ok(base(&id, page, r, (ext_of(&file), &file, title), (&r["mixdown"]["duration"], &r["song"]["picture"]["url"])))
}

/// A track post: its `track.sample` audio.
fn track_media(p: &Value, page: &str) -> Result<Media, String> {
    let file = s(&p["track"]["sample"]["audioUrl"]).ok_or("This BandLab track has no audio file")?;
    let id = s(&p["revisionId"]).or_else(|| s(&p["id"])).ok_or("BandLab track has no id")?;
    let title = s(&p["track"]["name"]).unwrap_or_else(|| "BandLab track".into());
    Ok(base(&id, page, p, (ext_of(&file), &file, title), (&p["track"]["sample"]["duration"], &p["track"]["picture"]["url"])))
}

/// A video post: its MP4.
fn video_media(p: &Value, page: &str) -> Result<Media, String> {
    let file = s(&p["video"]["url"]).ok_or("This BandLab video has no file")?;
    let id = s(&p["id"]).ok_or("BandLab video has no id")?;
    let caption = s(&p["caption"]).unwrap_or_else(|| "BandLab video".into()).replace('\n', " ");
    let title: String = caption.chars().take(72).collect();
    Ok(base(&id, page, p, ("mp4", &file, title), (&p["video"]["duration"], &p["video"]["picture"]["url"])))
}

fn ext_of(file: &str) -> &'static str {
    let path = file.split(['?', '#']).next().unwrap_or(file);
    match path.rsplit('.').next() {
        Some("mp3") => "mp3",
        _ => "m4a",
    }
}

fn get(http: &Http, path: &str, query: &str) -> Result<Value, String> {
    let page = http.get(&format!("{API}/{path}{query}"), &HEADERS)?;
    match page.status {
        401 | 403 => Err("BandLab refused this link: the post is private, removed, or needs a share key".into()),
        404 => Err("BandLab says this post does not exist".into()),
        s if s >= 400 => Err(format!("BandLab answered HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from BandLab: {e}")),
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let l = link(url)?;
    let mut revision_id = l.revision.clone();
    let mut revision = None;
    if revision_id.is_none() {
        let q = l.shared_key.as_deref().map(|k| format!("?sharedKey={k}")).unwrap_or_default();
        let post = get(http, &format!("posts/{}", l.id), &q)?;
        if post["revision"].is_object() {
            revision = Some(post["revision"].clone());
        } else if let Some(r) = s(&post["revisionId"]).or_else(|| s(&post["revision"]["id"])) {
            revision_id = Some(r);
        } else {
            return Ok(Extracted::Media(match post["type"].as_str() {
                Some("Video") => video_media(&post, url)?,
                Some("Track") => track_media(&post, url)?,
                other => return Err(format!("BandLab post type {other:?} has no audio or video this app can download")),
            }));
        }
    }
    let r = match revision {
        Some(r) => r,
        None => {
            let id = revision_id.as_deref().unwrap_or_default();
            get(http, &format!("revisions/{id}"), "?edit=false")?
        }
    };
    Ok(Extracted::Media(revision_media(&r, &l.id, url)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links() {
        let l = link("https://www.bandlab.com/track/04b37e88dba24967b9dac8eb8567ff39_07d7f906fc96ee11b75e000d3a428fff?sharedKey=0NNWX8qYAEmI38lWAzCNDA").unwrap();
        assert_eq!((l.revision, l.shared_key.as_deref()), (None, Some("0NNWX8qYAEmI38lWAzCNDA")));
        let l = link("https://www.bandlab.com/track/130343fc-148b-ea11-96d2-0003ffd1fc09?revId=110343fc-148b-ea11-96d2-0003ffd1fc09").unwrap();
        assert_eq!(l.revision.as_deref(), Some("110343fc-148b-ea11-96d2-0003ffd1fc09"));
        let l = link("https://www.bandlab.com/embed/?blur=false&id=014de0a4-7d82-ea11-a94c-0003ffd19c0f").unwrap();
        assert_eq!(l.id, "014de0a4-7d82-ea11-a94c-0003ffd19c0f");
        assert_eq!(link("https://www.bandlab.com/revision/02d7f906-fc96-ee11-b75e-000d3a428fff").unwrap().revision.as_deref(), Some("02d7f906-fc96-ee11-b75e-000d3a428fff"));
        assert!(link("https://www.bandlab.com/track/../x").is_err());
        assert!(link("https://www.bandlab.com/album/abc").is_err());
        assert!(link("https://www.bandlab.com/embed/").is_err());
    }

    #[test]
    fn track_post() {
        let p = json!({"type": "Track", "id": "a_b", "revisionId": "02d7", "creator": {"name": "ender milze", "username": "ender_milze"},
            "track": {"name": "sweet black", "picture": {"url": "https://img/x"},
                "sample": {"audioUrl": "https://static.bandlab.com/revisions-formatted/x/x.m4a", "duration": 54.63}}});
        let m = track_media(&p, "https://www.bandlab.com/track/a_b").unwrap();
        assert_eq!((m.id.as_str(), m.title.as_str(), m.duration, m.uploader.as_deref()), ("02d7", "sweet black", Some(55), Some("ender milze")));
        assert_eq!(m.formats[0].ext, "m4a");
        assert!(track_media(&json!({"id": "a"}), "x").is_err());
    }

    #[test]
    fn revision_and_video() {
        let r = json!({"id": "ae6d", "song": {"name": "Positronic Meltdown", "picture": {"url": "https://img/y"}},
            "creator": {"username": "microfreaks"}, "mixdown": {"duration": 318.55, "file": "https://static.bandlab.com/a/a.m4a"}});
        let m = revision_media(&r, "fallback", "x").unwrap();
        assert_eq!((m.id.as_str(), m.uploader.as_deref(), m.duration), ("ae6d", Some("microfreaks"), Some(319)));
        assert!(revision_media(&json!({"mixdown": null}), "f", "x").is_err());
        let v = json!({"id": "v1", "caption": "backing\nvocals", "video": {"url": "https://v/x.mp4", "duration": 44.7}});
        let m = video_media(&v, "x").unwrap();
        assert_eq!((m.title.as_str(), m.formats[0].ext.as_str()), ("backing vocals", "mp4"));
    }
}
