//! Box shared files (`<account>.app.box.com/s/<shared name>[/file/<id>]`, `ent.box.com` too): the
//! original file, fetched with the short-lived read token Box's own shared-link page requests.
//! A shared link with no `/file/<id>` must itself be a single file; shared folders and
//! password-protected links fail. Files whose owner disabled downloads fail too (Box then serves
//! only a DASH preview, which is not used).
//!
//! Independent implementation; yt-dlp's `box.py` (Unlicense) was read for the page data, the
//! token call and the file-metadata call; the original file is used instead of its DASH preview.
//! Verified live on 2026-12-16 (see `SITES`).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "box";

static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/s/([^/?#]+)(?:/file/(\d+))?/?$").unwrap());

pub fn matches(host: &str) -> bool {
    ["app.box.com", "ent.box.com"].iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

/// `(service, shared name, file id)`; the service (`app` or `ent`) names the API host.
fn link(url: &str) -> Option<(&'static str, String, Option<String>)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?;
    let service = if host == "ent.box.com" || host.ends_with(".ent.box.com") { "ent" } else if matches(host) { "app" } else { return None };
    let c = PATH.captures(u.path())?;
    Some((service, c[1].to_string(), c.get(2).map(|m| m.as_str().to_string())))
}

/// The JSON object assigned in a page script: `Box.config = {...};`.
fn page_object(html: &str, name: &str) -> Option<serde_json::Value> {
    let rest = html[html.find(&format!("{name} ="))? + name.len() + 2..].trim_start();
    serde_json::Deserializer::from_str(rest).into_iter::<serde_json::Value>().next()?.ok()
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (service, shared, file) = link(url).ok_or("Unsupported Box link: use a shared link like <account>.app.box.com/s/<name>")?;
    let shared_link = format!("https://{service}.box.com/s/{shared}");
    let page = http.get(url, &[])?;
    if page.status >= 400 {
        return Err(format!("Box answered HTTP {} for this link", page.status));
    }
    let file_id = match file {
        Some(id) => id,
        None => {
            let item = &page_object(&page.body, "Box.postStreamData").ok_or("Box sent no shared-item data for this link")?["/app-api/enduserapp/shared-item"];
            if item["itemType"] != "file" {
                return Err("This Box link is not a single file (shared folders are not supported)".into());
            }
            item["itemID"].as_u64().map(|i| i.to_string()).or_else(|| item["itemID"].as_str().map(str::to_string)).ok_or("Box gave no file id")?
        }
    };
    let request_token = page_object(&page.body, "Box.config")
        .and_then(|c| c["requestToken"].as_str().map(str::to_string))
        .ok_or("Box sent no request token (the link may need a password)")?;
    let end_user = format!("sharedName={shared}");
    let mut headers = vec![("X-Request-Token", request_token.as_str()), ("X-Box-EndUser-API", end_user.as_str())];
    if !page.cookies.is_empty() {
        headers.push(("Cookie", &page.cookies));
    }
    let tokens = http.post_json(&format!("https://{service}.box.com/app-api/enduserapp/elements/tokens"), &headers, &serde_json::json!({ "fileIDs": [file_id] }))?;
    let access = tokens[file_id.as_str()]["read"].as_str().ok_or("Box gave no read token for this file")?;
    let api = format!(
        "https://api.box.com/2.0/files/{file_id}?fields=authenticated_download_url,created_at,created_by,description,extension,is_download_available,name,size"
    );
    let auth = format!("Bearer {access}");
    let meta = http.get_json(&api, &[("Authorization", &auth), ("BoxApi", &format!("shared_link={shared_link}"))])?;
    if meta["is_download_available"] == false {
        return Err("The owner of this Box file turned downloads off".into());
    }
    let download = meta["authenticated_download_url"].as_str().filter(|u| u.starts_with("https://")).ok_or("Box gave no download URL for this file")?;
    let mut dl = url::Url::parse(download).map_err(|e| e.to_string())?;
    dl.query_pairs_mut().append_pair("access_token", access).append_pair("shared_link", &shared_link);
    let name = meta["name"].as_str().unwrap_or(&file_id);
    let ext = meta["extension"].as_str().filter(|e| !e.is_empty()).map(str::to_ascii_lowercase).unwrap_or_else(|| ytdlp_utils::determine_ext(name, "mp4"));
    let title = name.strip_suffix(&format!(".{ext}")).unwrap_or(name).to_string();
    let mut format = file_format("source", dl.as_str(), &ext);
    format.filesize = meta["size"].as_u64();
    Ok(Extracted::Media(Media {
        id: file_id,
        title,
        uploader: meta["created_by"]["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string),
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{link, page_object};

    #[test]
    fn links() {
        assert_eq!(
            link("https://mlssoccer.app.box.com/s/0evd2o3e08l60lr4ygukepvnkord1o1x/file/510727257538"),
            Some(("app", "0evd2o3e08l60lr4ygukepvnkord1o1x".into(), Some("510727257538".into())))
        );
        assert_eq!(link("https://utexas.app.box.com/s/2x6vanv85fdl8j2eqlcxmv0gp1wvps6e"), Some(("app", "2x6vanv85fdl8j2eqlcxmv0gp1wvps6e".into(), None)));
        assert_eq!(link("https://thejacksonlaboratory.ent.box.com/s/2x09dm6v/file/1536173056065").map(|l| l.0), Some("ent"));
        assert_eq!(link("https://app.box.com/folder/123"), None);
        assert_eq!(link("https://example.com/s/abc"), None);
    }

    #[test]
    fn page_data() {
        let html = r#"<script>Box.config = {"requestToken":"abc123","a":{"b":[1,2]}};
            Box.postStreamData = {"/app-api/enduserapp/shared-item":{"itemType":"file","itemID":787379022466}};</script>"#;
        assert_eq!(page_object(html, "Box.config").unwrap()["requestToken"], "abc123");
        assert_eq!(page_object(html, "Box.postStreamData").unwrap()["/app-api/enduserapp/shared-item"]["itemID"], 787379022466u64);
        assert!(page_object(html, "Box.missing").is_none());
    }
}
