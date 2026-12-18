//! Steam store game trailers (`store.steampowered.com/app/<appid>/<slug>/`) through the public
//! store API (`store.steampowered.com/api/appdetails?appids=<appid>`).
//!
//! Apps with one trailer return a `Media` item; apps with several trailers expand into a `Playlist`
//! of `https://store.steampowered.com/app/<appid>/#trailer=<movieid>` entries so each trailer
//! re-extracts on its own. Per movie, `hls_h264` becomes an HLS format (`hls_format`) and any
//! progressive `mp4` / `webm` (`max` and `480`) entries are added with heights. Only the public
//! `appdetails` API is used (no `birthtime` or session cookies); if the API returns
//! `success: false`, extraction fails with a clear error.
//!
//! Independent implementation; yt-dlp's `steam.py` (Unlicense) was read for the URL shapes and
//! `appdetails` fields. Verified live on 2026-12-15 with appids `730` (Counter-Strike 2, 4
//! trailers), `1245620` (ELDEN RING, multiple trailers), `400` (Portal, 1 trailer), `10`
//! (`movies` absent), and `999999999` (`success: false`). All sampled playable apps returned
//! `success: true` with `hls_h264`, `dash_h264`, `dash_av1`, and no progressive `mp4`/`webm`.
//! The `hls_h264` master playlist (`hls_264_master.m3u8`) for appid `730` returned 360p–1080p
//! H.264 video playlists with separate AAC audio and fMP4 segments (`init-stream0.m4s`, HTTP 200).
//! Progressive `mp4`/`webm` (`max`/`480`) parsing is covered by unit tests and UNVERIFIED live.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry};
use serde_json::Value;

pub const NAME: &str = "steam";

pub fn matches(host: &str) -> bool {
    matches!(host, "store.steampowered.com" | "www.store.steampowered.com")
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// `(appid, optional trailer id)` from `/app/<appid>/...` or `/agecheck/app/<appid>/...`.
pub(crate) fn app_ref(url: &str) -> Option<(String, Option<String>)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let appid = match segs.as_slice() {
        ["app", id] | ["app", id, _] | ["agecheck", "app", id] | ["agecheck", "app", id, _] if all_digits(id) => *id,
        _ => return None,
    };
    let trailer = u
        .fragment()
        .and_then(|frag| {
            frag.split('&')
                .filter_map(|p| p.split_once('='))
                .find(|(k, _)| *k == "trailer")
                .map(|(_, v)| v.trim().to_string())
                .filter(|v| !v.is_empty())
        })
        .or_else(|| {
            u.query_pairs()
                .find(|(k, _)| k == "trailer")
                .map(|(_, v)| v.trim().to_string())
                .filter(|v| !v.is_empty())
        });
    Some((appid.to_string(), trailer))
}

fn movie_id(movie: &Value) -> Option<String> {
    movie["id"]
        .as_u64()
        .map(|n| n.to_string())
        .or_else(|| movie["id"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
}

fn movie_formats(movie: &Value) -> Vec<Format> {
    let mut formats = Vec::new();
    if let Some(hls) = movie["hls_h264"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        formats.push(hls_format(hls));
    }
    for (container, ext) in [("mp4", "mp4"), ("webm", "webm")] {
        for (quality, height) in [("max", 1080), ("480", 480)] {
            if let Some(u) = movie[container][quality].as_str().map(str::trim).filter(|s| !s.is_empty()) {
                let mut f = file_format(&format!("{ext}-{quality}"), u, ext);
                f.height = Some(height);
                if ext == "mp4" {
                    f.vcodec = Some("avc1".into());
                    f.acodec = Some("mp4a".into());
                }
                formats.push(f);
            }
        }
    }
    formats
}

fn movie_title(app_name: &str, movie: &Value, movie_id: &str) -> String {
    match movie["name"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        Some(name) if name.to_ascii_lowercase().contains(&app_name.to_ascii_lowercase()) => name.to_string(),
        Some(name) => format!("{app_name} - {name}"),
        None => format!("{app_name} ({movie_id})"),
    }
}

fn build_media(
    appid: &str,
    app_name: &str,
    uploader: Option<String>,
    movie: &Value,
    movie_id: String,
    single_trailer: bool,
) -> Result<Media, String> {
    let formats = movie_formats(movie);
    if formats.is_empty() {
        return Err(format!("Steam trailer {movie_id} for app {appid} has no playable stream"));
    }
    let webpage_url = if single_trailer {
        format!("https://store.steampowered.com/app/{appid}/")
    } else {
        format!("https://store.steampowered.com/app/{appid}/#trailer={movie_id}")
    };
    Ok(Media {
        id: format!("{appid}_{movie_id}"),
        title: movie_title(app_name, movie, &movie_id),
        uploader,
        duration: None,
        extractor: NAME.into(),
        webpage_url,
        thumbnail: movie["thumbnail"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn extract_from_json(root: &Value, appid: &str, trailer_id: Option<&str>, opts: &Options) -> Result<Extracted, String> {
    let entry = &root[appid];
    if entry["success"].as_bool() != Some(true) || !entry["data"].is_object() {
        return Err(format!(
            "Steam returned no public metadata for app {appid} (it may not exist, or may be age-gated or region-restricted)"
        ));
    }
    let data = &entry["data"];
    let app_name = data["name"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Steam app {appid}"));
    let uploader = data["developers"]
        .as_array()
        .or_else(|| data["publishers"].as_array())
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let movies: Vec<(&Value, String)> = data["movies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| movie_id(m).map(|id| (m, id)))
        .collect();
    if movies.is_empty() {
        return Err(format!("Steam app \"{app_name}\" has no trailers"));
    }

    if let Some(tid) = trailer_id {
        let (movie, id) = movies
            .iter()
            .find(|(_, id)| id == tid)
            .ok_or_else(|| format!("Steam trailer {tid} was not found for \"{app_name}\""))?;
        return build_media(appid, &app_name, uploader, movie, id.clone(), movies.len() == 1).map(Extracted::Media);
    }

    let playable: Vec<(&Value, String)> = movies.into_iter().filter(|(m, _)| !movie_formats(m).is_empty()).collect();
    if playable.is_empty() {
        return Err(format!("Steam app \"{app_name}\" has no playable trailers"));
    }
    if playable.len() > 1 && opts.playlist != Some(false) {
        let entries = playable
            .iter()
            .map(|(m, id)| PlaylistEntry { kind: None,
                url: format!("https://store.steampowered.com/app/{appid}/#trailer={id}"),
                title: m["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
                thumbnail: None,
                duration: None,
            })
            .collect();
        return Ok(Extracted::Playlist(Playlist { id: appid.to_string(), title: app_name, extractor: NAME.into(), entries, thumbnail: None }));
    }

    let (movie, id) = &playable[0];
    build_media(appid, &app_name, uploader, movie, id.clone(), playable.len() == 1).map(Extracted::Media)
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let (appid, trailer_id) =
        app_ref(url).ok_or("Unsupported Steam link: expected a store app page (store.steampowered.com/app/<appid>/)")?;
    let page = http.get_cached(
        &format!("https://store.steampowered.com/api/appdetails?appids={appid}"),
        &[("Accept", "application/json")],
    )?;
    if page.status == 429 {
        return Err("Steam rate-limited the request (HTTP 429); try again later".into());
    }
    if page.status >= 400 {
        return Err(format!("Steam answered HTTP {} for app {appid}", page.status));
    }
    let root: Value = serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from Steam: {e}"))?;
    extract_from_json(&root, &appid, trailer_id.as_deref(), opts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("store.steampowered.com"));
        assert!(matches("www.store.steampowered.com"));
        assert!(!matches("steamcommunity.com"));
        assert!(!matches("store.steampowered.com.example.org"));
    }

    #[test]
    fn urls() {
        assert_eq!(app_ref("https://store.steampowered.com/app/730/CounterStrike_2/"), Some(("730".into(), None)));
        assert_eq!(app_ref("https://store.steampowered.com/app/730?snr=1_7_7_151"), Some(("730".into(), None)));
        assert_eq!(
            app_ref("https://store.steampowered.com/app/730/#trailer=256972298"),
            Some(("730".into(), Some("256972298".into())))
        );
        assert_eq!(
            app_ref("https://store.steampowered.com/app/1245620/ELDEN_RING/#trailer=256889456"),
            Some(("1245620".into(), Some("256889456".into())))
        );
        assert_eq!(
            app_ref("https://store.steampowered.com/agecheck/app/1245620/ELDEN_RING/"),
            Some(("1245620".into(), None))
        );
        assert_eq!(app_ref("https://store.steampowered.com/sub/12345/"), None);
        assert_eq!(app_ref("https://store.steampowered.com/bundle/123/"), None);
        assert_eq!(app_ref("https://store.steampowered.com/app/abc/"), None);
    }

    #[test]
    fn single_trailer_and_formats() {
        let payload = json!({
            "400": {
                "success": true,
                "data": {
                    "name": "Portal",
                    "developers": ["Valve"],
                    "movies": [{
                        "id": 922,
                        "name": "Portal Trailer",
                        "thumbnail": "https://shared.akamai.steamstatic.com/t.jpg",
                        "hls_h264": "https://video.akamai.steamstatic.com/hls_264_master.m3u8",
                        "mp4": {
                            "480": "https://cdn.example/movie480.mp4",
                            "max": "https://cdn.example/movie_max.mp4"
                        },
                        "webm": {
                            "480": "https://cdn.example/movie480.webm",
                            "max": "https://cdn.example/movie_max.webm"
                        }
                    }]
                }
            }
        });
        let Extracted::Media(m) = extract_from_json(&payload, "400", None, &Options::default()).unwrap() else {
            panic!("expected single media");
        };
        assert_eq!(m.id, "400_922");
        assert_eq!(m.title, "Portal Trailer");
        assert_eq!(m.uploader.as_deref(), Some("Valve"));
        assert_eq!(m.webpage_url, "https://store.steampowered.com/app/400/");
        assert_eq!(m.formats.len(), 5);
        assert_eq!((m.formats[0].id.as_str(), m.formats[0].protocol), ("hls", Protocol::Hls));
        assert_eq!((m.formats[1].id.as_str(), m.formats[1].height, m.formats[1].ext.as_str()), ("mp4-max", Some(1080), "mp4"));
        assert_eq!((m.formats[2].id.as_str(), m.formats[2].height, m.formats[2].ext.as_str()), ("mp4-480", Some(480), "mp4"));
        assert_eq!((m.formats[3].id.as_str(), m.formats[3].height, m.formats[3].ext.as_str()), ("webm-max", Some(1080), "webm"));
        assert_eq!((m.formats[4].id.as_str(), m.formats[4].height, m.formats[4].ext.as_str()), ("webm-480", Some(480), "webm"));
    }

    #[test]
    fn playlist_and_trailer_selection() {
        let payload = json!({
            "730": {
                "success": true,
                "data": {
                    "name": "Counter-Strike 2",
                    "developers": ["Valve"],
                    "movies": [
                        {
                            "id": 256972298,
                            "name": "Launch Trailer",
                            "hls_h264": "https://video.akamai.steamstatic.com/1/hls_264_master.m3u8"
                        },
                        {
                            "id": 256970298,
                            "name": "Moving Beyond Tick Rate",
                            "hls_h264": "https://video.akamai.steamstatic.com/2/hls_264_master.m3u8"
                        }
                    ]
                }
            }
        });
        let Extracted::Playlist(pl) = extract_from_json(&payload, "730", None, &Options::default()).unwrap() else {
            panic!("expected playlist");
        };
        assert_eq!(pl.id, "730");
        assert_eq!(pl.title, "Counter-Strike 2");
        assert_eq!(pl.entries.len(), 2);
        assert_eq!(pl.entries[0].url, "https://store.steampowered.com/app/730/#trailer=256972298");
        assert_eq!(pl.entries[0].title.as_deref(), Some("Launch Trailer"));
        assert_eq!(pl.entries[1].url, "https://store.steampowered.com/app/730/#trailer=256970298");

        let Extracted::Media(m) = extract_from_json(&payload, "730", Some("256970298"), &Options::default()).unwrap() else {
            panic!("expected single media for trailer fragment");
        };
        assert_eq!(m.id, "730_256970298");
        assert_eq!(m.title, "Counter-Strike 2 - Moving Beyond Tick Rate");
        assert_eq!(m.webpage_url, "https://store.steampowered.com/app/730/#trailer=256970298");

        let single_opt = Options { playlist: Some(false), ..Options::default() };
        let Extracted::Media(first) = extract_from_json(&payload, "730", None, &single_opt).unwrap() else {
            panic!("expected first trailer when playlist=false");
        };
        assert_eq!(first.id, "730_256972298");
    }

    #[test]
    fn errors_for_unavailable_or_empty_apps() {
        let failed = json!({"999999999": {"success": false}});
        assert!(extract_from_json(&failed, "999999999", None, &Options::default()).is_err());

        let no_movies = json!({"10": {"success": true, "data": {"name": "Counter-Strike"}}});
        assert!(extract_from_json(&no_movies, "10", None, &Options::default()).is_err());
    }
}
