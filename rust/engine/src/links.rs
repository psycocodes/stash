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

/// Return every distinct link in `text`, in order, normalised to an absolute https URL.
pub fn extract_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in link_re().find_iter(text) {
        let mut s = m.as_str().trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '"', '>']).to_string();
        // Drop an unbalanced trailing ')' (common in Markdown and prose).
        while s.ends_with(')') && s.matches('(').count() < s.matches(')').count() {
            s.pop();
        }
        let at_uri = s.starts_with("at://");
        if !at_uri && !s.to_ascii_lowercase().starts_with("http") {
            s = format!("https://{s}");
        }
        if (at_uri || url::Url::parse(&s).is_ok()) && !out.contains(&s) {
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
    fn no_links() {
        assert!(extract_links("download playlist as music").is_empty());
    }
}
