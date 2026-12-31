"use client";

// Everything on the page that moves. The HTML is server rendered; this wires it up and fetches the engines.
import { useEffect, useState, type CSSProperties } from "react";
import { Files, get, Steps } from "./builds";
import engines from "./engines.json";
import { BUILDS } from "./facts";
import { GLYPHS } from "./glyphs";
import { press } from "./press";
import { spark } from "./spark";
import { target } from "./target";

type Device = { build: string; label: string };
type Hero = { stash?: 1; ready?: boolean; night: boolean; down?: boolean; dim?: number; to?: number; pause?: boolean };

declare global {
  interface Window {
    STASH: { device(): Device; ctaLabel(): string };
    SND?: { muted: boolean; live: number; st: Hero; wake(): void; on(): boolean; set(on: boolean): void; changed?(): void; spark(): void; press(kind: "go" | "open" | "shut"): void; pull(tension: number, speed: number): void; pluck(length: number, force: number, pan?: number, at?: number): void; bars(): number[] | null };
    stashCovered?: boolean;
    stashStarted?: boolean;
    __sy?: number;
    __theme?(dim: 0 | 5): void;
  }
}

const loaded = new Map<string, Promise<void>>();
export function load(name: "page" | "thread") {
  const src = engines[name][0];
  let p = loaded.get(src);
  if (!p) {
    p = new Promise<void>((ok, fail) => {
      const s = document.createElement("script");
      s.src = src;
      s.type = "module";
      s.onload = () => ok();
      s.onerror = () => {
        loaded.delete(src);
        s.remove();
        fail(new Error(`could not load ${src}`));
      };
      document.body.append(s);
    });
    loaded.set(src, p);
  }
  return p;
}

export function Runtime() {
  useEffect(() => {
    // The engines draw straight onto this document and cannot be torn down, so start them once.
    if (window.stashStarted) return;
    window.stashStarted = true;

    const $ = <T extends Element = HTMLElement>(q: string) => document.querySelector(q) as unknown as T;
    const bar = $("#bar"), sec = $("#hero"), fly = $<HTMLIFrameElement>("#fly"), snd = $<HTMLButtonElement>("#snd");
    const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    let hero: Hero = { night: true };
    let paused: boolean | null = null;

    // the thread sets up once the flight is drawing, so it never holds it up; scrolling early starts it at once
    let started = false;
    const thread = () => {
      if (started) return;
      started = true;
      load("page")
        .then(() => load("thread"))
        .catch((e) => {
          started = false;
          console.error(e);
        });
    };
    setTimeout(thread, 6000); // in case the flight never reports

    // the flight stays put for a moment; then the thread lifts the arrow out and the tunnel scrolls away
    const scroll = () => {
      const pin = sec.offsetHeight - innerHeight, p = (scrollY - pin) / innerHeight, gone = p >= 0.6;
      const out = Math.min(1, Math.max(0, p / 0.55));
      fly.style.setProperty("--out", String(out));
      fly.style.visibility = gone ? "hidden" : "";
      if (fly.contentWindow) fly.contentWindow.__sy = scrollY; // it speeds up as you scroll
      if (window.SND) window.SND.live = Math.min(1, Math.max(0, 1 - p / 0.55));
      // while the flight covers the screen, the thread underneath has nothing to show and rests
      window.stashCovered = scrollY <= pin * 0.8;
      if (paused !== gone) {
        paused = gone;
        fly.contentWindow?.postMessage({ pause: gone }, location.origin);
      }
      bar.classList.toggle("solid", p > 0.45 || (hero.dim ?? 0) > 0 || (hero.to ?? 0) > 0);
      bar.classList.toggle("paper", p < 0.1 && !hero.night);
    };
    addEventListener("message", (e: MessageEvent<Hero>) => {
      if (e.source !== fly.contentWindow || !e.data?.stash) return;
      if (e.data.ready) sec.classList.add("ready"), thread();
      const was = hero;
      hero = e.data;
      if (window.SND) window.SND.st = hero;
      if (hero.down) window.SND?.wake();
      // the tunnel rests in Dark mode (0) or Light mode (5), and the page follows; the sites in between change nothing
      if (hero.dim === 0 || hero.dim === 5) document.documentElement.classList.toggle("light", hero.dim === 5);
      // it reports twenty times a second; only these change the bar
      if (hero.night !== was.night || hero.dim !== was.dim || hero.to !== was.to) scroll();
    });
    // the page starts in the system's theme (layout.tsx) and follows it when it changes
    matchMedia("(prefers-color-scheme: light)").addEventListener("change", ({ matches }) => {
      document.documentElement.classList.toggle("light", matches);
      fly.contentWindow?.__theme?.(matches ? 5 : 0);
    });
    // the hero frame fills the screen from its top left corner, so a click there is at the same place here
    const cursor = (doc: Document | null) => {
      if (!doc) return;
      press(doc);
      // a finger counts as a press only when it lifts, so pointerdown alone would leave phones silent
      for (const k of ["pointerdown", "pointerup", "click", "keydown"]) doc.addEventListener(k, () => window.SND?.wake());
      doc.addEventListener("click", (e) => {
        if (!window.STASH || !(e.target as Element).closest?.("[data-get]")) return; // it is a link to /install until then
        e.preventDefault();
        get();
      });
      if (!reduced) spark(doc), target(doc);
    };
    cursor(document);
    if (fly.contentDocument?.readyState === "complete") cursor(fly.contentDocument);
    fly.addEventListener("load", () => {
      cursor(fly.contentDocument);
      paused = null;
      scroll();
    });
    addEventListener("scroll", () => (scroll(), thread()), { passive: true });
    addEventListener("resize", scroll);
    scroll();
    if (reduced || scrollY > 0) thread();

    // the button says what can be heard, not what was asked for. A press wakes the sound anyway, so what counts is how it was before
    let heard = false;
    const label = () => {
      const on = !!window.SND?.on();
      snd.setAttribute("aria-pressed", String(on));
      snd.lastElementChild!.textContent = on ? "Sound on" : "Sound off";
    };
    for (const k of ["pointerdown", "keydown"]) snd.addEventListener(k, () => (heard = !!window.SND?.on()));
    snd.addEventListener("click", () => {
      window.SND?.set(!heard);
      window.SND?.press("open");
    });
    // the five bars follow what can be heard. They rest until something plays, and lie flat while there is no sound
    const bars = [...document.querySelectorAll<HTMLElement>(".meter i")], rest = [0.3, 0.55, 0.8, 0.5, 0.3], high = rest.map(() => 0.14);
    if (!reduced)
      requestAnimationFrame(function beat(now) {
        requestAnimationFrame(beat);
        const now5 = window.SND?.bars();
        bars.forEach((b, i) => {
          const to = now5 ? Math.max(rest[i] * (0.55 + 0.2 * Math.sin(now / 420 + i * 1.7)), now5[i]) : 0.14;
          const h = high[i] + (to - high[i]) * (to > high[i] ? 0.35 : 0.1);
          if (Math.abs(h - high[i]) > 0.002) b.style.transform = `scaleY(${(high[i] = h).toFixed(3)})`;
        });
      });
    // the bar marks the section you are in
    const spy = new IntersectionObserver((all) => all.forEach(({ target: s, isIntersecting: on }) => $(`#bar nav a[href="#${s.id}"]`)?.toggleAttribute("data-here", on)), { rootMargin: "-45% 0px -54%" });
    document.querySelectorAll(".sec").forEach((s) => spy.observe(s));
    load("page").then(() => {
      document.querySelectorAll("[data-cta]").forEach((b) => (b.textContent = window.STASH.ctaLabel()));
      if (window.SND) window.SND.changed = label;
      label();
      scroll();
    }, console.error);
  }, []);
  return null;
}

export function GetStash() {
  // the server cannot know the device; Android is the fallback until the browser says otherwise
  const [device, setDevice] = useState<Device>({ build: "android", label: "Android" });
  const [picked, setPicked] = useState<string | null>(null);
  useEffect(() => {
    load("page").then(() => setDevice(window.STASH.device()), console.error);
  }, []);
  const id = picked ?? device.build, place = BUILDS.findIndex((b) => b.id === id), build = BUILDS[place];
  return (
    <div>
      <div className="head">
        <h2 className="stitch" id="get-h">Install it now.</h2>
      </div>
      <div className="cells glyphs" role="group" aria-label="Device">
        {BUILDS.map((b) => (
          <button type="button" className="cell" key={b.id} aria-label={b.name} title={b.name} aria-pressed={b.id === id} onClick={() => setPicked(b.id)}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS[b.id]} /></svg>
          </button>
        ))}
        <i style={{ "--at": place } as CSSProperties} />
      </div>
      <div aria-live="polite">
        <div className="pick" key={id}>
          <div>
            <h3>{build.name}</h3>
            <p>{build.size}</p>
            <Files build={build} />
          </div>
          <div><Steps build={build} /></div>
        </div>
      </div>
    </div>
  );
}
