#!/usr/bin/env python3
"""summarize.py RESULTS.jsonl > tables.md

Markdown tables from bench.py results:
  1. transfer on parity pairs (same codec and height, bytes within 5%), median (min-max) wall;
  2. non-parity download pairs, kept out of the speed claims;
  3. extraction latency and memory (--probe vs yt-dlp -J; no ffmpeg in these runs);
  4. coverage: successful runs per tool. Failed runs never enter a median.
"""
import json, statistics, sys
from collections import defaultdict

DL = ["ours", "ytdlp", "ytdlp4", "ytdlp8"]
LABEL = {"ours": "ours", "ytdlp": "yt-dlp", "ytdlp4": "yt-dlp -N 4", "ytdlp8": "yt-dlp -N 8"}

rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
by = defaultdict(list)
for r in rows:
    by[(r["case"], r["tool"])].append(r)
cases = list(dict.fromkeys(r["case"] for r in rows))


def ok(case, tool):
    return [r for r in by[(case, tool)] if r["rc"] == 0]


def med(xs):
    return statistics.median(xs) if xs else None


def spread(rs, key="wall"):
    xs = [r[key] for r in rs]
    return f"{med(xs):.1f} ({min(xs):.1f}–{max(xs):.1f})" if xs else "—"


def parity(a, b):
    """Same video stream (codec, height), output count when recorded, and bytes within 5%."""
    if not a or not b:
        return False
    # Older rounds lack file counts. A partial playlist must not enter a speed comparison.
    if len({r.get("files") for r in a + b}) != 1 or any(r["bytes"] <= 0 for r in a + b):
        return False
    va, vb = {r["video"] for r in a}, {r["video"] for r in b}
    ba, bb = med([r["bytes"] for r in a]), med([r["bytes"] for r in b])
    return va == vb and len(va) == 1 and abs(ba - bb) <= 0.05 * max(ba, bb)


out = []
out.append("### Download time on matched output (seconds, median (min–max))\n")
out.append("| case | output | ours | yt-dlp | yt-dlp -N 4 | yt-dlp -N 8 | fastest yt-dlp ÷ ours | ours MB/s | CPU s ours / yt-dlp |")
out.append("|---|---|---|---|---|---|---|---|---|")
nonparity = []
for c in cases:
    o = ok(c, "ours")
    if not o or not any(by[(c, t)] for t in DL[1:]):
        continue
    cells, best = [], None
    for t in DL[1:]:
        y = ok(c, t)
        if not by[(c, t)]:
            cells.append("")
            continue
        if not y:
            cells.append("fails")
            continue
        if not parity(o, y):
            nonparity.append((c, t, o, y))
            cells.append("≠ output")
            continue
        cells.append(spread(y))
        m = med([r["wall"] for r in y])
        best = m if best is None else min(best, m)
    if best is None:
        continue  # Report unmatched runs only under coverage or different outputs.
    om = med([r["wall"] for r in o])
    mb = med([r["bytes"] for r in o]) / 1e6
    y1 = ok(c, "ytdlp")
    cpu = f"{med([r['cpu'] for r in o]):.1f} / {med([r['cpu'] for r in y1]):.1f}" if parity(o, y1) else f"{med([r['cpu'] for r in o]):.1f} / —"
    ratio = f"**{best / om:.2f}×**"
    out.append(f"| {c} | {mb:.1f} MB, {o[0]['video'] or 'audio'} | {spread(o)} | {' | '.join(cells)} | {ratio} | {mb / om:.2f} | {cpu} |")

if nonparity:
    out.append("\n### Download pairs with different output (excluded from speed claims)\n")
    out.append("| case | tool | ours bytes, video | yt-dlp bytes, video |")
    out.append("|---|---|---|---|")
    for c, t, o, y in nonparity:
        out.append(f"| {c} | {LABEL[t]} | {med([r['bytes'] for r in o]):.0f}, {o[0]['video']} | {med([r['bytes'] for r in y]):.0f}, {y[0]['video']} |")

out.append("\n### Extraction only: time to metadata and formats (no download, no ffmpeg)\n")
out.append("| case | ours --probe s | yt-dlp -J s | yt-dlp ÷ ours | ours peak RSS MiB | yt-dlp peak RSS MiB | CPU s ours / yt-dlp |")
out.append("|---|---|---|---|---|---|---|")
for c in cases:
    o, y = ok(c, "ours_probe"), ok(c, "ytdlp_probe")
    if not by[(c, "ours_probe")]:
        continue
    if not o or not y:
        out.append(f"| {c} | {spread(o)} | {spread(y) if y else 'fails'} | — | {med([r['rss_mb'] for r in o]) or '—'} | — | — |")
        continue
    ratio = med([r["wall"] for r in y]) / med([r["wall"] for r in o])
    out.append(f"| {c} | {spread(o)} | {spread(y)} | **{ratio:.1f}×** | {med([r['rss_mb'] for r in o]):.0f} | {med([r['rss_mb'] for r in y]):.0f} | {med([r['cpu'] for r in o]):.2f} / {med([r['cpu'] for r in y]):.2f} |")

out.append("\n### Coverage from this network (successful runs / runs)\n")
tools = ["ours", "ytdlp", "ours_probe", "ytdlp_probe"]
out.append("| case | " + " | ".join(LABEL.get(t, t.replace("_", " ")) for t in tools) + " | yt-dlp error |")
out.append("|---|" + "---|" * len(tools) + "---|")
for c in cases:
    cells = []
    for t in tools:
        rs = by[(c, t)]
        cells.append(f"{len(ok(c, t))}/{len(rs)}" if rs else "")
    errs = [r["err"] for t in ("ytdlp", "ytdlp_probe") for r in by[(c, t)] if r["rc"] != 0]
    err = errs[0].replace("|", "/").replace("\n", " ")[-120:] if errs else ""
    out.append(f"| {c} | " + " | ".join(cells) + f" | {err} |")

print("\n".join(out))
