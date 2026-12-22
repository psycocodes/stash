//! Extractor registry: maps a link to the site extractor that owns it.

pub mod abcnews;
pub mod acast;
pub mod acfun;
pub mod amp;
pub mod aparat;
pub mod applepodcasts;
pub mod archiveorg;
pub mod ard;
pub mod art19;
pub mod audioboom;
pub mod audiomack;
pub mod audius;
pub mod arte;
pub mod bandcamp;
pub mod bandlab;
pub mod bbc;
pub mod bilibili;
pub mod bilibililive;
pub mod bitchute;
pub mod bluesky;
pub mod boxcom;
pub mod brightcove;
pub mod bunnycdn;
pub mod cbsnews;
pub mod ccc;
pub mod chzzk;
pub mod cloudflarestream;
pub mod cnbc;
pub mod cnn;
pub mod coub;
pub mod dailymotion;
pub mod dropbox;
pub mod dw;
pub mod espn;
pub mod facebook;
pub mod fifa;
pub mod flickr;
pub mod foxnews;
pub mod freesound;
pub mod generic;
pub mod genius;
pub mod giphy;
pub mod jamendo;
pub mod googledrive;
pub mod hearthis;
pub mod iheart;
pub mod imgur;
pub mod infoq;
pub mod instagram;
pub mod jiosaavn;
pub mod jwplayer;
pub mod kaltura;
pub mod kick;
pub mod likee;
pub mod linkedin;
pub mod loom;
pub mod mastodon;
pub mod medaltv;
pub mod mediafire;
pub mod mixcloud;
pub mod mixlr;
pub mod mlb;
pub mod mux;
pub mod naver;
pub mod nhk;
pub mod niconico;
pub mod ninegag;
pub mod nrk;
pub mod odysee;
pub mod okru;
pub mod omnyfm;
pub mod onedrive;
pub mod patreon;
pub mod pbs;
pub mod peertube;
pub mod picarto;
pub mod radiogarden;
pub mod pinterest;
pub mod pixeldrain;
pub mod podbean;
pub mod reddit;
pub mod rumble;
pub mod rutube;
pub mod sharechat;
pub mod shemaroome;
pub mod simplecast;
pub mod snapchat;
pub mod soop;
pub mod soundcloud;
pub mod spreaker;
pub mod steam;
pub mod streamable;
pub mod substack;
pub mod svt;
pub mod ted;
pub mod telegram;
pub mod tenor;
pub mod tiktok;
pub mod tumblr;
pub mod tver;
pub mod tunein;
pub mod twitcasting;
pub mod twitch;
pub mod twitter;
pub mod vidio;
pub mod videopress;
pub mod vidyard;
pub mod vimeo;
pub mod vocaroo;
pub mod wikimedia;
pub mod weverse;
pub mod wsj;
pub mod wistia;
pub mod youtube;
pub mod zdf;
pub mod zoom;

use crate::http::Http;
use crate::model::{Extracted, Format, Options, Protocol};
use std::sync::LazyLock;

/// A site extractor: owns the links whose host `matches`.
struct Site {
    name: &'static str,
    matches: fn(&str) -> bool,
    extract: fn(&Http, &str, &Options) -> Result<Extracted, String>,
}

macro_rules! site {
    ($m:ident) => {
        Site { name: $m::NAME, matches: $m::matches, extract: $m::extract }
    };
}

/// Host-matched extractors, first match wins. Adding a site is a `pub mod` line and a row here.
const SITES_BY_HOST: &[Site] = &[
    site!(youtube),
    site!(twitter),
    site!(vimeo),
    site!(dailymotion),
    site!(bluesky),
    site!(archiveorg),
    site!(bandcamp),
    site!(bandlab),
    site!(freesound),
    site!(genius),
    site!(mixlr),
    site!(audius),
    site!(audiomack),
    site!(jamendo),
    site!(imgur),
    site!(giphy),
    site!(tenor),
    site!(soundcloud),
    site!(odysee),
    site!(kick),
    site!(picarto),
    site!(radiogarden),
    site!(niconico),
    site!(bilibili),
    site!(bilibililive),
    site!(ted),
    site!(pinterest),
    site!(twitch),
    site!(twitcasting),
    site!(tiktok),
    site!(facebook),
    site!(instagram),
    site!(reddit),
    site!(dropbox),
    site!(boxcom),
    site!(videopress),
    site!(bunnycdn),
    site!(mux),
    site!(cloudflarestream),
    site!(googledrive),
    site!(pixeldrain),
    site!(mediafire),
    site!(telegram),
    site!(mixcloud),
    site!(applepodcasts),
    site!(podbean),
    site!(spreaker),
    site!(audioboom),
    site!(simplecast),
    site!(acast),
    site!(art19),
    site!(omnyfm),
    site!(hearthis),
    site!(tunein),
    site!(iheart),
    site!(vocaroo),
    site!(bitchute),
    site!(okru),
    site!(rutube),
    site!(rumble),
    site!(wistia),
    site!(jwplayer),
    site!(vidyard),
    site!(snapchat),
    site!(linkedin),
    site!(likee),
    site!(tumblr),
    site!(medaltv),
    site!(ninegag),
    site!(coub),
    site!(flickr),
    site!(steam),
    site!(streamable),
    site!(substack),
    site!(loom),
    site!(naver),
    site!(chzzk),
    site!(acfun),
    site!(vidio),
    site!(ard),
    site!(arte),
    site!(zdf),
    site!(svt),
    site!(nrk),
    site!(dw),
    site!(nhk),
    site!(brightcove),
    site!(kaltura),
    site!(onedrive),
    site!(jiosaavn),
    site!(sharechat),
    site!(shemaroome),
    site!(cbsnews),
    site!(cnbc),
    site!(cnn),
    site!(foxnews),
    site!(abcnews),
    site!(bbc),
    site!(wsj),
    site!(patreon),
    site!(espn),
    site!(fifa),
    site!(mlb),
    site!(soop),
    site!(aparat),
    site!(tver),
    site!(wikimedia),
    site!(ccc),
    site!(infoq),
    site!(zoom),
    site!(pbs),
    site!(weverse),
];

/// Name of the extractor that will handle `url`.
pub fn site_for(url: &str) -> Option<&'static str> {
    if bluesky::post_ref(url).is_some() {
        return Some(bluesky::NAME); // also covers at:// URIs, which are not web URLs
    }
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    Some(match SITES_BY_HOST.iter().find(|s| (s.matches)(&host)) {
        Some(s) => s.name,
        // PeerTube runs on any host; its path shape identifies it.
        None if peertube::video_id(url).is_some() => peertube::NAME,
        // Mastodon too: `/@user/<id>` on any host (any other site of that shape falls back to generic).
        None if mastodon::status_ref(url).is_some() => mastodon::NAME,
        None => generic::NAME,
    })
}

/// A longer link is not one a person means to save.
const MAX_LINK: usize = 2048;

/// Whether `url` can be refused without asking the network: not a web link, or a known site's page of
/// a kind stash does not handle (a profile, a channel). Any other page is only known once it is read.
pub fn unsupported(url: &str, opts: &Options) -> bool {
    static OFFLINE: LazyLock<Http> = LazyLock::new(Http::offline);
    let web = url::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some_and(|h| !h.is_empty()));
    if url.len() > MAX_LINK || !web && bluesky::post_ref(url).is_none() {
        return true;
    }
    site_for(url) != Some(generic::NAME) && extract(&OFFLINE, url, opts).is_err_and(|e| e.starts_with("Unsupported "))
}

/// Forget what was kept between requests to `url`'s site, after it refused an address made with it.
pub fn forget_session(url: &str) {
    if site_for(url) == Some(youtube::NAME) {
        youtube::forget_visitor();
    }
}

/// Whether the broadcast is on air now. Extractors set it where they know; radio needs ICY headers for a direct link.
pub fn is_live(m: &crate::model::Media) -> bool {
    m.live
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    // Links copied out of HTML can carry escaped ampersands ("&amp;v=..."), sometimes twice over.
    let mut url = url.trim().to_string();
    while url.contains("&amp;") {
        url = url.replace("&amp;", "&");
    }
    // yt-dlp's "peertube:host:id" shorthand.
    if let Some((host, id)) = url.strip_prefix("peertube:").and_then(|r| r.split_once(':')) {
        url = format!("https://{host}/videos/watch/{id}");
    }
    // yt-dlp's "kaltura:partner:entry" shorthand.
    if let Some(u) = kaltura::shorthand_url(&url) {
        url = u;
    }
    extract_depth(http, &url, opts, 0)
}

fn extract_depth(http: &Http, url: &str, opts: &Options, depth: u8) -> Result<Extracted, String> {
    match site_for(url).ok_or_else(|| format!("Not a valid web link: {url}"))? {
        peertube::NAME => peertube::extract(http, url, opts),
        mastodon::NAME => mastodon::extract(http, url, opts).or_else(|e| generic::extract(http, url, opts, depth).map_err(|_| e)),
        generic::NAME => generic::extract(http, url, opts, depth),
        name => (SITES_BY_HOST.iter().find(|s| s.name == name).expect("site_for returns registered names").extract)(http, url, opts),
    }
}

/// An HLS master playlist; the downloader picks the variant (and separate audio) at download time.
pub(crate) fn hls_format(url: &str) -> Format {
    Format {
        id: "hls".into(),
        url: url.into(),
        protocol: Protocol::Hls,
        ext: "mp4".into(),
        vcodec: Some("avc1".into()),
        acodec: Some("mp4a".into()),
        height: None,
        fps: None,
        bitrate: None,
        filesize: None,
        language: None,
        preferred: true,
        animated_gif: false,
        headers: vec![],
    }
}

/// A progressive file. Codecs follow the extension: audio extensions get audio only, images
/// neither (kept as plain files), the rest video and audio with codecs "unknown".
pub(crate) fn file_format(id: &str, url: &str, ext: &str) -> Format {
    let audio_only = matches!(ext, "mp3" | "m4a" | "ogg" | "oga" | "opus" | "flac" | "wav" | "aac" | "weba" | "wma");
    let image = matches!(ext, "jpg" | "jpeg" | "png" | "gif" | "webp" | "avif");
    Format {
        id: id.into(),
        url: url.into(),
        protocol: Protocol::Https,
        ext: ext.into(),
        vcodec: (!audio_only && !image).then(|| "unknown".into()),
        acodec: (!image).then(|| if audio_only { ext.into() } else { "unknown".into() }),
        height: None,
        fps: None,
        bitrate: None,
        filesize: None,
        language: None,
        preferred: true,
        animated_gif: false,
        headers: vec![],
    }
}

/// A path segment percent-encoded (RFC 3986 unreserved characters kept), for file names in URLs.
pub(crate) fn encode_path(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Per-site support status shown in the app. Keep in step with docs/COMPATIBILITY.md.
pub const SITES: &[(&str, &str)] = &[
    ("YouTube / YouTube Music", "Videos, Shorts, playlists, audio-only, existing captions, live streams (recorded from the live edge until they end or Ctrl-C; verified 2026-12-16). No sign-in; 'made for kids' and age-restricted videos fail, and YouTube sometimes asks for sign-in on live streams."),
    ("X / Twitter", "Public posts with video, GIF or photos, a video in a post's card, captions, and broadcasts (x.com/i/broadcasts/<id> or a post with one). No sign-in. Verified 2026-12-22. Spaces, and videos of a quoted post beside the post's own, are not handled."),
    ("Vimeo", "Mostly blocked: Vimeo now streams logged-out plays with DRM (FairPlay/Widevine/PlayReady); those fail with a plain DRM error. Only DRM-free videos download."),
    ("Dailymotion", "Videos via the player metadata API (HLS)."),
    ("Instagram", "Public posts and reels (video, photos, carousels) without sign-in; Instagram rate-limits logged-out viewers, which shows as a login redirect."),
    ("Facebook", "Public videos and reels (HD/SD and DASH) without sign-in. Login-walled videos fail."),
    ("Reddit", "Video posts (v.redd.it HLS) through the embed page; works where Reddit's JSON API is blocked."),
    ("TikTok", "Videos via the page's rehydration data. Verified 2026-12-16 through a VPN exit outside India (tiktok.com is network-blocked in India): one video downloaded, ffmpeg decode clean. Short links, photo posts and videos TikTok blocks per network are not supported."),
    ("Twitch", "Clips, past broadcasts (VODs) and live channels (recorded until the stream ends or Ctrl-C; Twitch's inserted ads are skipped). Subscriber-only VODs fail."),
    ("Kick", "Clips, past broadcasts and live channels (recorded until the stream ends or Ctrl-C). Subscriber-only videos fail."),
    ("Picarto", "Live channels (picarto.tv/<channel>, recorded until the stream ends or Ctrl-C) and VODs (picarto.tv/<channel>/videos/<id>, /<channel>/profile/videos/<id>, /videopopout/<id>): HLS. Offline, 18+ (adult) and private/password-protected channels and VODs fail. Checked on 2026-12-15: a live 1080p60 channel recorded for 40 s, and a VOD's segments downloaded (25 s sample); the private-channel answer is unverified."),
    ("TwitCasting", "Live channels (twitcasting.tv/<user>, recorded from the live edge until the stream ends or Ctrl-C) and public recorded movies (twitcasting.tv/<user>/movie/<id>): HLS. Offline users, password-protected, login-required, member-only (group) and age-gated streams fail. Verified 2026-12-16: a 20-min public movie downloaded in full (396p H.264 + AAC, 1216 s). Live channels and the member-only and age-gated errors are unverified."),

    ("Radio Garden", "Stations (radio.garden/listen/<station>/<id>): the station's live stream, recorded until Ctrl-C or pause. Recorded live on 2026-12-15."),
    ("Pinterest", "Video, story and image pins; embedded videos are handed to their own site."),
    ("TED", "Talks (HLS and progressive H.264); YouTube-hosted talks go through YouTube."),
    ("Bilibili", "Videos (BV/av ids) up to 1080p without sign-in, multi-part videos as playlists. Paid and member-only videos fail."),
    ("Bilibili Live", "Live rooms (live.bilibili.com/<room>, /h5/<room>, /blanc/<room>): the H.264 HLS stream, recorded until the stream ends or Ctrl-C. Verified 2026-12-16 from India: a live room recorded 16 s, ffmpeg decode clean. Locked, password-protected and replay rooms fail."),
    ("Niconico", "Guest-viewable videos (encrypted HLS, decrypted with the stream's own key). Japan-only, member and paid videos fail."),
    ("Odysee / LBRY", "Videos and audio (original upload). Channels and livestreams are not supported."),
    ("Bluesky", "Public posts with video (own, next to a quote, or in the quoted post) via the public API: original upload, HLS fallback, captions."),
    ("Internet Archive", "Items at archive.org/details/...: single videos and recordings, and multi-file items as playlists. Restricted items fail."),
    ("Bandcamp", "Tracks and albums on *.bandcamp.com: the free 128 kbps MP3 stream only. Purchase-only tracks fail."),
    ("BandLab", "Tracks, posts, revisions and embeds (bandlab.com/track/<id>, /post/<id>, /revision/<id>, /embed/?id=<id>): the public M4A/MP3 mixdown or MP4 video. Albums and collections are not supported; private posts fail. Verified 2026-12-16: a 55 s track downloaded as 128 kbps AAC (.m4a); post, revision, embed, video and private-post paths are tested offline only."),
    ("Freesound", "Sounds (freesound.org/people/<user>/sounds/<id>/): the public full-length MP3 preview (128 kbps HQ preferred, 64 kbps LQ fallback; the original WAV/FLAC upload needs a Freesound login and is not downloaded). Verified 2026-12-16: a 130 s sound downloaded as its HQ MP3 preview (180 kbps VBR, decoded)."),
    ("Genius", "Video pages (genius.com/videos/<slug>) and articles with a Brightcove video (genius.com/a/<slug>): Brightcove HLS up to 1080p. Lyrics pages and third-party embeds (YouTube/Spotify) are not supported. Verified 2026-12-16: a 388 s video downloaded at 1080p H.264 + AAC; article pages are tested offline only."),
    ("Audius", "Tracks, playlists and albums (audius.co/<artist>/<track>, /playlist/<slug>, /album/<slug>) and artist pages (their tracks as a playlist): the public MP3 stream. Stream-gated tracks fail with that reason. Verified live on 2026-12-15 for public tracks, playlists and artist pages; the gated-track error is unverified."),
    ("Audiomack", "Songs (audiomack.com/<artist>/song/<slug>, /song/<artist>/<slug>, /embed/song/...), albums (/album/...) and playlists (/playlist/...): the public HQ M4A/MP3 stream via the v1 API. Private and Audiomack+-only tracks fail. Verified 2026-12-16: one 125 s track downloaded as 256 kbps AAC (.m4a) and one 249 s track as 192 kbps MP3 (both decoded), and an album and playlist were probed; private and Audiomack+ errors are tested offline only."),
    ("Jamendo", "Tracks and albums (jamendo.com/track/<id>, /album/<id>, licensing.jamendo.com): FLAC, with MP3 (VBR and 96k) as the other formats. Downloaded on 2026-12-15."),
    ("Imgur", "Posts, albums and galleries; animated images as MP4."),
    ("Giphy", "GIFs and clips (giphy.com/gifs/..., /clips/..., media*.giphy.com, i.giphy.com): MP4 renditions (audio-enabled MP4s for clips) and original GIF."),
    ("Tenor", "GIF pages (tenor.com/view/..., /<lang>/view/...) and direct media links: MP4 renditions and the GIF file."),
    ("SoundCloud", "Tracks, sets and artist pages: the public stream (MP3 or AAC). Go+-only tracks (30 s previews) and DRM streams fail."),
    ("JioSaavn", "Songs (jiosaavn.com/song/<slug>/<id>, saavn.com/s/song/…): the 320 kbps M4A when the song offers it, else 128 kbps. Albums (/album/…) and playlists (/featured/…, /s/playlist/…) expand to their songs. Verified live on 2026-12-15: one song downloaded at 320 kbps, one album, and the first 50-song page of one playlist. Unverified: playlists longer than one page, and the error for JioSaavn Pro or region-locked songs, which is a generic message. Artist pages and shows are not supported."),
    ("PeerTube", "Videos on any PeerTube instance (/videos/watch/..., /w/...), with captions."),
    ("Dropbox", "Shared files (/s/..., /scl/fi/...): the original file. Shared folders and password-protected links fail."),
    ("Box", "Shared files (<account>.app.box.com/s/<name>[/file/<id>], ent.box.com): the original file, with the file name as title. Shared folders, password-protected links and files with downloads turned off fail. Downloaded on 2026-12-16: one public 74 s 720p H.264+AAC video."),
    ("Google Drive", "Files shared with anyone who has the link: the original file. Folders and Google Docs fail; the large-file warning page is handled but unverified."),
    ("Pixeldrain", "Shared files (/u/<id>, /api/file/<id>) and lists (/l/<id>): the original file with its real name. Captcha-gated and rate-limited files fail; list expansion is based on the API spec and unverified on a populated list."),
    ("MediaFire", "Public files (/file/..., /?...) and folders (/folder/... as playlists): the original file. Password-protected, malware-flagged and taken-down files fail."),
    ("Telegram", "Public channel posts with a video (t.me/<channel>/<id>): the first video of the post. Private channels fail."),
    ("Mixcloud", "Shows (mixcloud.com/<user>/<show>/): the progressive M4A, HLS as fallback. Exclusive (Select) and region-restricted shows fail."),
    ("Mixlr", "Public recordings (<channel>.mixlr.com/recordings/<id>) and live events (<channel>.mixlr.com/events/<id>): the signed MP3/M4A/AAC/OGG recording or progressive live stream (recorded until the event ends or Ctrl-C). Ended, unstarted and non-public events fail. Verified 2026-12-16: a 2 h public recording downloaded at 192 kbps MP3 (7188 s, decoded) and an ended event returned its ended-event error; active live events are tested offline only."),
    ("Apple Podcasts", "Episode links (?i=<id>): the published MP3/M4A enclosure. Show-only links are not expanded."),
    ("Podbean", "Episode pages (<show>.podbean.com/e/<slug>/): the published MP3."),
    ("Spreaker", "Podcast episodes and shows (spreaker.com/episode/...--<id>, podcast/...--<id>): MP3 audio and show playlists."),
    ("Audioboom", "Episodes (audioboom.com/posts/<id>, /boos/<id>) and channels (/channels/<id>, /channel/<slug>, .rss as playlists): the public MP3 stream. Private and subscriber-only episodes fail. Verified live on 2026-12-15 on public episodes and channels; the locked-episode error is unverified."),
    ("Simplecast", "Podcast episodes (api.simplecast.com/episodes/<uuid>, player.simplecast.com/<uuid>, <show>.simplecast.com/episodes/<slug>) and shows (<show>.simplecast.com, /episodes, first 100 episodes as a playlist): the published MP3. Verified live on 2026-12-16: an 89-minute episode downloaded and decoded (MP3), and the player, subdomain episode and show endpoints probed."),
    ("Acast", "Podcast episodes (shows.acast.com/<show>/episodes/<episode>, www.acast.com/<show>/<episode>, embed.acast.com/<show>/<episode>, play.acast.com/s/<show>/<episode>) and shows (acast.com/<show>, shows.acast.com/<show>, play.acast.com/s/<show> as playlists): the published MP3. Premium episodes fail with an error. Verified live on 2026-12-16: a 46-minute episode downloaded and decoded (MP3), and play.acast.com and a show playlist were probed; the premium-episode error is unverified."),
    ("Art19", "Podcast episodes (art19.com/shows/<show>/episodes/<uuid>, rss.art19.com/episodes/<uuid>.mp3): the published MP3. Subscriber-only episodes fail; shows are not supported. Verified live on 2026-12-16: an 8.8-minute episode downloaded and decoded (MP3), and the show-episode URL probed; the subscriber-only error is unverified."),
    ("Omny.fm", "Podcast episodes (omny.fm/shows/<show>/<episode>[/embed]), playlists (omny.fm/shows/<show>/playlists/<slug>[/embed]) and shows (omny.fm/shows/<show>): the published MP3, with playlists and shows expanded to episode links. Verified live on 2026-12-16: a 31-minute episode downloaded and decoded (MP3), and an embed page, a show and a playlist were probed."),
    ("hearthis.at", "Tracks (hearthis.at/<artist>/<track>/, optional share secret /<secret>/, /embed/) and sets (/<artist>/set/<slug>/, /set/<id>/): original download (WAV/MP3) preferred when public, else the MP3 stream. Private and fan-exclusive tracks fail. Verified live on 2026-12-15 on public tracks (WAV download and MP3 stream), a private track error, and a 6-track set; fan-exclusive tracks and private sets are unverified."),
    ("TuneIn", "Live radio stations (tunein.com/radio/<name>-s<id>/), podcast episodes (tunein.com/podcasts/.../?topicId=<id>) and embed players (tunein.com/embed/player/<id>): direct MP3/AAC/OGG streams or HLS (stations record until Ctrl-C or pause). Show pages are not expanded; subscription-only and geo-locked stations fail. Verified 2026-12-16: Jazz24 live recorded for 22 s (40 s buffered, 128 kbps MP3) and a 300 s BBC News episode downloaded at 128 kbps MP3; embed players and geo-locked/subscription errors are tested offline only."),
    ("iHeartRadio", "Podcast episodes (iheart.com/podcast/<show>/episode/<title>-<id>) and podcast shows (iheart.com/podcast/<show>-<id>, iheartpodcastnetwork.com, expanded as a playlist): the published MP3/M4A enclosure. Live radio stations are not supported (US/CA/AU geo-locked and session-gated). Verified 2026-12-16: a 122 s episode downloaded at 128 kbps MP3 (decoded), and an embed episode URL and show playlist were probed."),
    ("Vocaroo", "Voice recordings (vocaroo.com/<id>, voca.ro/<id>, vocaroo.com/embed/<id>): the MP3 audio."),
    ("Substack", "Posts with a video or podcast audio (<pub>.substack.com/p/<slug>): the HLS video or the podcast audio, with cover and duration. Paid posts fail with a paid-subscriber error. Custom domains are not matched. Downloaded on 2026-12-15: a 69-minute podcast (MP3) and a 29-minute 1080p video (HLS). Paid-post marker unverified."),
    ("BitChute", "Videos (bitchute.com/video/<id>/): the MP4 or HLS stream. Channels and playlists are not supported."),
    ("OK.ru", "Videos (ok.ru/video/<id>): progressive MP4 renditions and HLS. Live streams and external players fail."),
    ("Rutube", "Videos via the public API (HLS). Unverified: Rutube's stream host was unreachable from the test network on 2026-12-15."),
    ("Rumble", "Videos (rumble.com/v<id>-<slug>.html and /embed/v<id>/): MP4 renditions when offered, otherwise the HLS master, which also carries live streams. Unverified: not yet built or downloaded on a device."),
    ("Mastodon", "Public posts with video on any instance (https://<instance>/@user/<id>): the original file."),
    ("Wistia / JW Player / Vidyard", "Hosted-player links, and the same players embedded in other sites' pages (found by the generic extractor)."),
    ("WordPress VideoPress", "Videos (videopress.com/embed/<id>, /v/<id>, video.wordpress.com/embed/<id>) via the public WordPress.com API: the MP4 tiers (224p, 360p, 720p on a 16:9 source) and the original upload when public. Videos rated above general audiences fail. iframes in other sites' pages are found by the generic extractor. Downloaded on 2026-12-16: the demo video's 224p and 360p tiers (640x360 H.264+AAC, 10 min); a third-party page's embed was probed."),
    ("Bunny Stream", "Videos (iframe.mediadelivery.net/embed|play/<library>/<video>, player.mediadelivery.net, video.bunnycdn.com): the HLS playlist, plus the original upload when the library offers it; the embed page is read with a generic Referer. MediaCage-protected and hotlink-restricted videos fail. Downloaded on 2026-12-16: one 106 s 1080p H.264+AAC video (the original), and its 360p-capped HLS rendition; the original is skipped when a height cap is set. iframes in other sites' pages are found by the generic extractor (tested on a fixture only; no live page was found)."),
    ("Mux", "Videos (stream.new/v/<id>, player.mux.com/<id>): the public HLS stream, with the playback id as title; a signed playback token in the link is passed on (unverified). iframes and <mux-player>/<mux-video> elements in other sites' pages are found by the generic extractor. Downloaded on 2026-12-16: one 20 s 1080p H.264+AAC video from stream.new; a third-party <mux-player> page was probed, not downloaded."),
    ("Cloudflare Stream", "Videos (watch|iframe|customer-*.cloudflarestream.com/<id>, the embed player script URL with ?video=<id>, videodelivery.net): the public HLS manifest, with the video id as title. Private and signed-URL-only videos fail. Embeds in other sites' pages are found by the generic extractor. Downloaded on 2026-12-16: one 11 s 1080p H.264 video (it has no audio track), and the same player found in a third-party page (probe only)."),
    ("Brightcove", "Player links (players.brightcove.net/<account>/<player>_<embed>/index.html?videoId=<id>): HLS or MP4 with captions, no sign-in. DRM and DASH-only videos fail. Embeds in other sites' pages are found by the generic extractor. Verified live on a public video (HLS) on 2026-12-15; the MP4 path is unverified."),
    ("Kaltura", "Player and embed links on kaltura.com and cdnapisec.kaltura.com, and kaltura:<partner>:<entry>: ready MP4 flavors (HLS when none is ready) and captions. Private, DRM and playlist entries fail. Verified on one public university embed only."),
    ("OneDrive / SharePoint", "Public share links: 1drv.ms and onedrive.live.com files and folders (a folder's first page of files), and tenant.sharepoint.com/:v:/… file links. Sign-in links fail. Business links verified live on one public video; personal links unverified (no working public link found on 2026-12-15)."),
    ("ShareChat / Moj", "Videos on sharechat.com/video/<id> and mojapp.in/@<user>/video/<id>: the MP4 the page plays (schema.org metadata), with uploader and duration. Downloaded on 2026-12-15: one ShareChat and one Moj video; sharechat.com/post/ video posts and HLS are unverified or not offered. Image posts fail with a no-video error. Profile, tag and story links are not supported."),
    ("Snapchat", "Spotlight videos: the MP4 from the page's metadata. Public stories are not supported."),
    ("LinkedIn", "Public posts with video (/posts/..., /feed/update/urn:li:activity:...): progressive MP4 renditions and captions."),
    ("Tumblr", "Posts with Tumblr-hosted video; posts embedding another site's video name that site."),
    ("Medal", "Clips: the source MP4."),
    ("9GAG", "Video posts: the MP4 rendition."),
    ("Coub", "Coubs: the video loop and its separate audio, merged."),
    ("Flickr", "Videos. Unverified: Flickr's API answered 502 on 2026-12-15."),
    ("Streamable", "Videos (MP4) via the public API. Verified 2026-12-16 through a VPN exit outside India (streamable.com is network-blocked in India): one video downloaded, ffmpeg decode clean."),
    ("Loom", "Shared videos (HLS with signed URLs)."),
    ("Naver TV", "Videos and clips (tv.naver.com/v/..., /h/...) via Naver's clip viewer: MP4 and HLS."),
    ("Chzzk", "Past broadcasts (chzzk.naver.com/video/<no>), HLS. Clips and live streams are not supported."),
    ("AcFun", "Videos (acfun.cn/v/ac<id>, multi-part with _<n>): HLS renditions."),
    ("Vidio", "Free videos (HLS). Premium videos fail."),
    ("ARD Mediathek", "Videos (HLS, subtitles). Items restricted to Germany fail with that reason."),
    ("ARTE", "Videos on arte.tv (<lang>/videos/<id>/…, api.arte.tv config and embed players): one HLS stream. French and German pages get that language's voice; other editions get the original voice. The stream's subtitle tracks are saved as one WebVTT file per language (full tracks over forced ones). Other versions (VOSTF, audio description) are not offered. Expired, region-restricted and rights-less videos fail with ARTE's message. Collections (RC-…) and LIVE fail. Downloaded on 2026-12-15: a 43-minute episode, H.264 1080p with French audio; on 2026-12-16 its six subtitle languages (fr, de, en, es, pl, it), cues to 42:59. Unverified: the region-restriction payload and the embed player."),
    ("ZDF", "Videos on zdf.de and zdfheute.de (HLS). Some items only play in Germany."),
    ("SVT Play", "Videos and clips (HLS). Items restricted to Sweden fail with that reason."),
    ("NRK", "Programmes on tv.nrk.no and clips on nrk.no (HLS). Items restricted to Norway fail."),
    ("Deutsche Welle", "Videos (dw.com/<lang>/.../video-<id>: HLS and WebVTT captions), audio/podcasts (audio-<id>: MP3), and public live TV channels (live-tv/channel-<name>: HLS). Downloaded on 2026-12-15: a 1080p video, a 28-minute podcast MP3, and 42 s of the English live channel at 1080p."),
    ("NHK WORLD-JAPAN", "On-demand videos (shows/<id>, ondemand/video/<id>: HLS), on-demand audio (shows/audio/<id>, ondemand/audio/<id>: HLS), and live TV (live/, live_tv/: HLS). NHK World Premium (ja/live_tv/) fails inside Japan; captions inside HLS playlists are not extracted as sidecar files. Verified 2026-12-16: a 28-min episode downloaded in full (720p, the top variant, 1679 s). Live TV (separate audio track) recorded 54 s, 720p, video and audio fetched at the same segment sequence. Audio episodes are unverified."),

    ("Steam", "Store game trailers (store.steampowered.com/app/<appid>): HLS and progressive MP4/WebM when offered. Multi-trailer apps expand as playlists; apps returning success=false (including gated apps) fail."),
    ("CBS News", "Videos (cbsnews.com/video/<slug>/), articles with an embedded main video (cbsnews.com/news/<slug>/), and public live streams (cbsnews.com/live/): HLS and WebVTT captions when present. TV-provider, Paramount+ and DRM streams fail; geo-restricted streams fail with CBS's message. Verified 2026-12-16: a 275 s video (1080p, English captions) and 52 s of the CBS News 24/7 live stream (1080p). Articles and the geo-restricted, DRM and TV-provider errors are unverified."),

    ("CNBC", "Video pages (cnbc.com/video/<yyyy>/<mm>/<dd>/<slug>.html): the adaptive HLS stream, up to 1080p. Other CNBC pages go to generic discovery. Verified 2026-12-16: a 65 s video downloaded at 1080p H.264 + AAC; premium or restricted videos are unverified."),
    ("CNN", "Video pages and articles with videos on cnn.com, edition.cnn.com, money.cnn.com and cnnespanol.cnn.com: the MP4 rendition (1080p when offered), HLS as the other format, and WebVTT captions. An article with several videos expands to a playlist. Verified 2026-12-16: a 6-minute video downloaded at 1080p H.264 + AAC with English captions. Multi-video articles and audio pages are unverified."),
    ("Fox News", "Videos (video.foxnews.com/v/<id>, foxnews.com/video/<id>, video.foxbusiness.com/v/<id>): the adaptive HLS stream (up to 720p on the tested video) and WebVTT captions. Articles are not parsed for embedded videos. Verified 2026-12-16: a 6-minute video downloaded at 720p H.264 + AAC with its captions."),
    ("ABC News", "Videos (abcnews.go.com/.../video/<slug>-<id>, abcnews.com/video/<id>, video/embed?id=): the adaptive HLS stream. Captions (an unverified transcript format) and story pages are not handled. One 720p H.264 + AAC sample ran 1096 s despite a 180 s feed value. On 2026-12-16 the corrected probe matched its complete HLS playlist."),
    ("BBC News and Sounds", "BBC News videos and articles with clips (bbc.com/news/videos/<id>, /news/articles/<id>), and programme, music and Sounds clips (bbc.co.uk/programmes/<pid>, /sounds/play/<pid>, /music/clips/<pid>): HLS video (720p50 on the tested clip) or AAC audio, with TTML captions saved as a sidecar. BBC iPlayer is not supported, and UK-only items fail with BBC's message. Verified 2026-12-16: a News clip (720p H.264 + AAC, captions) and a 59-minute Sounds episode (AAC). The UK-only error and articles with several clips are unverified."),
    ("Wall Street Journal", "Videos with a GUID in the link (wsj.com/video/<slug>/<GUID>.html, barrons.com/video/..., video-api.wsj.com/api-video/player/iframe.html?guid=<GUID>): the HLS master or an MP4 rendition. Article pages are not parsed for videos. Verified 2026-12-16: a 90 s video downloaded at 720p H.264 + AAC; videos on wsj.com pages themselves are unverified (the site answers HTTP 401 to non-browser page requests)."),

    ("ShemarooMe", "Free (ad-supported) movies and show episodes (shemaroome.com/movies/<title>, /shows/<show>/<episode>): HLS up to 1080p with the English subtitles as SRT. Premium titles fail with a sign-in and subscription message. Verified 2026-12-16: a 2 h 56 min movie downloaded in full (1080p H.264 + AAC, decoded) and the premium-title error on another. Show episodes are unverified."),
    ("Patreon", "Public posts (patreon.com/posts/<title>-<id>, /<creator>/posts/<id>, /creation?hid=<id>): the post's video (HLS, with its auto-generated captions), audio or attached media files; an embedded YouTube/Vimeo player goes to that site, and a post with several media becomes a playlist. Patrons-only and image-only posts fail. Verified 2026-12-16: an 18 s video with captions (H.264 + AAC) and a 98-minute podcast MP3. Playlist, embed and in-text media paths are tested offline only."),
    ("ESPN", "Video clips (espn.com/video/clip/_/id/<id>, espn.com/video/clip?id=<id>, espn.com/video/iframe/twitter/?id=<id>, espn.com/<section>/video/<id>/<slug>, and espn.go.com / espn.in / espn.co.uk / espn.com.au / espn.com.br equivalents): the progressive MP4 and adaptive HLS playlist from the public clip API. Authenticated WatchESPN streams and non-clip pages fall back to generic discovery. Verified 2026-12-16: a 17 s clip downloaded in full (1080p H.264 + AAC, 17.9 s) and espn.in probed; iframe, section-video and generic-fallback paths are tested offline or unverified."),
    ("FIFA+", "Videos on fifa.com (fifa.com/<lang>/watch/<id>, fifa.com/fifaplus/<lang>/watch/<id>): the HLS master from the UpLynk preplay endpoint. DRM-flagged videos fail. Verified 2026-12-16: a 28 s highlight downloaded in full (1080p H.264 + AAC, 28.3 s) and the 2006 Final full match replay probed; DRM refusal and generic-fallback paths are tested offline only."),
    ("MLB", "Video clips (mlb.com/video/<slug>, mlb.com/<team>/video/<slug>, legacy .../c-<id>, and m.mlb.com/shared/video/embed/embed.html?content_id=<id>): the progressive MP4 (up to 720p59 on modern clips), adaptive HLS playlist, and WebVTT captions when present. MLB.TV game streams (/tv/...) require an MLB account and fail; other MLB pages fall back to generic discovery. Verified 2026-12-16: a 28 s modern clip downloaded in full (720p H.264 + AAC, 27.8 s) with English VTT captions, a legacy c-<id> clip probed, and an MLB.TV link refused; embed and generic-fallback paths are tested offline or unverified."),
    ("Likee", "Videos (likee.video/@<user>/video/<id>, likee.video/v/<code>): the MP4 from the page, the watermark-free copy preferred. Unverified: every Likee page redirected to its not-found page from the test network on 2026-12-16, so this is built from a synthetic page only and needs a check from another network."),
    ("SOOP (AfreecaTV)", "Public VODs (vod.sooplive.com/player/<id>, /PLAYER/STATION/<id>): HLS (multi-part VODs expand as a playlist). Subscriber-only, private, removed and age-restricted VODs fail; live channels are not supported. Verified 2026-12-16: a 211 s VOD downloaded in full (576p H.264 + AAC, decoded), and subscriber-only, private, missing and age-restricted VODs returned their refusal errors. Multi-part playlists are tested offline only."),
    ("Aparat", "Videos (aparat.com/v/<id>, /video/video/embed/videohash/<id>/...): HLS and progressive MP4 renditions. Password-protected and removed videos fail. Verified 2026-12-16: a 231 s video downloaded in full (360p H.264 + AAC, decoded), and a missing id failed. Password-protected and multi-tier labelled MP4 paths are tested offline only."),
    ("TVer", "Catch-up episodes (tver.jp/episodes/<id>): HLS and WebVTT captions via TVer's STREAKS backend. Plays only in Japan; live simulcasts, DRM streams, Brightcove-only episodes and series pages fail. Unverified (needs VPN check): checked from outside Japan on 2026-12-16 up to STREAKS' GEO_RESTRICTED refusal; the playback and caption parser is tested offline only."),
    ("Wikimedia Commons", "Public media files (commons.wikimedia.org/wiki/File:<name>): the original file, transcoded derivatives, and timedtext WebVTT subtitles. Verified live on 2026-12-16: a 45 s 240p WebM (VP9+Opus, 1.5 MB) and its German VTT track downloaded and decoded; the 1080p stream (>4 MB, 4 parallel range workers) and additional concurrent subtitle requests hit HTTP 429 from Wikimedia's CDN under the current downloader."),
    ("media.ccc.de", "Conference talks (media.ccc.de/v/<slug>) and conference playlists (/c/<conf>): progressive MP4/WebM, audio-only MP3/Opus, and SRT subtitles. Verified live on 2026-12-16: a 113 s 1080p H.264+AAC talk downloaded and decoded; 30C3 talk formats and the 37-event DS2023 conference playlist were probed."),
    ("InfoQ", "Presentations (infoq.com/presentations/<slug>, /<lang>/presentations/<slug>): CloudFront-signed MP4 video and optional MP3 audio. Verified live on 2026-12-16: a 61-minute presentation MP4 (H.264+AAC, 135 MB) and a 61-minute audio MP3 (59 MB) downloaded and decoded."),
    ("Zoom", "Public cloud recordings (<host>.zoom.us/rec/play|share/<id>) and Zoom Clips (zoom.us/clips/share/<id>): MP4 streams (with-share, camera, screen) with VTT captions, or HLS for Clips. Passcode-protected, email-gated and expired recordings fail. Verified live on 2026-12-16: a 1080p Zoom Clip downloaded and decoded, a 2 h Detroit share recording and its VTT captions were probed (200 OK), and an expired recording failed with Zoom's message; passcode-protected recordings are unverified."),
    ("PBS", "US-only public television videos (pbs.org, player.pbs.org, pbskids.org, member stations): HLS/MP4 streams and captions. Unverified (needs VPN check): built on 2026-12-16 from yt-dlp logic and offline fixtures only; player pages returned video-unavailable from the non-US test network."),
    ("Weverse", "Public past lives and VOD media posts (weverse.io/<artist>/live/<id>, /<artist>/media/<id>): progressive MP4 renditions and WebVTT/TTML captions; YouTube-embedding media posts are handed to YouTube. Membership-only, paid, DRM, live-on-air and moment posts fail. Verified 2026-12-16: a 17 s silent media post (720x1274 H.264, decoded) and a 50-minute live replay (360p H.264 + AAC with 9 VTT subtitle files) downloaded in full; a YouTube-embedding media post and a 404 post were probed. Membership-only, live-on-air and DRM refusals are tested offline only."),
    ("Direct file links", "Any HTTP(S) file is saved byte-for-byte with its server-provided name. Internet radio stream URLs (Icecast/Shoutcast) are recorded until Ctrl-C or pause, and a resume continues the same file. Static DASH manifests (.mpd links): SegmentTemplate ($Number$, $Time$, SegmentTimeline), SegmentList and single-file representations; live, multi-period and DRM manifests fail. Verified 2026-12-16 on public DASH test vectors: SegmentTimeline 720p + AAC 654 s, $Number$ 2160p + AAC 635 s, single files 1080p + AAC 734 s; a two-period manifest is refused."),
    ("HLS (.m3u8)", "HLS streams, unencrypted or AES-128, including separate audio renditions. SAMPLE-AES and DRM streams fail."),
    ("Other sites", "Generic discovery of Open Graph / <video> / JSON-LD media only. Not a match for yt-dlp's site coverage."),
];
