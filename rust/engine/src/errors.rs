//! A stable code beside every error text, so each client can choose its own words and action.
//! Extractors keep writing plain sentences; this is the one place that sorts them.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The site turned the request away; it often passes later.
    Refused,
    /// YouTube wants proof that a person is asking. It comes and goes; stash waits and asks again.
    BotCheck,
    Removed,
    SignIn,
    Region,
    Network,
    DiskFull,
    FolderLost,
    Unsupported,
    /// A playlist with nothing in it to save.
    Empty,
    /// Also what a code written by a newer version reads as.
    #[serde(other)]
    Internal,
}

/// What a job with [`ErrorCode::Empty`] says.
pub const EMPTY: &str = "Nothing to save in this playlist";

/// What a video says while YouTube answers "Sign in to confirm you're not a bot".
pub const BOT_CHECK: &str = "YouTube is asking for a sign-in check. This often passes. Try again in a few minutes.";

/// First match wins, so the specific reasons sit above the general ones.
const WORDS: &[(ErrorCode, &[&str])] = {
    use ErrorCode::*;
    &[
        (DiskFull, &["not enough free storage", "no space left", "enospc", "os error 28", "os error 112", "free more space"]),
        (FolderLost, &["choose a folder", "choose it again", "choose your output folder again", "in the output folder", "permission denial", "permission denied", "cannot open the folder", "folder is gone", "read-only file system"]),
        (Empty, &["nothing to save in this playlist", "has no available videos", "has no public episodes", "has no public tracks", "album has no tracks", "collection has no tracks", "list has no files", "folder has no downloadable files", "playlist has no videos", "lists no track", "has no events"]),
        (Region, &["your country", "your region", "in this region", "region-locked", "not available here", "blocks this network", "only available in", "available inside japan", "geo-restricted", "blocked it in your"]),
        (BotCheck, &["asking for a sign-in check", "not a bot", "did not include visitor data"]),
        (Refused, &["bot check", "rate-limited", "rate limit", "refused the download", "guest token"]),
        (Unsupported, &["drm", "sample-aes"]),
        (SignIn, &[
            "sign in", "sign-in", "log in", "login", "an account", "subscriber", "premium", "password", "passcode", "paid", "members", "member-only", "audiomack+",
            "age-restricted", "age-verified", "adult-restricted", "fans only", "is private", "or private", "video is private", "private video", "private or unavailable",
            "unavailable or private", "only buyers", "stream-gated", "subscription", "is not public",
        ]),
        (Removed, &[
            "removed", "deleted", "not found", "does not exist", "no longer", "has expired", "have expired", "video unavailable", "is not available", "is unavailable",
            "http 404", "http 410", "has no public item", "has no video with", "has no post", "has no such", "has no public video", "terminated", "taken down",
        ]),
        (Unsupported, &[
            "unsupported", "not supported", "not a valid web link", "no media found", "has no video", "has no playable", "no downloadable", "no compatible video", "no audio stream",
            "no video and audio pair", "are not saved", "nothing to download", "open it on that site",
        ]),
        (Refused, &["http 401", "http 403", "http 429", "refused"]),
        (Network, &[
            "request to ", "download from ", "reading response failed", "connection error", "connection closed early", "download stalled", "sent more bytes", "invalid json from",
            "http 5", "timed out", "too many redirects",
        ]),
    ]
};

impl ErrorCode {
    pub fn of(error: &str) -> ErrorCode {
        let e = error.to_lowercase();
        WORDS.iter().find(|(_, words)| words.iter().any(|w| e.contains(w))).map_or(ErrorCode::Internal, |(c, _)| *c)
    }
}

#[cfg(test)]
mod tests {
    use super::ErrorCode::*;
    use super::*;

    #[test]
    fn sorts_the_messages_the_engine_writes() {
        for (e, want) in [
            ("HTTP 403 while downloading", Refused),
            ("The site refused the download (HTTP 410)", Refused),
            ("YouTube says: Sign in to confirm you’re not a bot", BotCheck),
            (BOT_CHECK, BotCheck),
            ("YouTube says: Sign in to confirm your age", SignIn),
            ("YouTube says: Video unavailable", Removed),
            ("YouTube says: This video has been removed by the uploader", Removed),
            ("YouTube says: The uploader has not made this video available in your country", Region),
            ("YouTube playlist is private or unavailable", SignIn),
            ("The YouTube playlist \"x\" has no available videos", Empty),
            ("This Spreaker show has no public episodes", Empty),
            ("X returned no data: the post may be deleted, protected or age-restricted (login is v2)", SignIn),
            ("HTTP 404 from api.x", Removed),
            ("HTTP 503 from api.x", Network),
            ("request to x.com failed: timed out", Network),
            ("Not enough free storage: this needs about 2.0 GB but only 1.0 GB is free", DiskFull),
            ("cannot write /x/y: No space left on device (os error 28)", DiskFull),
            ("Permission Denial: reading dev.x uri content://x requires that you obtain access", FolderLost),
            ("Unsupported X link: expected a post (…/status/<id>) URL", Unsupported),
            ("Vimeo only streams this video with DRM protection, so it can't be downloaded", Unsupported),
            ("This X post has no downloadable media", Unsupported),
            ("download thread panicked", Internal),
            ("Media validation failed: missing video track", Internal),
        ] {
            assert_eq!(ErrorCode::of(e), want, "{e}");
        }
    }

    #[test]
    fn a_code_from_a_newer_version_still_loads() {
        assert_eq!(serde_json::from_str::<ErrorCode>("\"sign_in\"").unwrap(), SignIn);
        assert_eq!(serde_json::from_str::<ErrorCode>("\"quota\"").unwrap(), Internal);
    }
}
