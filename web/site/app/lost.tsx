"use client";

// The arrow of the 404 page, left hanging on its thread. It sways a little, and swings when you pull it and let go.
import { useEffect, useRef } from "react";
import { ARROW } from "./mark";
import { press } from "./press";
import { load } from "./runtime";
import { spark } from "./spark";
import { target } from "./target";

const LONG = 250;

export function Lost() {
  const svg = useRef<SVGSVGElement>(null);
  useEffect(() => {
    const el = svg.current!, [line, arrow] = el.children, root = document.documentElement, off = new AbortController(), { signal } = off;
    const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    let a = reduced ? 0 : 0.3, v = 0, held = false, last = 0, raf = 0;
    const draw = (now: number) => {
      const dt = Math.min(0.03, (now - last) / 1000);
      last = now;
      if (!held && !reduced) (v += (-14 * a - 0.9 * v + 0.35 * Math.sin(now / 900)) * dt), (a += v * dt);
      const x = Math.sin(a) * LONG, y = Math.cos(a) * LONG, slack = held ? 0 : v * 9;
      line.setAttribute("d", `M0 -40Q${x / 2 - slack} ${y / 2} ${x} ${y}`);
      arrow.setAttribute("transform", `translate(${x} ${y}) rotate(${(-a * 180) / Math.PI})`);
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    arrow.addEventListener("pointerdown", (e) => {
      held = true;
      root.classList.add("pull");
      e.preventDefault();
    }, { signal });
    addEventListener("pointermove", (e) => {
      if (!held) return;
      const r = el.getBoundingClientRect(), to = Math.max(-1.1, Math.min(1.1, Math.atan2(e.clientX - r.left, Math.max(40, e.clientY - r.top))));
      window.SND?.pull(Math.abs(to), Math.abs(to - a) * LONG);
      a = to;
    }, { signal });
    const drop = () => {
      if (!held) return;
      held = false;
      v = 0;
      root.classList.remove("pull");
      window.SND?.pluck(LONG * 2, Math.abs(a) * 90, a * 0.6);
    };
    addEventListener("pointerup", drop, { signal });
    addEventListener("pointercancel", drop, { signal });
    addEventListener("pointerdown", () => window.SND?.wake(), { signal });
    if (!reduced) spark(document), target(document);
    press(document);
    load("page").then(() => window.SND && (window.SND.live = 0), console.error); // no tunnel here, so it stays silent
    return () => (off.abort(), cancelAnimationFrame(raf));
  }, []);
  return (
    <svg className="hang" ref={svg} aria-hidden="true">
      <path />
      <g>{ARROW.map(([x, y]) => <rect key={`${x}-${y}`} x={x * 13 - 32.5} y={y * 13} width="13" height="13" />)}</g>
    </svg>
  );
}
