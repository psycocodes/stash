//! Find links inside arbitrary shared or pasted text.

use regex::Regex;
use std::sync::OnceLock;

fn link_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // Explicit http(s) links, or bare hosts of well-known short/share domains.
        Regex::new(
            r#"(?i)\bhttps?://[^\s<>"'`]+|\bat://[\w.:%-]+/app\.bsky\.feed\.post/\w+|\b(?:www\.|m\.|music\.)?(?:youtube\.com|youtu\.be|x\.com|twitter\.com|vimeo\.com|reddit\.com|redd\.it|bsky\.app|soundcloud\.com|dailymotion\.com|tiktok\.com|instagram\.com|facebook\.com|fb\.watch|streamable\.com|imgur\.com|archive\.org|[\w-]+\.bandcamp\.com)/[^\s<>"'`]*"#,
        )
        .unwrap()
    })
}

/// `s` without the punctuation of the sentence around it.
fn trimmed(s: &str) -> String {
    let mut s = s.trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '"', '>']).to_string();
    // Drop an unbalanced trailing ')' (common in Markdown and prose).
    while s.ends_with(')') && s.matches('(').count() < s.matches(')').count() {
        s.pop();
    }
    s
}

/// The same page written two ways: scheme, `www.`, `m.` and a trailing slash do not make another link.
fn same_page(link: &str) -> String {
    let l = link.trim_end_matches('/');
    let l = l.split_once("://").map_or(l, |(_, r)| r);
    let (host, rest) = l.split_at(l.find(['/', '?', '#']).unwrap_or(l.len()));
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(&host);
    format!("{host}{rest}")
}

fn any_scheme_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\b[a-z][a-z0-9+.-]*://[^\s<>"'`]+"#).unwrap())
}

/// `text` with every link blanked out, so that a word in an address is never read as an option.
pub fn without_links(text: &str) -> String {
    link_re().replace_all(&any_scheme_re().replace_all(text, " "), " ").into_owned()
}

/// Words in `text` written as links that [`extract_links`] does not take, each once: `ftp://`, `file://`,
/// `magnet:`, or a bare address of a site it does not know.
pub fn other_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let word = trimmed(word.trim_start_matches(['(', '[', '<', '"', '\'']).trim_end_matches(['>', ']', '"']));
        let bare = |(host, _): (&str, &str)| host.rsplit_once('.').is_some_and(|(name, tld)| !name.is_empty() && tld.len() > 1 && tld.bytes().all(|b| b.is_ascii_alphabetic()));
        let link = word.contains("://") || word.starts_with("magnet:") || word.split_once('/').is_some_and(bare);
        if link && extract_links(&word).is_empty() && !out.contains(&word) {
            out.push(word);
        }
    }
    out
}

/// Return every distinct link in `text`, in order, normalised to an absolute https URL.
pub fn extract_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for m in link_re().find_iter(text) {
        let mut s = trimmed(m.as_str());
        let at_uri = s.starts_with("at://");
        if !at_uri && !s.to_ascii_lowercase().starts_with("http") {
            s = format!("https://{s}");
        }
        let key = same_page(&s);
        if (at_uri || url::Url::parse(&s).is_ok()) && !seen.contains(&key) {
            seen.push(key);
            out.push(s);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_links_in_prose() {
        let t = "Check this (https://youtu.be/abc123?si=x). Also x.com/user/status/42, ok?";
        assert_eq!(extract_links(t), vec!["https://youtu.be/abc123?si=x", "https://x.com/user/status/42"]);
        let t = "see at://did:plc:ia76kvnndjutgedggx2ibrem/app.bsky.feed.post/3l6zrz6zyl2dr and benprunty.bandcamp.com/track/x";
        assert_eq!(
            extract_links(t),
            vec!["at://did:plc:ia76kvnndjutgedggx2ibrem/app.bsky.feed.post/3l6zrz6zyl2dr", "https://benprunty.bandcamp.com/track/x"]
        );
    }

    #[test]
    fn keeps_balanced_parens_and_dedupes() {
        let t = "https://en.wikipedia.org/wiki/Foo_(bar) https://en.wikipedia.org/wiki/Foo_(bar)";
        assert_eq!(extract_links(t), vec!["https://en.wikipedia.org/wiki/Foo_(bar)"]);
    }

    #[test]
    fn the_same_page_written_twice_is_one_link() {
        let t = "https://www.youtube.com/watch?v=abc\nyoutube.com/watch?v=abc\nhttps://vimeo.com/1/ http://vimeo.com/1 https://youtube.com/watch?v=ABC";
        assert_eq!(extract_links(t), vec!["https://www.youtube.com/watch?v=abc", "https://vimeo.com/1/", "https://youtube.com/watch?v=ABC"]);
    }

    #[test]
    fn finds_links_that_are_not_web_links() {
        assert_eq!(other_links("see ftp://x/y, file:///etc/z and https://a.com/b at://did:x/app.bsky.feed.post/1 ftp://x/y"), vec!["ftp://x/y", "file:///etc/z"]);
        assert!(extract_links("ftp://x/y").is_empty());
        let t = "https://youtu.be/a (example.com/page), youtube.com/watch?v=1 720p h.264 ./a 9.5/10 and/or magnet:?xt=1 as music";
        assert_eq!(other_links(t), ["example.com/page", "magnet:?xt=1"]);
    }

    #[test]
    fn no_links() {
        assert!(extract_links("download playlist as music").is_empty());
    }
}
