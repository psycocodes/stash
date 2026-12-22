//! Saving a part of a video (`Options::part`): the shared checks, the clock of a downloaded file, and
//! subtitles cut to match. `hls::MediaPlaylist::keep` picks the segments; the platform finaliser cuts.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const OF_LIVE: &str = "A part cannot be taken from a live stream; choose when the recording stops instead";

/// Whether a part from `start` lies in something `length` seconds long.
pub fn check_start(start: f64, length: f64) -> Result<(), String> {
    if start < length {
        return Ok(());
    }
    let s = length as u64;
    let clock = if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) };
    Err(format!("The part begins after the end: this is only {clock} long"))
}

/// Where the audio file of a part begins on the whole video's clock. `video` and `audio` are the files with
/// the start their playlists give, which can be rounded. Both files carry the stream's own clock, so the
/// distance between their first timestamps is exact and is used unless the two clocks are unrelated.
pub fn audio_start(video: (&Path, f64), audio: (&Path, f64)) -> f64 {
    let own = first_time(video.0, true).zip(first_time(audio.0, false)).map(|(v, a)| video.1 + a - v);
    own.filter(|t| (t - audio.1).abs() < 2.0).unwrap_or(audio.1)
}

/// The first timestamp, in seconds, of a file joined from HLS or DASH segments: MPEG-TS, fragmented MP4, or
/// bare AAC with the ID3 tag HLS puts before it.
pub fn first_time(path: &Path, video: bool) -> Option<f64> {
    let mut head = Vec::new();
    std::fs::File::open(path).ok()?.take(1 << 20).read_to_end(&mut head).ok()?;
    const ID3: &[u8] = b"com.apple.streaming.transportStreamTimestamp\0";
    if head.starts_with(b"ID3") {
        let at = head.windows(ID3.len()).position(|w| w == ID3)? + ID3.len();
        return Some(be(head.get(at..at + 8)?) as f64 / 90_000.0);
    }
    if head.first() == Some(&0x47) { ts_time(&head, video) } else { mp4_time(&head) }
}

fn be(b: &[u8]) -> u64 {
    b.iter().fold(0, |n, &x| n << 8 | u64::from(x))
}

/// The first presentation time of a video or audio packet stream.
fn ts_time(b: &[u8], video: bool) -> Option<f64> {
    b.chunks_exact(188).filter(|p| p[0] == 0x47 && p[1] & 0x40 != 0 && p[3] & 0x10 != 0).find_map(|p| {
        let at = if p[3] & 0x20 != 0 { 5 + p[4] as usize } else { 4 };
        let pes = p.get(at..).filter(|b| b.len() >= 14 && b[..3] == [0, 0, 1] && b[7] & 0x80 != 0)?;
        let wanted = if video { (0xe0..=0xef).contains(&pes[3]) } else { matches!(pes[3], 0xbd | 0xc0..=0xdf) };
        let t = &pes[9..14];
        let pts = u64::from(t[0] >> 1 & 7) << 30 | u64::from(t[1]) << 22 | u64::from(t[2] >> 1) << 15 | u64::from(t[3]) << 7 | u64::from(t[4] >> 1);
        wanted.then_some(pts as f64 / 90_000.0)
    })
}

/// The boxes in `b`: their type and body. One that runs past the end is given as far as it goes.
fn boxes(mut b: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let (mut size, mut head) = (be(b.get(..4)?) as usize, 8);
        let kind = b.get(4..8)?;
        if size == 1 {
            (size, head) = (usize::try_from(be(b.get(8..16)?)).ok()?, 16);
        }
        let end = if size == 0 { b.len() } else { size.min(b.len()) };
        let body = b.get(head..end)?;
        b = &b[end..];
        Some((kind, body))
    })
}

fn inside<'a>(b: &'a [u8], path: &[&[u8; 4]]) -> Option<&'a [u8]> {
    path.iter().try_fold(b, |b, want| boxes(b).find(|(k, _)| k == want).map(|(_, body)| body))
}

/// The first sample's presentation time in the first fragment, for a file with one track.
fn mp4_time(b: &[u8]) -> Option<f64> {
    let trak = inside(b, &[b"moov", b"trak"])?;
    let mdhd = inside(trak, &[b"mdia", b"mdhd"])?;
    let scale = be(if *mdhd.first()? == 1 { mdhd.get(20..24)? } else { mdhd.get(12..16)? });
    // Where the edit list says playback begins: it takes back the delay that reordered frames need.
    let skip = inside(trak, &[b"edts", b"elst"]).and_then(|e| {
        let v = if *e.first()? == 1 { be(e.get(16..24)?) as i64 } else { be(e.get(12..16)?) as i32 as i64 };
        (be(e.get(4..8)?) == 1).then_some(v.max(0))
    });
    let traf = inside(b, &[b"moof", b"traf"])?;
    let tfdt = inside(traf, &[b"tfdt"])?;
    let decode = be(if *tfdt.first()? == 1 { tfdt.get(4..12)? } else { tfdt.get(4..8)? });
    let delay = inside(traf, &[b"trun"]).and_then(|t| {
        let flags = be(t.get(1..4)?);
        // Optional fields before the first sample's composition offset.
        let at = 8 + 4 * [0x1, 0x4, 0x100, 0x200, 0x400].iter().filter(|&&f| flags & f != 0).count();
        (flags & 0x800 != 0).then(|| t.get(at..at + 4).map(|v| be(v) as i32 as i64)).flatten()
    });
    (scale > 0).then(|| (decode as i64 + delay.unwrap_or(0) - skip.unwrap_or(0)) as f64 / scale as f64)
}

/// Whether [`cut_subtitle`] understands files with this extension.
pub fn can_cut_subtitle(ext: &str) -> bool {
    matches!(ext, "vtt" | "srt")
}

/// The cues of a WebVTT or SubRip file shown between `from` and `to`, counted from `from`. `None` when there are none.
pub fn cut_subtitle(text: &str, from: f64, to: Option<f64>) -> Option<String> {
    static TIME: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"<((?:\d+:)?\d\d:\d\d\.\d{3})>").unwrap());
    let ms = |t: f64| (t * 1000.0).round() as i64;
    let (from, to) = (ms(from), to.map_or(i64::MAX, ms));
    let time = |s: &str| crate::hls::vtt_time(&s.replace(',', "."));
    let (mut out, mut block, mut cues) = (String::new(), Vec::<&str>::new(), 0);
    // A trailing "" ends the last block.
    for line in text.trim_start_matches('\u{feff}').lines().chain(std::iter::once("")) {
        if !line.trim().is_empty() {
            block.push(line.trim_end());
            continue;
        }
        let timing = block.iter().position(|l| l.contains("-->"));
        let keep = timing.is_none_or(|at| {
            let (a, rest) = block[at].split_once("-->").unwrap_or_default();
            let b = rest.split_whitespace().next().unwrap_or("");
            time(a).zip(time(b)).is_some_and(|(a, b)| b > from && a < to)
        });
        if keep && !block.is_empty() {
            for (i, l) in block.iter().enumerate() {
                match timing {
                    Some(at) if i == at => out.push_str(&crate::hls::move_cue(l, -from, to.saturating_sub(from))),
                    // Word by word times inside a cue (YouTube's automatic captions).
                    Some(at) if i > at => out.push_str(&TIME.replace_all(l, |c: &regex::Captures| {
                        format!("<{}>", crate::hls::cue_time(time(&c[1]).unwrap_or(from) - from))
                    })),
                    _ => out.push_str(l),
                }
                out.push('\n');
            }
            out.push('\n');
            cues += timing.is_some() as u32;
        }
        block.clear();
    }
    (cues > 0).then_some(out)
}

/// [`cut_subtitle`] on a file, into a new one beside it: finalising can run again after a crash, and must find
/// the whole one. `None` when nothing is said in the part.
pub fn cut_subtitle_file(path: &Path, from: f64, to: Option<f64>) -> Result<Option<PathBuf>, String> {
    let bad = |e: std::io::Error| format!("cannot cut the subtitles {}: {e}", path.display());
    let text = String::from_utf8_lossy(&std::fs::read(path).map_err(bad)?).into_owned();
    let Some(cut) = cut_subtitle(&text, from, to) else { return Ok(None) };
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    std::fs::write(&part, cut).map_err(bad)?;
    Ok(Some(part.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtitles_are_cut_and_moved() {
        let vtt = "\u{feff}WEBVTT\r\nKind: captions\r\n\r\nSTYLE\n::cue { color: red }\n\n00:01.000 --> 00:04.000\nbefore\n\nid 7\n00:00:08.500 --> 00:00:11.000 align:start\nacross <00:00:10.500><c>the</c> start\n\n00:00:15.000 --> 00:00:25.000\nacross the end\n\n00:00:20.000 --> 00:00:21.000\nafter\n";
        assert_eq!(
            cut_subtitle(vtt, 10.0, Some(20.0)).unwrap(),
            "WEBVTT\nKind: captions\n\nSTYLE\n::cue { color: red }\n\nid 7\n00:00:00.000 --> 00:00:01.000 align:start\nacross <00:00:00.500><c>the</c> start\n\n00:00:05.000 --> 00:00:10.000\nacross the end\n\n"
        );
        let srt = "1\n00:00:01,000 --> 00:00:02,000\none\n\n2\n01:00:03,250 --> 01:00:04,000\ntwo\n";
        assert_eq!(cut_subtitle(srt, 3600.0, None).unwrap(), "2\n00:00:03,250 --> 00:00:04,000\ntwo\n\n");
        assert_eq!(cut_subtitle(srt, 10.0, Some(20.0)), None, "nothing is said in the part");
    }

    fn atom(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        [&(body.len() as u32 + 8).to_be_bytes(), &kind[..], body].concat()
    }

    fn write(name: &str, b: &[u8]) -> PathBuf {
        let p = std::env::temp_dir().join(format!("dl-clock-{}-{name}", std::process::id()));
        std::fs::write(&p, b).unwrap();
        p
    }

    fn ts(id: u8, pts: u64) -> Vec<u8> {
        let mut p = vec![0x47, 0x41, 0, 0x30, 1, 0]; // an adaptation field of one byte first
        p.extend([0, 0, 1, id, 0, 0, 0x80, 0x80, 5]);
        p.extend([0x21 | (pts >> 29 & 0xe) as u8, (pts >> 22) as u8, (pts >> 14) as u8 | 1, (pts >> 7) as u8, (pts << 1) as u8 | 1]);
        p.resize(188, 0xff);
        p
    }

    #[test]
    fn a_files_own_clock_keeps_sound_and_picture_together() {
        let u = |n: u32| n.to_be_bytes();
        let elst = [u(0), u(1), u(0), u(2000), u(0x10000)].concat();
        let mdhd = [u(0), u(0), u(0), u(1000), u(0), u(0)].concat();
        let trak = atom(b"trak", &[atom(b"edts", &atom(b"elst", &elst)), atom(b"mdia", &atom(b"mdhd", &mdhd))].concat());
        let tfdt = [&u(1 << 24)[..], &600_500u64.to_be_bytes()].concat();
        // trun: a data offset, then per sample a duration and a composition offset.
        let trun = [u(0x901), u(1), u(0), u(40), u(2000)].concat();
        let moof = atom(b"moof", &[atom(b"mfhd", &[0; 8]), atom(b"traf", &[atom(b"tfhd", &[0; 8]), atom(b"tfdt", &tfdt), atom(b"trun", &trun)].concat())].concat());
        let video = write("v.mp4", &[atom(b"ftyp", b"iso5"), atom(b"moov", &trak), moof, atom(b"mdat", &[0; 9])].concat());
        assert_eq!(first_time(&video, true), Some(600.5));

        let pts = (1 << 33) - 90_000; // every bit group in use
        let muxed = write("m.ts", &[ts(0xc0, 45_000), ts(0xe0, pts)].concat());
        assert_eq!((first_time(&muxed, false), first_time(&muxed, true)), (Some(0.5), Some(pts as f64 / 90_000.0)));

        let audio = write("a.ts", &ts(0xc0, 598 * 90_000));
        let aac = write("a.aac", &[&b"ID3\x04\0\0\0\0\0\x3fPRIV\0\0\0\x35\0\0com.apple.streaming.transportStreamTimestamp\0"[..], &(599u64 * 90_000).to_be_bytes(), &[0xff, 0xf1]].concat());
        // The playlists say 100 and 98: the files say the sound begins 2.5 s (then 1.5 s) before the picture.
        assert_eq!(audio_start((&video, 100.0), (&audio, 98.0)), 97.5);
        assert_eq!(audio_start((&video, 100.0), (&aac, 98.0)), 98.5);
        assert_eq!(audio_start((&video, 100.0), (&muxed, 98.0)), 98.0, "unrelated clocks: the playlists decide");
        for p in [video, muxed, audio, aac] {
            std::fs::remove_file(p).unwrap();
        }
    }

    #[test]
    fn a_part_must_begin_before_the_end() {
        assert_eq!(check_start(59.9, 60.0), Ok(()));
        assert_eq!(check_start(200.0, 200.0).unwrap_err(), "The part begins after the end: this is only 3:20 long");
        assert!(check_start(9999.0, 3723.0).unwrap_err().contains("1:02:03"));
    }
}
