//! Vault folders and their routing rules, as specified in `docs/RULES.md`.
//!
//! A folder may carry a rule: a canonical host, a media type, or both. A finished download is routed
//! to the deepest, most specific matching folder; with no match it stays in the base folder. Rules are
//! read from a folder's name (inferred) or set by hand (explicit). Everything here is deterministic:
//! no network, no model, no clock.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

/// The kinds of download a type rule can match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Video,
    Audio,
    Photo,
    Gif,
    Playlist,
    Captions,
}

impl MediaType {
    pub const ALL: [MediaType; 6] = [
        Self::Video,
        Self::Audio,
        Self::Photo,
        Self::Gif,
        Self::Playlist,
        Self::Captions,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Photo => "photo",
            Self::Gif => "gif",
            Self::Playlist => "playlist",
            Self::Captions => "captions",
        }
    }

    pub fn parse(s: &str) -> Option<MediaType> {
        Self::ALL.into_iter().find(|t| {
            t.word() == s.trim().to_ascii_lowercase()
                || (s.eq_ignore_ascii_case("caption") && *t == Self::Captions)
        })
    }

    /// The type of a file, from its extension, for the Vault's file cards.
    pub fn of_extension(ext: &str) -> Option<MediaType> {
        Some(match ext.to_ascii_lowercase().as_str() {
            "mp4" | "mkv" | "webm" | "mov" | "m4v" | "avi" | "ts" | "flv" | "3gp" => Self::Video,
            "mp3" | "m4a" | "aac" | "opus" | "ogg" | "oga" | "flac" | "wav" | "weba" | "alac" => {
                Self::Audio
            }
            "jpg" | "jpeg" | "png" | "webp" | "heic" | "avif" | "bmp" => Self::Photo,
            "gif" => Self::Gif,
            "srt" | "vtt" | "ass" | "ssa" | "ttml" | "lrc" => Self::Captions,
            "m3u" | "m3u8" | "pls" => Self::Playlist,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Inferred,
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub media: Option<MediaType>,
    pub origin: Origin,
}

impl Rule {
    /// Rank of the rule kind: host and type (0), host (1), type (2).
    fn kind_rank(&self) -> u8 {
        match (&self.host, &self.media) {
            (Some(_), Some(_)) => 0,
            (Some(_), None) => 1,
            _ => 2,
        }
    }

    fn predicate(&self) -> (Option<&str>, Option<MediaType>) {
        (self.host.as_deref(), self.media)
    }

    /// Whether the rule matches a download from `host` (canonical, or `None` when unknown) of type `media`.
    pub fn matches(&self, host: Option<&str>, media: Option<MediaType>) -> bool {
        if self.host.is_none() && self.media.is_none() {
            return false;
        }
        let host_ok = match (&self.host, host) {
            (None, _) => true,
            (Some(r), Some(h)) => host_matches(r, h),
            (Some(_), None) => false,
        };
        host_ok && self.media.is_none_or(|t| Some(t) == media)
    }

    /// A short description, for pills and sentences: `youtube`, `audio`, `youtube · audio`.
    pub fn label(&self) -> String {
        let site = self
            .host
            .as_deref()
            .map(|h| h.strip_suffix(".com").unwrap_or(h).to_string());
        match (site, self.media) {
            (Some(s), Some(t)) => format!("{s} · {}", t.word()),
            (Some(s), None) => s,
            (None, Some(t)) => t.word().to_string(),
            (None, None) => String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u64,
    pub parent: Option<u64>,
    pub name: String,
    /// Immutable creation order, used to break ranking ties.
    pub order: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<Rule>,
    /// The user chose "No rule": inference stays off until they set a rule again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_rule: bool,
    /// Why an inferred rule was not installed (it duplicates another folder's rule).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<String>,
    /// Colour palette, for example `poster-3`. Clients own the palette names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    pub next_id: u64,
    pub folders: Vec<Folder>,
    /// What the last [`Tree::remove`] took and the subfolders it moved up, for [`Tree::restore_last`].
    /// Undo does not outlive the process.
    #[serde(skip)]
    removed: (Vec<Folder>, Vec<u64>),
}

/// One line of the Rules page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuleRow {
    /// The folder it belongs to.
    pub id: u64,
    /// Its path below the base folder.
    pub folder: String,
    pub host: Option<String>,
    #[serde(rename = "type")]
    pub media: Option<MediaType>,
    pub origin: Origin,
    /// Why this rule never decides anything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflict: Option<String>,
}

/// Where a download would go, and which rule says so. All `None` for the base folder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Place {
    pub folder: Option<String>,
    pub id: Option<u64>,
    pub rule: Option<Rule>,
}

/// Sorts rules in the order they win.
type Rank = (std::cmp::Reverse<usize>, u8, std::cmp::Reverse<usize>, u64, u64);

/// A rule's host and type, without its origin.
type Predicate = (Option<String>, Option<MediaType>);

/// What a folder name says about its rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inferred {
    None,
    Rule {
        host: Option<String>,
        media: Option<MediaType>,
    },
    /// The name names more than one site or more than one type; the user has to choose.
    Ambiguous,
}

/// How a rule is set when creating or editing a folder.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase", tag = "kind")]
pub enum RuleChoice {
    /// Read the rule from the name.
    Auto,
    /// Explicit "No rule".
    None,
    /// Explicit rule; `site` may be a URL or a host.
    Set {
        #[serde(default)]
        site: Option<String>,
        #[serde(default, rename = "type")]
        media: Option<MediaType>,
    },
}

/// The folders a new stash starts with. Songs from YouTube go to Music, all other sound to Audio.
pub const STARTER: &[(&str, Option<&str>, Option<MediaType>)] = &[
    ("YouTube", Some("youtube.com"), None),
    ("Music", Some("youtube.com"), Some(MediaType::Audio)),
    ("Audio", None, Some(MediaType::Audio)),
    ("Instagram", Some("instagram.com"), None),
    ("X", Some("x.com"), None),
    ("TikTok", Some("tiktok.com"), None),
    ("Reddit", Some("reddit.com"), None),
];

const SITES: &[(&str, &str)] = &[
    ("youtube", "youtube.com"),
    ("yt", "youtube.com"),
    ("twitter", "x.com"),
    ("instagram", "instagram.com"),
    ("insta", "instagram.com"),
    ("tiktok", "tiktok.com"),
    ("reddit", "reddit.com"),
    ("vimeo", "vimeo.com"),
    ("soundcloud", "soundcloud.com"),
    ("twitch", "twitch.tv"),
    ("facebook", "facebook.com"),
    ("bandcamp", "bandcamp.com"),
    ("pinterest", "pinterest.com"),
    ("tumblr", "tumblr.com"),
    ("bilibili", "bilibili.com"),
    ("dailymotion", "dailymotion.com"),
    ("threads", "threads.net"),
    ("bluesky", "bsky.app"),
    ("imgur", "imgur.com"),
    ("audiomack", "audiomack.com"),
    ("mixcloud", "mixcloud.com"),
];

const TYPES: &[(&str, MediaType)] = &[
    ("video", MediaType::Video),
    ("videos", MediaType::Video),
    ("clips", MediaType::Video),
    ("movies", MediaType::Video),
    ("films", MediaType::Video),
    ("music", MediaType::Audio),
    ("audio", MediaType::Audio),
    ("songs", MediaType::Audio),
    ("podcast", MediaType::Audio),
    ("podcasts", MediaType::Audio),
    ("photo", MediaType::Photo),
    ("photos", MediaType::Photo),
    ("pictures", MediaType::Photo),
    ("pics", MediaType::Photo),
    ("images", MediaType::Photo),
    ("gif", MediaType::Gif),
    ("gifs", MediaType::Gif),
    ("playlist", MediaType::Playlist),
    ("playlists", MediaType::Playlist),
    ("captions", MediaType::Captions),
    ("caption", MediaType::Captions),
    ("subtitles", MediaType::Captions),
    ("subs", MediaType::Captions),
];

/// Canonical host of a URL or bare host: lowercase IDNA, no trailing dot, no leading `www`, `m` or
/// `mobile` labels, and the known short domains mapped to their sites (a more specific subdomain is kept).
pub fn canonical_host(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let with_scheme = if s.contains("://") {
        s.to_string()
    } else {
        format!("https://{s}")
    };
    let url = url::Url::parse(&with_scheme).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let host = match url.host()? {
        url::Host::Domain(d) => d.to_ascii_lowercase(),
        _ => return None,
    };
    let mut host = host.trim_end_matches('.').to_string();
    loop {
        let stripped = ["www.", "m.", "mobile."]
            .iter()
            .find_map(|p| host.strip_prefix(p).map(str::to_string));
        match stripped {
            Some(rest) if rest.contains('.') => host = rest,
            _ => break,
        }
    }
    for (from, to) in [
        ("youtu.be", "youtube.com"),
        ("twitter.com", "x.com"),
        ("instagr.am", "instagram.com"),
    ] {
        if host == from {
            host = to.to_string();
        } else if let Some(prefix) = host.strip_suffix(&format!(".{from}")) {
            host = format!("{prefix}.{to}");
        }
    }
    if host.is_empty() || !host.contains('.') || host.split('.').any(str::is_empty) {
        return None;
    }
    Some(host)
}

/// A host rule matches the same host or any subdomain of it, on a label boundary.
pub fn host_matches(rule: &str, host: &str) -> bool {
    host == rule || host.strip_suffix(rule).is_some_and(|p| p.ends_with('.'))
}

fn labels(h: &str) -> usize {
    h.split('.').count()
}

/// Read a rule from a folder name: whole words naming a site and/or a type.
pub fn infer(name: &str) -> Inferred {
    let words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let mut hosts = BTreeSet::new();
    let mut types = BTreeSet::new();
    for w in &words {
        if let Some((_, h)) = SITES.iter().find(|(n, _)| n == w) {
            hosts.insert(h.to_string());
        }
        if let Some((_, t)) = TYPES.iter().find(|(n, _)| n == w) {
            types.insert(*t);
        }
    }
    // "X" alone is the site; as one word among others it is too common to read as one.
    if words.len() == 1 && words[0] == "x" {
        hosts.insert("x.com".into());
    }
    if hosts.len() > 1 || types.len() > 1 {
        return Inferred::Ambiguous;
    }
    let host = hosts.into_iter().next();
    let media = types.into_iter().next();
    if host.is_none() && media.is_none() {
        Inferred::None
    } else {
        Inferred::Rule { host, media }
    }
}

impl Tree {
    pub fn load(dir: &Path) -> Result<Tree, String> {
        match std::fs::read(dir.join("vault.json")) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("vault.json is damaged: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Tree::default()),
            Err(e) => Err(format!("cannot read vault.json: {e}")),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let tmp = dir.join("vault.json.tmp");
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, body).map_err(|e| format!("cannot write vault.json: {e}"))?;
        std::fs::rename(&tmp, dir.join("vault.json"))
            .map_err(|e| format!("cannot write vault.json: {e}"))
    }

    pub fn get(&self, id: u64) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|f| f.id == id)
    }

    pub fn children(&self, parent: Option<u64>) -> impl Iterator<Item = &Folder> {
        self.folders.iter().filter(move |f| f.parent == parent)
    }

    pub fn depth(&self, id: u64) -> usize {
        let mut d = 0;
        let mut cur = self.get(id).and_then(|f| f.parent);
        while let Some(p) = cur {
            d += 1;
            cur = self.get(p).and_then(|f| f.parent);
            if d > self.folders.len() {
                break; // a cycle cannot be built through the editing API; stay finite on a damaged file
            }
        }
        d
    }

    /// Folder path below the base folder, `Media/Videos`.
    pub fn path(&self, id: u64) -> Option<String> {
        let mut names = Vec::new();
        let mut cur = Some(id);
        while let Some(c) = cur {
            let f = self.get(c)?;
            names.push(crate::jobs::sanitize(&f.name));
            cur = f.parent;
            if names.len() > self.folders.len() {
                return None;
            }
        }
        names.reverse();
        Some(names.join("/"))
    }

    fn descendants(&self, id: u64) -> Vec<u64> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            let p = out[i];
            out.extend(
                self.folders
                    .iter()
                    .filter(|f| f.parent == Some(p))
                    .map(|f| f.id),
            );
            i += 1;
        }
        out
    }

    /// The folder a download from `source_url` of type `media` goes to; `None` is the base folder.
    pub fn route(&self, source_url: &str, media: Option<MediaType>) -> Option<u64> {
        let host = canonical_host(source_url);
        self.route_host(host.as_deref(), media)
    }

    pub fn place(&self, source_url: &str, media: Option<MediaType>) -> Place {
        let id = self.route(source_url, media);
        Place {
            folder: id.and_then(|i| self.path(i)),
            id,
            rule: id.and_then(|i| self.get(i)?.rule.clone()),
        }
    }

    /// Every rule, in the order they win.
    pub fn rules(&self) -> Vec<RuleRow> {
        let mut rows: Vec<(Rank, RuleRow)> = self
            .folders
            .iter()
            .filter_map(|f| {
                let r = f.rule.as_ref()?;
                let never = self.never_wins(f.id, r.host.as_deref(), r.media);
                let row = RuleRow {
                    id: f.id,
                    folder: self.path(f.id)?,
                    host: r.host.clone(),
                    media: r.media,
                    origin: r.origin,
                    conflict: never.then(|| "Another rule always comes first".into()),
                };
                Some((self.rank(f, r), row))
            })
            .collect();
        rows.sort_by_key(|(rank, _)| *rank);
        rows.into_iter().map(|(_, row)| row).collect()
    }

    fn rank(&self, f: &Folder, r: &Rule) -> Rank {
        use std::cmp::Reverse;
        (Reverse(self.depth(f.id)), r.kind_rank(), Reverse(r.host.as_deref().map(labels).unwrap_or(0)), f.order, f.id)
    }

    pub fn route_host(&self, host: Option<&str>, media: Option<MediaType>) -> Option<u64> {
        self.folders
            .iter()
            .filter_map(|f| {
                f.rule
                    .as_ref()
                    .filter(|r| r.matches(host, media))
                    .map(|r| (f, r))
            })
            .min_by_key(|(f, r)| self.rank(f, r))
            .map(|(f, _)| f.id)
    }

    /// The folder holding an identical rule, other than `except`.
    fn duplicate_of(
        &self,
        host: Option<&str>,
        media: Option<MediaType>,
        except: Option<u64>,
    ) -> Option<&Folder> {
        self.folders.iter().find(|f| {
            Some(f.id) != except
                && f.rule
                    .as_ref()
                    .is_some_and(|r| r.predicate() == (host, media))
        })
    }

    fn resolve_choice(choice: &RuleChoice) -> Result<Option<Predicate>, String> {
        match choice {
            RuleChoice::Auto | RuleChoice::None => Ok(None),
            RuleChoice::Set { site, media } => {
                let host = match site.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    Some(s) => Some(
                        canonical_host(s).ok_or_else(|| format!("“{s}” is not a site address"))?,
                    ),
                    None => None,
                };
                if host.is_none() && media.is_none() {
                    return Err("Choose a site, a type, or No rule".into());
                }
                Ok(Some((host, *media)))
            }
        }
    }

    /// Apply a rule choice to folder `id`. An explicit rule identical to another folder's is refused
    /// with the other folder's name; an inferred duplicate leaves the folder unrouted and says why.
    fn apply_choice(&mut self, id: u64, choice: &RuleChoice) -> Result<(), String> {
        let name = self.get(id).ok_or("No such folder")?.name.clone();
        let (rule, no_rule, conflict) = match choice {
            RuleChoice::None => (None, true, None),
            RuleChoice::Set { .. } => {
                let (host, media) = Self::resolve_choice(choice)?.unwrap();
                if let Some(other) = self.duplicate_of(host.as_deref(), media, Some(id)) {
                    return Err(format!("“{}” already has this rule", other.name));
                }
                (
                    Some(Rule {
                        host,
                        media,
                        origin: Origin::Explicit,
                    }),
                    false,
                    None,
                )
            }
            RuleChoice::Auto => match infer(&name) {
                Inferred::Rule { host, media } => {
                    match self.duplicate_of(host.as_deref(), media, Some(id)) {
                        Some(other) => (
                            None,
                            false,
                            Some(format!("“{}” already has this rule", other.name)),
                        ),
                        None => (
                            Some(Rule {
                                host,
                                media,
                                origin: Origin::Inferred,
                            }),
                            false,
                            None,
                        ),
                    }
                }
                Inferred::Ambiguous => (
                    None,
                    false,
                    Some("The name fits more than one rule; choose one".into()),
                ),
                Inferred::None => (None, false, None),
            },
        };
        let f = self.get_mut(id).unwrap();
        f.rule = rule;
        f.no_rule = no_rule;
        f.conflict = conflict;
        Ok(())
    }

    fn check_name(
        &self,
        parent: Option<u64>,
        name: &str,
        except: Option<u64>,
    ) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("A folder needs a name".into());
        }
        if name.chars().count() > 120 {
            return Err("Keep the name under 120 characters".into());
        }
        let clean = crate::jobs::sanitize(name);
        if self.children(parent).any(|f| {
            Some(f.id) != except && crate::jobs::sanitize(&f.name).eq_ignore_ascii_case(&clean)
        }) {
            return Err(format!("There is already a folder called “{name}” here"));
        }
        Ok(name.to_string())
    }

    pub fn create(
        &mut self,
        parent: Option<u64>,
        name: &str,
        choice: &RuleChoice,
        colour: Option<String>,
    ) -> Result<u64, String> {
        if let Some(p) = parent {
            self.get(p).ok_or("No such parent folder")?;
        }
        let name = self.check_name(parent, name, None)?;
        // Validate an explicit rule before anything is added.
        if let RuleChoice::Set { .. } = choice {
            let (host, media) = Self::resolve_choice(choice)?.unwrap();
            if let Some(other) = self.duplicate_of(host.as_deref(), media, None) {
                return Err(format!("“{}” already has this rule", other.name));
            }
        }
        self.next_id += 1;
        let id = self.next_id;
        let order = self
            .folders
            .iter()
            .map(|f| f.order)
            .max()
            .map_or(1, |o| o + 1);
        self.folders.push(Folder {
            id,
            parent,
            name,
            order,
            rule: None,
            no_rule: false,
            conflict: None,
            colour,
        });
        self.apply_choice(id, choice)?;
        Ok(id)
    }

    /// Adds the [`STARTER`] folders that are missing, each with its rule. Whatever the person already
    /// has stays: a folder with the same name or the same rule is left alone. Returns how many were added.
    pub fn add_starter(&mut self) -> usize {
        let mut added = 0;
        for (i, (name, site, media)) in STARTER.iter().enumerate() {
            let rule = RuleChoice::Set { site: site.map(str::to_string), media: *media };
            added += usize::from(self.create(None, name, &rule, Some(format!("poster-{}", i % 6))).is_ok());
        }
        added
    }

    /// Rename: an inferred rule is read again from the new name, a rule set by hand (or "No rule") stays.
    pub fn rename(&mut self, id: u64, name: &str) -> Result<(), String> {
        let parent = self.get(id).ok_or("No such folder")?.parent;
        let name = self.check_name(parent, name, Some(id))?;
        let f = self.get_mut(id).unwrap();
        f.name = name;
        let keep = f.no_rule
            || f.rule
                .as_ref()
                .is_some_and(|r| r.origin == Origin::Explicit);
        if !keep {
            self.apply_choice(id, &RuleChoice::Auto)?;
        }
        Ok(())
    }

    pub fn set_rule(&mut self, id: u64, choice: &RuleChoice) -> Result<(), String> {
        self.get(id).ok_or("No such folder")?;
        self.apply_choice(id, choice)
    }

    /// "Take it from [folder]": clear the other folder's identical rule and install it here, as one change.
    /// The other folder will not infer it again.
    pub fn take_rule(&mut self, id: u64, choice: &RuleChoice) -> Result<(), String> {
        let (host, media) = match choice {
            RuleChoice::Set { .. } => Self::resolve_choice(choice)?.unwrap(),
            _ => match infer(&self.get(id).ok_or("No such folder")?.name) {
                Inferred::Rule { host, media } => (host, media),
                _ => return Err("This folder's name gives no rule to take".into()),
            },
        };
        if let Some(other) = self
            .duplicate_of(host.as_deref(), media, Some(id))
            .map(|f| f.id)
        {
            let o = self.get_mut(other).unwrap();
            o.rule = None;
            o.no_rule = true;
        }
        let f = self.get_mut(id).ok_or("No such folder")?;
        f.rule = Some(Rule {
            host,
            media,
            origin: Origin::Explicit,
        });
        f.no_rule = false;
        f.conflict = None;
        Ok(())
    }

    pub fn set_colour(&mut self, id: u64, colour: Option<String>) -> Result<(), String> {
        self.get_mut(id).ok_or("No such folder")?.colour = colour;
        Ok(())
    }

    pub fn move_folder(&mut self, id: u64, parent: Option<u64>) -> Result<(), String> {
        let name = self.get(id).ok_or("No such folder")?.name.clone();
        if let Some(p) = parent {
            self.get(p).ok_or("No such destination folder")?;
            if self.descendants(id).contains(&p) {
                return Err("A folder can't go inside itself".into());
            }
        }
        self.check_name(parent, &name, Some(id))?;
        self.get_mut(id).unwrap().parent = parent;
        Ok(())
    }

    /// Remove folder `id`. With `keep_contents` its subfolders move to its parent; otherwise they go
    /// too. Returns the removed folders, so a client can offer Undo with [`Tree::restore`].
    pub fn remove(&mut self, id: u64, keep_contents: bool) -> Result<Vec<Folder>, String> {
        let parent = self.get(id).ok_or("No such folder")?.parent;
        let gone: Vec<u64> = if keep_contents {
            vec![id]
        } else {
            self.descendants(id)
        };
        let mut moved = Vec::new();
        if keep_contents {
            let kids: Vec<(u64, String)> = self
                .children(Some(id))
                .map(|f| (f.id, f.name.clone()))
                .collect();
            for (_, name) in &kids {
                if self.children(parent).any(|f| {
                    f.id != id
                        && crate::jobs::sanitize(&f.name)
                            .eq_ignore_ascii_case(&crate::jobs::sanitize(name))
                }) {
                    return Err(format!(
                        "“{name}” would clash with a folder of the same name"
                    ));
                }
            }
            for (kid, _) in kids {
                self.get_mut(kid).unwrap().parent = parent;
                moved.push(kid);
            }
        }
        let removed: Vec<Folder> = self
            .folders
            .iter()
            .filter(|f| gone.contains(&f.id))
            .cloned()
            .collect();
        self.folders.retain(|f| !gone.contains(&f.id));
        self.removed = (removed.clone(), moved);
        Ok(removed)
    }

    /// Undo the last [`Tree::remove`], once: the folders come back, and the subfolders that moved up go
    /// back in, unless they were moved again since. On an error the tree may be half changed; drop it.
    pub fn restore_last(&mut self) -> Result<(), String> {
        let (back, moved) = std::mem::take(&mut self.removed);
        let inside = |f: &Folder| back.iter().any(|b| f.parent == Some(b.id));
        let top = back.iter().find(|f| !inside(f)).ok_or("There is no removed folder to bring back")?.clone();
        if let Some(p) = top.parent {
            self.get(p).ok_or("The folder it was in is gone too")?;
        }
        for kid in moved {
            if let Some(k) = self.get_mut(kid).filter(|k| k.parent == top.parent) {
                k.parent = Some(top.id);
            }
        }
        self.check_name(top.parent, &top.name, None)?;
        self.restore(back);
        Ok(())
    }

    /// Put back folders returned by [`Tree::remove`]; rules that would now duplicate another are dropped.
    /// Subfolders that `remove(.., true)` moved up stay where they are; move them back with `move_folder`.
    pub fn restore(&mut self, mut folders: Vec<Folder>) {
        for f in &mut folders {
            if let Some(r) = &f.rule
                && self
                    .duplicate_of(r.host.as_deref(), r.media, None)
                    .is_some()
            {
                f.rule = None;
            }
        }
        self.folders.extend(folders);
        self.folders.sort_by_key(|f| f.order);
    }

    /// Whether a candidate rule for folder `id` would never win anywhere (another folder always
    /// outranks it). Clients warn with "Keep anyway".
    pub fn never_wins(&self, id: u64, host: Option<&str>, media: Option<MediaType>) -> bool {
        let mut trial = self.clone();
        let Some(f) = trial.get_mut(id) else {
            return false;
        };
        f.rule = Some(Rule {
            host: host.map(str::to_string),
            media,
            origin: Origin::Explicit,
        });
        // Partition by every relevant host (this rule's and any other rule's host below it) plus an
        // unmatched remainder, and by every type plus unknown.
        let mut hosts: Vec<Option<String>> = vec![None, Some("unmatched.invalid".into())];
        if let Some(h) = host {
            hosts.push(Some(h.to_string()));
            for other in self
                .folders
                .iter()
                .filter_map(|f| f.rule.as_ref()?.host.clone())
            {
                if host_matches(h, &other) {
                    hosts.push(Some(other));
                }
            }
        } else {
            hosts.extend(
                self.folders
                    .iter()
                    .filter_map(|f| f.rule.as_ref()?.host.clone())
                    .map(Some),
            );
        }
        let types: Vec<Option<MediaType>> = std::iter::once(None)
            .chain(MediaType::ALL.into_iter().map(Some))
            .collect();
        let candidate = trial.get(id).unwrap().rule.clone().unwrap();
        let mut reachable = false;
        for h in &hosts {
            for t in &types {
                if candidate.matches(h.as_deref(), *t) {
                    reachable = true;
                    if trial.route_host(h.as_deref(), *t) == Some(id) {
                        return false;
                    }
                }
            }
        }
        reachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MediaType::*;

    fn set(site: Option<&str>, media: Option<MediaType>) -> RuleChoice {
        RuleChoice::Set {
            site: site.map(str::to_string),
            media,
        }
    }

    fn name_of(t: &Tree, id: Option<u64>) -> String {
        id.map(|i| t.get(i).unwrap().name.clone())
            .unwrap_or_else(|| "Root".into())
    }

    #[test]
    fn the_starter_folders_sort_and_leave_what_is_there() {
        let mut t = Tree::default();
        assert_eq!(t.add_starter(), STARTER.len());
        let to = |t: &Tree, url: &str, m| t.place(url, Some(m)).folder;
        assert_eq!(to(&t, "https://youtu.be/a", MediaType::Video).as_deref(), Some("YouTube"));
        assert_eq!(to(&t, "https://music.youtube.com/watch?v=a", MediaType::Audio).as_deref(), Some("Music"));
        assert_eq!(to(&t, "https://soundcloud.com/a/b", MediaType::Audio).as_deref(), Some("Audio"));
        assert_eq!(to(&t, "https://twitter.com/a/status/1", MediaType::Photo).as_deref(), Some("X"));
        assert_eq!(to(&t, "https://vimeo.com/1", MediaType::Video), None);
        assert_eq!(t.add_starter(), 0, "twice changes nothing");
        let mut mine = Tree::default();
        mine.create(None, "music", &RuleChoice::None, None).unwrap();
        mine.create(None, "Clips", &RuleChoice::Set { site: Some("youtube.com".into()), media: None }, None).unwrap();
        assert_eq!(mine.add_starter(), STARTER.len() - 2);
        assert_eq!(to(&mine, "https://youtu.be/a", MediaType::Video).as_deref(), Some("Clips"));
    }

    #[test]
    fn rules_are_listed_in_the_order_they_win() {
        let mut t = Tree::default();
        t.create(None, "Videos", &set(None, Some(Video)), None).unwrap();
        let yt = t.create(None, "YouTube", &set(Some("youtube.com"), None), None).unwrap();
        t.create(None, "Clips", &set(Some("youtube.com"), Some(Video)), None).unwrap();
        t.create(Some(yt), "Songs", &set(Some("youtube.com"), Some(Audio)), None).unwrap();
        t.create(None, "Plain", &RuleChoice::None, None).unwrap();
        let rows = t.rules();
        assert_eq!(rows[0].folder, "YouTube/Songs", "the deepest folder first");
        assert_eq!(rows.len(), 4);
        // The first row that matches is where the download goes.
        for (url, media) in [("https://youtu.be/x", Video), ("https://youtu.be/x", Audio), ("https://youtu.be/x", Photo), ("https://vimeo.com/1", Video)] {
            let host = canonical_host(url);
            let first = rows.iter().find(|r| Rule { host: r.host.clone(), media: r.media, origin: r.origin }.matches(host.as_deref(), Some(media)));
            let place = t.place(url, Some(media));
            assert_eq!(first.map(|r| (Some(r.id), Some(r.folder.clone()))), Some((place.id, place.folder)), "{url} {media:?}");
        }
        assert_eq!(t.place("https://vimeo.com/1", Some(Audio)), Place::default());
        assert_eq!(serde_json::to_value(&rows[0]).unwrap(), serde_json::json!({"id": 4, "folder": "YouTube/Songs", "host": "youtube.com", "type": "audio", "origin": "explicit"}));
    }

    #[test]
    fn canonical_hosts() {
        assert_eq!(
            canonical_host("https://www.youtube.com/watch?v=x").as_deref(),
            Some("youtube.com")
        );
        assert_eq!(
            canonical_host("https://youtu.be/abc").as_deref(),
            Some("youtube.com")
        );
        assert_eq!(
            canonical_host("https://music.youtube.com/").as_deref(),
            Some("music.youtube.com")
        );
        assert_eq!(
            canonical_host("https://mobile.twitter.com/a/status/1").as_deref(),
            Some("x.com")
        );
        assert_eq!(
            canonical_host("instagr.am").as_deref(),
            Some("instagram.com")
        );
        assert_eq!(
            canonical_host("https://M.YouTube.com./x").as_deref(),
            Some("youtube.com")
        );
        assert_eq!(
            canonical_host("https://api.twitter.com").as_deref(),
            Some("api.x.com")
        );
        assert_eq!(
            canonical_host("https://notyoutu.be").as_deref(),
            Some("notyoutu.be")
        );
        assert_eq!(
            canonical_host("https://bücher.example").as_deref(),
            Some("xn--bcher-kva.example")
        );
        assert_eq!(canonical_host("ftp://youtube.com"), None);
        assert_eq!(canonical_host("not a url"), None);
        assert_eq!(canonical_host("http://127.0.0.1/"), None);
        assert!(host_matches("youtube.com", "music.youtube.com"));
        assert!(!host_matches("youtube.com", "notyoutube.com"));
        assert!(!host_matches("youtube.com", "youtube.com.example.org"));
    }

    #[test]
    fn inference() {
        assert_eq!(
            infer("YouTube"),
            Inferred::Rule {
                host: Some("youtube.com".into()),
                media: None
            }
        );
        assert_eq!(
            infer("YouTube Music"),
            Inferred::Rule {
                host: Some("youtube.com".into()),
                media: Some(Audio)
            }
        );
        assert_eq!(
            infer("Music"),
            Inferred::Rule {
                host: None,
                media: Some(Audio)
            }
        );
        assert_eq!(
            infer("Podcasts"),
            Inferred::Rule {
                host: None,
                media: Some(Audio)
            }
        );
        assert_eq!(
            infer("X"),
            Inferred::Rule {
                host: Some("x.com".into()),
                media: None
            }
        );
        assert_eq!(infer("Plan X"), Inferred::None);
        assert_eq!(infer("Musical"), Inferred::None);
        assert_eq!(infer("YouTube and TikTok"), Inferred::Ambiguous);
        assert_eq!(infer("Music videos"), Inferred::Ambiguous);
        assert_eq!(infer("Trips"), Inferred::None);
    }

    /// The routing table in docs/RULES.md, one tree per case.
    #[test]
    fn rules_md_examples() {
        let mut cases = 0;
        let mut check =
            |build: &dyn Fn(&mut Tree), host: &str, media: Option<MediaType>, want: &str| {
                let mut t = Tree::default();
                build(&mut t);
                let url = if host == "unknown" {
                    String::new()
                } else {
                    format!("https://{host}/x")
                };
                let got = name_of(&t, t.route(&url, media));
                assert_eq!(got, want, "{host} {media:?}");
                cases += 1;
            };
        let yt = |t: &mut Tree| {
            t.create(None, "YouTube", &set(Some("youtube.com"), None), None)
                .unwrap();
        };
        check(&yt, "www.youtube.com", Some(Video), "YouTube");
        check(&yt, "youtu.be", Some(Video), "YouTube");
        check(
            &|t| {
                let y = t
                    .create(None, "YouTube", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(Some(y), "Podcasts", &set(None, Some(Audio)), None)
                    .unwrap();
            },
            "music.youtube.com",
            Some(Audio),
            "Podcasts",
        );
        check(&yt, "notyoutube.com", Some(Video), "Root");
        check(&yt, "youtube.com.example.org", Some(Video), "Root");
        check(
            &|t| {
                t.create(None, "X", &set(Some("x.com"), None), None)
                    .unwrap();
            },
            "mobile.twitter.com",
            Some(Video),
            "X",
        );
        check(
            &|t| {
                t.create(None, "Instagram", &set(Some("instagram.com"), None), None)
                    .unwrap();
            },
            "instagr.am",
            Some(Photo),
            "Instagram",
        );
        let music = |t: &mut Tree| {
            t.create(None, "Music", &set(None, Some(Audio)), None)
                .unwrap();
        };
        check(&music, "unknown", Some(Audio), "Music");
        check(&music, "unknown", None, "Root");
        check(
            &|t| {
                t.create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(None, "Music", &set(None, Some(Audio)), None)
                    .unwrap();
            },
            "youtube.com",
            Some(Audio),
            "YT",
        );
        check(
            &|t| {
                t.create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(
                    None,
                    "YT Music",
                    &set(Some("youtube.com"), Some(Audio)),
                    None,
                )
                .unwrap();
            },
            "youtube.com",
            Some(Audio),
            "YT Music",
        );
        check(
            &|t| {
                t.create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(
                    None,
                    "Music Site",
                    &set(Some("music.youtube.com"), None),
                    None,
                )
                .unwrap();
            },
            "music.youtube.com",
            Some(Video),
            "Music Site",
        );
        check(
            &|t| {
                t.create(None, "YT", &set(Some("youtube.com"), Some(Video)), None)
                    .unwrap();
                let m = t.create(None, "Media", &RuleChoice::Auto, None).unwrap();
                t.create(Some(m), "Videos", &set(None, Some(Video)), None)
                    .unwrap();
            },
            "youtube.com",
            Some(Video),
            "Videos",
        );
        check(
            &|t| {
                t.create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(
                    None,
                    "Captions",
                    &set(Some("youtube.com"), Some(Captions)),
                    None,
                )
                .unwrap();
            },
            "youtube.com",
            Some(Captions),
            "Captions",
        );
        check(
            &|t| {
                t.create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(
                    None,
                    "Lists",
                    &set(Some("youtube.com"), Some(Playlist)),
                    None,
                )
                .unwrap();
            },
            "youtube.com",
            Some(Playlist),
            "Lists",
        );
        check(
            &|t| {
                let y = t
                    .create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.rename(y, "Favorites").unwrap();
            },
            "youtube.com",
            Some(Audio),
            "Favorites",
        );
        check(
            &|t| {
                let y = t
                    .create(None, "YT", &set(Some("youtube.com"), None), None)
                    .unwrap();
                t.create(None, "Media", &set(None, Some(Video)), None)
                    .unwrap();
                t.set_rule(y, &RuleChoice::None).unwrap();
            },
            "youtube.com",
            Some(Video),
            "Media",
        );
        assert_eq!(cases, 17);
    }

    #[test]
    fn rename_recomputes_inferred_and_keeps_explicit() {
        let mut t = Tree::default();
        let a = t.create(None, "YouTube", &RuleChoice::Auto, None).unwrap();
        assert_eq!(
            t.get(a).unwrap().rule.as_ref().unwrap().origin,
            Origin::Inferred
        );
        t.rename(a, "Music").unwrap();
        let r = t.get(a).unwrap().rule.clone().unwrap();
        assert_eq!((r.host, r.media), (None, Some(Audio)));
        t.rename(a, "Trips").unwrap();
        assert!(t.get(a).unwrap().rule.is_none());
        let b = t.create(None, "Clips", &RuleChoice::None, None).unwrap();
        t.rename(b, "Videos").unwrap();
        assert!(
            t.get(b).unwrap().rule.is_none(),
            "No rule suppresses inference"
        );
    }

    #[test]
    fn duplicates() {
        let mut t = Tree::default();
        let a = t.create(None, "YouTube", &RuleChoice::Auto, None).unwrap();
        // Inferred duplicate: created, left unrouted, with the reason.
        let b = t.create(None, "YT", &RuleChoice::Auto, None).unwrap();
        assert!(t.get(b).unwrap().rule.is_none());
        assert!(
            t.get(b)
                .unwrap()
                .conflict
                .as_deref()
                .unwrap()
                .contains("YouTube")
        );
        // Explicit duplicate is refused, at any depth.
        let err = t
            .create(Some(a), "Mine", &set(Some("youtu.be"), None), None)
            .unwrap_err();
        assert!(err.contains("YouTube"));
        // Take it.
        t.take_rule(b, &RuleChoice::Auto).unwrap();
        assert!(t.get(a).unwrap().rule.is_none() && t.get(a).unwrap().no_rule);
        assert_eq!(t.route("https://youtu.be/x", Some(Video)), Some(b));
        t.rename(a, "YouTube clips").unwrap();
        assert!(
            t.get(a).unwrap().rule.is_none(),
            "cleared transferred rule is not inferred again"
        );
    }

    #[test]
    fn moves_and_removal() {
        let mut t = Tree::default();
        let a = t.create(None, "Media", &RuleChoice::Auto, None).unwrap();
        let b = t
            .create(Some(a), "Videos", &RuleChoice::Auto, None)
            .unwrap();
        let c = t.create(Some(b), "Old", &RuleChoice::Auto, None).unwrap();
        assert!(
            t.move_folder(a, Some(c))
                .unwrap_err()
                .contains("inside itself")
        );
        assert_eq!(t.path(c).as_deref(), Some("Media/Videos/Old"));
        t.create(None, "Videos", &RuleChoice::None, None).unwrap();
        assert!(
            t.move_folder(b, None).is_err(),
            "name clash at the destination"
        );
        let removed = t.remove(a, true).unwrap_err();
        assert!(removed.contains("Videos"));
        let removed = t.remove(b, true).unwrap();
        assert_eq!(removed.len(), 1);
        assert_eq!(t.get(c).unwrap().parent, Some(a));
        let mut undo = t.clone();
        undo.restore_last().unwrap();
        assert_eq!(undo.path(c).as_deref(), Some("Media/Videos/Old"), "what moved up goes back in");
        let removed = t.remove(a, false).unwrap();
        assert_eq!(removed.len(), 2);
        let before = t.folders.len();
        let mut undo = t.clone();
        t.restore(removed);
        undo.restore_last().unwrap();
        assert_eq!(undo.folders, t.folders);
        assert!(undo.restore_last().is_err(), "only once");
        assert_eq!(t.folders.len(), before + 2);
    }

    #[test]
    fn shadowed_rules() {
        let mut t = Tree::default();
        let m = t.create(None, "Media", &RuleChoice::None, None).unwrap();
        t.create(
            Some(m),
            "Clips",
            &set(Some("youtube.com"), Some(Video)),
            None,
        )
        .unwrap();
        let yt = t.create(None, "YT", &RuleChoice::None, None).unwrap();
        assert!(
            !t.never_wins(yt, Some("youtube.com"), None),
            "wins for audio"
        );
        assert!(
            t.never_wins(yt, Some("youtube.com"), Some(Video)),
            "the deeper folder always wins"
        );
    }

    #[test]
    fn save_and_load() {
        let dir = std::env::temp_dir().join(format!("stash-rules-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut t = Tree::default();
        t.create(
            None,
            "YouTube Music",
            &RuleChoice::Auto,
            Some("poster-2".into()),
        )
        .unwrap();
        t.save(&dir).unwrap();
        assert_eq!(Tree::load(&dir).unwrap(), t);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
