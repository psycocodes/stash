#!/usr/bin/env python3
"""bench.py OUT.jsonl RUNS CASE[,CASE...] [TOOLS]

Benchmark of this engine against yt-dlp (development oracle) on fixed links.
Env: OURS (our binary), OURS_SHA, YTDLP_DIR, YTDLP_VERSION, BASE (baseline binary for tool
"base"), BENCH_TMP (scratch directory).

Runs each case with each tool, alternating tools, RUNS times. Every run gets fresh output and
state directories. Records wall, CPU (children, incl. ffmpeg), peak child RSS, output bytes.
TOOLS: comma list of ours, base, ytdlp, ytdlp4, ytdlp8 (yt-dlp -N 4/8), ours_probe, ytdlp_probe
(extraction only: --probe vs -J --flat-playlist). Default: ours,ytdlp,ytdlp4.
"""
import json, os, resource, shutil, subprocess, sys, tempfile, time

HOME = os.path.expanduser("~")
HERE = os.path.dirname(os.path.abspath(__file__))
OURS = os.environ.get("OURS", os.path.join(HERE, "..", "target", "release", "download"))
# yt-dlp is a development-only oracle here, never a runtime dependency of the app.
YTDLP_DIR = os.environ.get("YTDLP_DIR", f"{HOME}/.cache/download-dev/yt-dlp")
YTDLP = ["python3", "-I", "-c", f"import sys; sys.path.insert(0,{YTDLP_DIR!r}); from yt_dlp import main; main()", "--ignore-config"]
SCRATCH = os.environ.get("BENCH_TMP", tempfile.gettempdir())

# name: (url, our extra words, yt-dlp format args)
CASES = {
    # yt-dlp is pinned to the exact formats our engine chose (read from its job store).
    "youtube720": ("https://www.youtube.com/watch?v=dQw4w9WgXcQ", "720p", ["-f", "398+140"]),
    "ytplaylist": ("https://www.youtube.com/playlist?list=PLBCF2DAC6FFB574DE", "", []),
    "dailymotion": ("https://www.dailymotion.com/video/x5kesuj", "480p", ["-f", "hls-480"]),
    "reddit": ("https://www.reddit.com/r/videos/comments/1cl9h0u/", "", []),
    "niconico": ("https://www.nicovideo.jp/watch/sm9", "", ["-f", "video-h264-360p-lowest-1+audio-aac-128kbps"]),
    "odysee": ("https://odysee.com/@Mantega:1/First-day-LBRY:1", "", []),
    "bilibili": ("https://www.bilibili.com/video/BV1bK411W797?p=2", "", ["-f", "30066+30280"]),
    "twitchclip": ("https://www.twitch.tv/rossbroadcast/clip/ConfidentBraveHumanChefFrank", "", ["-f", "720"]),
    "archive": ("https://archive.org/download/BigBuckBunny_124/Content/big_buck_bunny_720p_surround.mp4", "", []),
    "instagram": ("https://www.instagram.com/reel/Chunk8-jurw/", "", ["-f", "dash-841320813455671v"]),
    "kickclip": ("https://kick.com/spreen/clips/clip_01J8RGZRKHXHXXKJEHGRM932A5", "", []),
}


META = {"ours": os.environ.get("OURS_SHA", "?"), "ytdlp": os.environ.get("YTDLP_VERSION", "?")}


def run(cmd):
    """Wall time, CPU of the process tree (wait4 includes reaped descendants such as ffmpeg),
    and peak RSS of the tool's own process (VmHWM polled from /proc; excludes ffmpeg)."""
    err = tempfile.TemporaryFile()
    t = time.monotonic()
    p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=err)
    hwm = 0
    while True:
        try:
            for line in open(f"/proc/{p.pid}/status"):
                if line.startswith("VmHWM:"):
                    hwm = max(hwm, int(line.split()[1]))
        except OSError:
            pass
        pid, status, ru = os.wait4(p.pid, os.WNOHANG)
        if pid:
            break
        time.sleep(0.05)
    wall = time.monotonic() - t
    err.seek(0)
    return os.waitstatus_to_exitcode(status), wall, ru.ru_utime + ru.ru_stime, round(hwm / 1024, 1), err.read().decode(errors="replace")[-400:]


def main():
    out, runs, names = sys.argv[1], int(sys.argv[2]), sys.argv[3].split(",")
    tools = sys.argv[4].split(",") if len(sys.argv) > 4 else ["ours", "ytdlp", "ytdlp4"]
    for r in range(runs):
        for name in names:
            url, words, fmt = CASES[name]
            order = tools if r % 2 == 0 else list(reversed(tools))
            for tool in order:
                tmp = tempfile.mkdtemp(prefix=f"bench-{name}-{tool}-", dir=SCRATCH)
                o = os.path.join(tmp, "out")
                os.makedirs(o)
                if tool in ("ours", "base"):
                    cmd = ["nice", "-n", "5", OURS if tool == "ours" else os.environ["BASE"], "--data", os.path.join(tmp, "data"), "--out", o, f"{url} {words} no subtitles".strip()]
                elif tool == "ours_probe":
                    cmd = ["nice", "-n", "5", OURS, "--data", os.path.join(tmp, "data"), "--out", o, "--probe", url]
                elif tool == "ytdlp_probe":
                    cmd = ["nice", "-n", "5", *YTDLP, "-J", "--flat-playlist", "--no-warnings", url]
                else:
                    cmd = ["nice", "-n", "5", *YTDLP, "--no-progress", "-q", "--no-warnings", "-o", os.path.join(o, "%(id)s.%(ext)s"), *fmt]
                    if tool in ("ytdlp4", "ytdlp8"):
                        cmd += ["-N", tool[-1]]
                    cmd.append(url)
                rc, wall, cpu, rss, err = run(cmd)
                files = [os.path.join(dp, f) for dp, _, fs in os.walk(o) for f in fs]
                size = sum(os.path.getsize(f) for f in files)
                video = ""
                if files:
                    main_file = max(files, key=os.path.getsize)
                    pr = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=codec_name,height", "-of", "csv=p=0", main_file], capture_output=True, text=True)
                    video = pr.stdout.strip()
                rec = {**META, "case": name, "tool": tool, "run": r, "rc": rc, "wall": round(wall, 2), "cpu": round(cpu, 2), "rss_mb": rss, "files": len(files), "bytes": size, "video": video, "err": "" if rc == 0 else err.strip()[-200:]}
                print(json.dumps(rec, ensure_ascii=False), flush=True)
                with open(out, "a") as fh:
                    fh.write(json.dumps(rec, ensure_ascii=False) + "\n")
                shutil.rmtree(tmp, ignore_errors=True)


main()
