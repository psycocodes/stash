# Vault folder rules

Status: proposed implementation specification for the approved routing behavior. See [Android design decisions](DESIGN.md).

## Model

- A folder has a stable ID, parent ID, display name and immutable creation order. The root represents the selected base directory and has no rule.
- A rule has a canonical host, a media type, or both. Types are video, audio, photo, GIF, playlist and captions. Store its origin as inferred or explicit. Explicitly choosing No rule suppresses inference until the user changes that choice.
- Route using the submitted source URL and the logical download type. A playlist's produced files and a download's attached captions follow their owning job. A standalone caption download can match a captions rule.

## Starter folders

A new Vault starts with these folders at the end of first run. An empty Rules page offers them too. Any that share a name or a
rule with a folder that is already there are skipped, so adding them twice changes nothing.

| Folder | Rule |
| --- | --- |
| YouTube | from youtube.com |
| Music | audio from youtube.com |
| Audio | audio |
| Instagram | from instagram.com |
| X | from x.com |
| TikTok | from tiktok.com |
| Reddit | from reddit.com |

## Normalization and inference

Parse HTTP(S) URLs using a URL parser. Use the lowercase IDNA host, strip a trailing DNS dot and strip leading www, m or mobile labels. Canonicalize youtu.be to youtube.com, twitter.com to x.com and instagr.am to instagram.com using exact or label-boundary suffix matches. Preserve a specific subdomain when replacing a suffix. Reject malformed explicit site rules. A job with an unknown host can still match a type rule.

Match a host by equality or a dot-delimited subdomain suffix. Infer from a vocabulary of recognized site names and whole type words, such as YouTube, Music and Podcasts. YouTube Music infers youtube.com plus audio. Ambiguous names require a manual choice. Renaming recomputes inferred rules and preserves explicit choices. If an inferred rule duplicates an existing one, leave the folder unrouted and explain the conflict.

## Routing

1. Find rules whose specified host and type both match.
2. Rank matching folders by descending tree depth, then rule kind (host and type, host, type), then matched host label count.
3. Break remaining ties by oldest creation order, then stable folder ID.
4. If nothing matches, save to the base folder. An explicit destination selected for the current download overrides routing.

Resolve against the current folder tree when assigning a destination and persist the destination for retries. Revalidate access before writing. If the base folder grant was lost, offer to reconnect it or use Downloads/Stash for this download. Keep the job recoverable until the user chooses.

## Editing and conflicts

Evaluate edits against the resulting tree, including descendants of moved folders. Reject moves into the source folder or its descendants. Block identical canonical predicates regardless of depth. “Take it from [folder]” clears the other rule and installs the new one as one change. “Change mine” returns to editing. Clearing a transferred inferred rule suppresses reinference.

For each intersecting predicate, describe the winner in the overlapping region. Warn with “Keep anyway” if the new rule has no winning region. To detect complete coverage, partition the candidate by relevant host suffixes plus an unmatched remainder, and by all supported types plus unknown. Compare precedence in every reachable partition. Use the same matching and ranking logic as routing.

New rules apply to future downloads. “Also move N matching items” previews existing items that would now route to this folder. Move only after confirmation, preserve originals on failure, and report any partial move. Manual organization is otherwise preserved.

Folder deletion offers “Remove folder and keep its contents” (move files and subfolders to the parent) or “Delete folder and everything inside.” Show Undo and retain enough state to restore the tree, rules and files until the undo window ends. Recheck conflicts and name collisions before promotion or restoration. Once the rule is removed, future downloads use the next matching rule or the root.

## Routing examples

Each case has its own tree. A slash denotes nesting. Rules appear in parentheses.

| Source | Type | Folders and rules | Expected |
| --- | --- | --- | --- |
| www.youtube.com | video | YouTube (youtube.com) | YouTube |
| youtu.be | video | YouTube (youtube.com) | YouTube |
| music.youtube.com | audio | YouTube (youtube.com) / Podcasts (audio) | Podcasts |
| notyoutube.com | video | YouTube (youtube.com) | Root |
| youtube.com.example.org | video | YouTube (youtube.com) | Root |
| mobile.twitter.com | video | X (x.com) | X |
| instagr.am | photo | Instagram (instagram.com) | Instagram |
| unknown | audio | Music (audio) | Music |
| unknown | unknown | Music (audio) | Root |
| youtube.com | audio | YT (youtube.com), Music (audio) | YT |
| youtube.com | audio | YT (youtube.com), YT Music (youtube.com + audio) | YT Music |
| music.youtube.com | video | YT (youtube.com), Music Site (music.youtube.com) | Music Site |
| youtube.com | video | YT (youtube.com + video), Media / Videos (video) | Videos |
| youtube.com | captions | YT (youtube.com), Captions (youtube.com + captions) | Captions |
| youtube.com | playlist | YT (youtube.com), Lists (youtube.com + playlist) | Lists |
| youtube.com | audio | Explicit YT rule, folder renamed to Favorites | Favorites |
| youtube.com | video | YT rule deleted, Media (video) | Media |
