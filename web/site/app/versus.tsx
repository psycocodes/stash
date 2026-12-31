"use client";

// Four results as pairs of bars, then every site we timed.
import { useEffect, useRef, useState } from "react";
import { RUNS, YOUTUBE } from "./facts";

const show = (n: number, unit: string) => (unit === "MB" ? n : n.toFixed(1));

const MEASURES = [
  ["Memory", "MB", "Peak memory."],
  ["Processor", "s", "Processor time used."],
  ["Time", "s", "Time to save the file. On Odysee yt-dlp was quicker."],
] as const;
function Sites() {
  const [m, setM] = useState(0), [, unit, about] = MEASURES[m];
  const rows = RUNS.map(([site, ...pairs]) => [site, pairs[m]] as const), max = Math.max(...rows.flatMap(([, p]) => p));
  return (
    <details className="cell sites">
      <summary>All eight sites</summary>
      <div className="which">
        <p>{about} <b>stash</b> against yt-dlp.</p>
        <div role="group" aria-label="Measure">
          {MEASURES.map(([name], i) => <button type="button" key={name} aria-pressed={i === m} onClick={() => setM(i)}>{name}</button>)}
        </div>
      </div>
      <ul>
        {rows.map(([site, [ours, theirs]]) => (
          <li key={site}>
            <h3>{site}</h3>
            <div aria-hidden="true">
              <u style={{ left: `${(Math.min(ours, theirs) / max) * 100}%`, width: `${(Math.abs(ours - theirs) / max) * 100}%` }} />
              <i style={{ left: `${(theirs / max) * 100}%` }} />
              <i className="us" style={{ left: `${(ours / max) * 100}%` }} />
            </div>
            <span><b>{show(ours, unit)}</b> / {show(theirs, unit)} {unit}</span>
          </li>
        ))}
      </ul>
      <p className="how">
        Same video and quality from both. Middle result of repeated runs on one Linux computer and one 3.3 MB/s line, 16 December
        2026, against yt-dlp 2026.12.12 at its better setting. Memory leaves out ffmpeg. Phones are not measured yet, and yt-dlp
        covers far more sites.
      </p>
    </details>
  );
}

// one result. Once its bars are properly in view they grow from the ground, their numbers count up with them, and the result follows
function Result({ row: [, less, what, unit, pair], n }: { row: (typeof YOUTUBE)[number]; n: number }) {
  const box = useRef<HTMLDivElement>(null), [k, setK] = useState(1), most = Math.max(...pair);
  useEffect(() => {
    const at = box.current!;
    if (at.getBoundingClientRect().top < innerHeight || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    setK(0);
    let raf = 0;
    const eye = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) return;
      eye.disconnect();
      const from = performance.now() + n * 110;
      raf = requestAnimationFrame(function grow(now) {
        const t = Math.min(1, Math.max(0, (now - from) / 1200));
        setK(1 - (1 - t) ** 4);
        if (t < 1) raf = requestAnimationFrame(grow);
      });
    }, { threshold: 0.7 });
    eye.observe(at.firstElementChild!);
    return () => (eye.disconnect(), cancelAnimationFrame(raf));
  }, [n]);
  return (
    <div ref={box} className={k < 0.9 ? "low" : undefined}>
      <div className="pair">
        {pair.map((v, i) => <i key={i} style={{ height: `${(v / most) * k * 100}%` }}><u>{show(k < 1 && unit === "MB" ? Math.round(v * k) : v * k, unit)} {unit}</u></i>)}
      </div>
      <div className="less"><strong>{less.replace("×", "")}<em>×</em></strong><h3>{what}</h3></div>
    </div>
  );
}

export function Versus() {
  return (
    <>
      <div className="tall">{YOUTUBE.map((row, n) => <Result key={row[0]} row={row} n={n} />)}</div>
      <Sites />
    </>
  );
}
