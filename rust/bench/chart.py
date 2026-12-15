#!/usr/bin/env python3
"""chart.py RESULTS.jsonl OUT.html: bar charts of bench.py results (median per case and tool).

Download panel: only pairs with matched output (same rule as summarize.py); yt-dlp failures are
labelled, never plotted. Extraction panel: --probe vs yt-dlp -J. Includes a table view.
"""
import html, json, statistics, sys
from collections import defaultdict

rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
by = defaultdict(list)
for r in rows:
    by[(r["case"], r["tool"])].append(r)
cases = list(dict.fromkeys(r["case"] for r in rows))
NAMES = {"youtube720": "YouTube 720p", "dailymotion": "Dailymotion 480p", "niconico": "Niconico (AES HLS)", "kickclip": "Kick clip 1080p",
         "reddit": "Reddit", "bilibili": "Bilibili 720p", "twitchclip": "Twitch clip", "odysee": "Odysee 94 MB", "archive": "archive.org 62 MB",
         "instagram": "Instagram reel", "ytplaylist": "YouTube playlist"}


def ok(c, t):
    return [r for r in by[(c, t)] if r["rc"] == 0]


def med(rs, k="wall"):
    return statistics.median(r[k] for r in rs)


def parity(a, b):
    va, vb = {r["video"] for r in a}, {r["video"] for r in b}
    ba, bb = med(a, "bytes"), med(b, "bytes")
    return va == vb and len(va) == 1 and abs(ba - bb) <= 0.05 * max(ba, bb)


dl, probe, table = [], [], []
for c in cases:
    o = ok(c, "ours")
    if o and by[(c, "ytdlp")]:
        y = ok(c, "ytdlp")
        fast = [(t, ok(c, t)) for t in ("ytdlp4", "ytdlp8") if ok(c, t) and parity(o, ok(c, t))]
        best = min(fast, key=lambda x: med(x[1])) if fast else None
        if not y:
            dl.append((c, med(o), None, None, "yt-dlp fails here"))
        elif parity(o, y):
            dl.append((c, med(o), med(y), med(best[1]) if best else None, f"{med(o, 'bytes') / 1e6:.0f} MB"))
        table.append((NAMES.get(c, c), "download", med(o), med(y) if y else None, med(best[1]) if best else None))
    po, py = ok(c, "ours_probe"), ok(c, "ytdlp_probe")
    if po:
        probe.append((c, med(po), med(py) if py else None))
        table.append((NAMES.get(c, c), "extract only", med(po), med(py) if py else None, None))

W, LABEL_W, BAR_H, GAP, GROUP_GAP = 760, 170, 14, 2, 14


def panel(title, groups, series):
    """groups: [(case, [values or None...], note)]; series: [(name, css var)]"""
    if not any(v for _, vs, _ in groups for v in vs):
        return f"<h2>{title}</h2><p>No results yet.</p>"
    vmax = max(v for _, vs, _ in groups for v in vs if v) * 1.12
    plot_w = W - LABEL_W - 70
    y, parts = 8, []
    for case, vs, note in groups:
        n = len(series)
        gh = n * BAR_H + (n - 1) * GAP
        parts.append(f'<text x="{LABEL_W - 10}" y="{y + gh / 2 + 4}" text-anchor="end" class="lab">{html.escape(NAMES.get(case, case))}</text>')
        for i, ((name, var), v) in enumerate(zip(series, vs)):
            by_ = y + i * (BAR_H + GAP)
            if v is None:
                if i == 1 and note:
                    parts.append(f'<text x="{LABEL_W + 4}" y="{by_ + BAR_H - 3}" class="note">{html.escape(note)}</text>')
                continue
            w = max(2, v / vmax * plot_w)
            tip = html.escape(f"{NAMES.get(case, case)} · {name}: {v:.1f} s")
            parts.append(f'<path d="M{LABEL_W},{by_} h{w - 4} a4,4 0 0 1 4,4 v{BAR_H - 8} a4,4 0 0 1 -4,4 h{-(w - 4)} z" fill="var({var})" data-tip="{tip}"/>')
            parts.append(f'<text x="{LABEL_W + w + 6}" y="{by_ + BAR_H - 3}" class="val">{v:.1f} s</text>')
        y += gh + GROUP_GAP
    legend = "".join(f'<span><i style="background:var({v})"></i>{html.escape(n)}</span>' for n, v in series)
    return f'<h2>{title}</h2><div class="legend">{legend}</div><svg viewBox="0 0 {W} {y}" width="100%" role="img" aria-label="{html.escape(title)}"><line x1="{LABEL_W}" x2="{LABEL_W}" y1="0" y2="{y - 6}" class="axis"/>{"".join(parts)}</svg>'


p1 = panel("Download to a finished file, same output (median of 3 runs, seconds; lower is faster)",
           [(c, [o, y, b], n) for c, o, y, b, n in dl],
           [("this engine", "--s1"), ("yt-dlp (default)", "--s2"), ("yt-dlp -N 4/8 (fastest)", "--s3")])
p2 = panel("Extraction only: metadata and formats, no download (median of 5 runs, seconds)",
           [(c, [o, y], "" if y else "yt-dlp fails here") for c, o, y in probe],
           [("this engine --probe", "--s1"), ("yt-dlp -J", "--s2")])
rows_html = "".join(f"<tr><td>{html.escape(c)}</td><td>{k}</td><td>{o:.1f}</td><td>{'' if y is None else f'{y:.1f}'}</td><td>{'' if b is None else f'{b:.1f}'}</td></tr>" for c, k, o, y, b in table)

page = f"""<!DOCTYPE html><html><head><meta charset="utf-8"><title>Engine vs yt-dlp</title><style>
.viz-root{{color-scheme:light;--surface-1:#fff;--text-primary:#191919;--text-secondary:#666;--grid:#d9d9d9;--s1:#257de0;--s2:#f47230;--s3:#00b894}}
@media (prefers-color-scheme:dark){{:root:where(:not([data-theme="light"])) .viz-root{{color-scheme:dark;--surface-1:#191919;--text-primary:#efefef;--text-secondary:#9c9c9c;--grid:#3a3a3a;--s1:#338ced;--s2:#e76624;--s3:#00a888}}}}
:root[data-theme="dark"] .viz-root{{color-scheme:dark;--surface-1:#191919;--text-primary:#efefef;--text-secondary:#9c9c9c;--grid:#3a3a3a;--s1:#338ced;--s2:#e76624;--s3:#00a888}}
body{{margin:0}} .viz-root{{color:var(--text-primary);font:14px/1.4 system-ui,sans-serif;padding:4px 0;max-width:820px}}
h1{{font-size:18px;margin:0 0 4px}} h2{{font-size:14px;font-weight:600;margin:22px 0 6px}} p{{color:var(--text-secondary);margin:0 0 6px}}
.legend{{display:flex;gap:16px;color:var(--text-secondary);font-size:12px;margin-bottom:6px}} .legend i{{display:inline-block;width:10px;height:10px;border-radius:2px;margin-right:6px;vertical-align:-1px}}
.lab{{fill:var(--text-primary);font-size:12px}} .val,.note{{fill:var(--text-secondary);font-size:11px}} .note{{font-style:italic}} .axis{{stroke:var(--grid)}}
path[data-tip]{{cursor:default}} path[data-tip]:hover{{opacity:.8}}
#tip{{position:fixed;pointer-events:none;background:var(--text-primary);color:var(--surface-1);font-size:12px;padding:4px 8px;border-radius:4px;display:none}}
table{{border-collapse:collapse;font-size:12px;margin-top:8px}} td,th{{padding:3px 10px;border-bottom:1px solid var(--grid);text-align:right}} td:first-child,th:first-child,td:nth-child(2),th:nth-child(2){{text-align:left}}
</style></head><body><div class="viz-root">
<h1>Rust engine vs yt-dlp {rows[0].get('ytdlp', '')}</h1>
<p>Engine {rows[0].get('ours', '')}, one machine on a ~3.3 MB/s line, 2026-12-15. yt-dlp pinned to the same formats; download pairs shown only when the output files match (codec, height, size within 5%).</p>
{p1}{p2}
<details><summary>Table view (seconds, medians)</summary><table><tr><th>case</th><th>measure</th><th>engine</th><th>yt-dlp</th><th>yt-dlp -N fastest</th></tr>{rows_html}</table></details>
<div id="tip"></div></div>
<script>const t=document.getElementById('tip');document.querySelectorAll('[data-tip]').forEach(e=>{{e.addEventListener('mousemove',v=>{{t.textContent=e.dataset.tip;t.style.display='block';t.style.left=v.clientX+12+'px';t.style.top=v.clientY+12+'px'}});e.addEventListener('mouseleave',()=>t.style.display='none')}});</script>
</body></html>"""
open(sys.argv[2], "w").write(page)
