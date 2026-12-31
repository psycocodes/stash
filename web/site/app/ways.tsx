"use client";

// Every device's line runs into the stash mark and one sentence says how.
// Pointing at a device shows it at once; otherwise it moves on by itself.
import { useRef, useState, type ReactNode } from "react";
import { WAYS } from "./facts";
import { GLYPHS } from "./glyphs";
import { useTick } from "./tick";

const line = (i: number) => `M${50 + i * 100} 0C${50 + i * 100} 62 300 38 300 100`;

export function Ways({ children }: { children: ReactNode }) {
  const box = useRef<HTMLDivElement>(null), [open, setOpen] = useState(0), [picked, setPicked] = useState(false);
  const pick = (i: number) => (setPicked(true), setOpen(i));
  useTick(box, 4200, () => picked || setOpen((o) => (o + 1) % WAYS.length), open);
  return (
    <div className="ways" ref={box} onPointerLeave={() => setPicked(false)}>
      <div className="from" role="group" aria-label="Device">
        {WAYS.map((w, i) => (
          <button type="button" key={w.id} aria-label={w.name} aria-pressed={i === open} onClick={() => pick(i)} onPointerMove={(e) => e.pointerType === "mouse" && i !== open && pick(i)}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS[w.id]} /></svg>
          </button>
        ))}
      </div>
      <div className="lines" aria-hidden="true">
        <svg viewBox="0 0 600 100" preserveAspectRatio="none">{WAYS.map((w, i) => <path key={w.id} d={line(i)} />)}</svg>
        <svg className="lit" key={open} viewBox="0 0 600 100" preserveAspectRatio="none"><path d={line(open)} /></svg>
      </div>
      <div className="into" aria-hidden="true">{children}</div>
      {/* *stars* mark the words in red */}
      <p key={open}>{WAYS[open].say.split("*").map((w, n) => (n % 2 ? <em key={n}>{w}</em> : w))}</p>
    </div>
  );
}
