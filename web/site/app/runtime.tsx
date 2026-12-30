"use client";

// Everything on the page that moves. The HTML is server rendered; this wires it up and fetches the engines.
import { useEffect, useState } from "react";
import engines from "./engines.json";
import { Icon } from "./art";
import { BUILDS } from "./facts";
import { Vertices } from "./vertices";

type Device = { build: string | null; label: string; note?: string };
type Hero = { stash?: 1; phase: string; night: boolean; down?: boolean; dim?: number; to?: number; pause?: boolean };

declare global {
  interface Window {
    STASH: { device(): Device; ctaLabel(): string; toast(): void; notLive: string };
    SND?: { muted: boolean; live: number; st: Hero; wake(): void; toggle(): void };
    stashCovered?: boolean;
    stashStarted?: boolean;
    __sy?: number;
  }
}

const loaded = new Map<string, Promise<void>>();
function load(name: "page" | "thread" | "wall" | "folder") {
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
    let hero: Hero = { phase: reduced ? "idle" : "intro", night: true };
    let paused: boolean | null = null;

    // the thread sets up once the intro is over, so it never costs the intro a frame; scrolling early starts it at once
    let started = false;
    const thread = () => {
      if (started) return;
      started = true;
      load("page")
        .then(() => Promise.all([load("thread"), load("wall")]))
        .then(() => {
          // the folder is at the far end: fetch its engine when the browser has a moment
          const folder = () => load("folder").catch(console.error);
          if ("requestIdleCallback" in window) requestIdleCallback(folder, { timeout: 2000 });
          else setTimeout(folder, 1000);
        })
        .catch((e) => {
          started = false;
          console.error(e);
        });
    };
    setTimeout(thread, 6000); // in case the flight never reports

    // the flight stays put for the first third of a screen; then the thread lifts the arrow out and the tunnel scrolls away
    const scroll = () => {
      const pin = sec.offsetHeight - innerHeight, p = (scrollY - pin) / innerHeight, gone = p >= 0.95;
      const out = Math.min(1, Math.max(0, p / 0.9));
      fly.style.setProperty("--out", String(out));
      fly.style.visibility = gone ? "hidden" : "";
      if (fly.contentWindow) fly.contentWindow.__sy = scrollY; // it speeds up as you scroll
      if (window.SND) window.SND.live = Math.min(1, Math.max(0, 1 - p / 0.9));
      // while the flight covers the screen, the thread underneath has nothing to show and rests
      window.stashCovered = scrollY <= pin * 0.8;
      if (paused !== gone) {
        paused = gone;
        fly.contentWindow?.postMessage({ pause: gone }, location.origin);
      }
      bar.classList.toggle("hide", hero.phase === "intro" && scrollY < 10);
      bar.classList.toggle("solid", p > 0.8 || (hero.dim ?? 0) > 0 || (hero.to ?? 0) > 0);
      bar.classList.toggle("paper", p < 0.1 && !hero.night);
    };
    addEventListener("message", (e: MessageEvent<Hero>) => {
      if (e.source !== fly.contentWindow || !e.data?.stash) return;
      const was = hero;
      hero = e.data;
      if (window.SND) window.SND.st = hero;
      if (hero.down) window.SND?.wake();
      if (hero.phase !== "intro") thread();
      // it reports twenty times a second; only these change the bar
      if (hero.phase !== was.phase || hero.night !== was.night || hero.dim !== was.dim || hero.to !== was.to) scroll();
    });
    fly.addEventListener("load", () => {
      paused = null;
      scroll();
    });
    addEventListener("scroll", () => (scroll(), thread()), { passive: true });
    addEventListener("resize", scroll);
    scroll();
    if (reduced || scrollY > 0) thread();

    const label = () => {
      const muted = !!window.SND?.muted;
      snd.setAttribute("aria-pressed", String(!muted));
      snd.lastElementChild!.textContent = muted ? "Sound off" : "Sound on";
    };
    snd.addEventListener("click", () => {
      window.SND?.toggle();
      label();
    });
    addEventListener("pointerdown", () => window.SND?.wake());
    addEventListener("keydown", () => window.SND?.wake());
    document.addEventListener("click", (e) => {
      if (!window.STASH || !(e.target as Element).closest("[data-get]")) return;
      e.preventDefault();
      window.STASH.toast();
    });

    load("page").then(() => {
      document.querySelectorAll("[data-cta]").forEach((b) => (b.textContent = window.STASH.ctaLabel()));
      label();
      scroll();
    }, console.error);
  }, []);
  return null;
}

export function GetStash() {
  // the server cannot know the device; Android is the fallback until the browser says otherwise
  const [device, setDevice] = useState<Device>({ build: "android", label: "Android" });
  const [cta, setCta] = useState("Get stash");
  useEffect(() => {
    load("page").then(() => {
      setDevice(window.STASH.device());
      setCta(window.STASH.ctaLabel());
    }, console.error);
  }, []);
  const mine = BUILDS.find((b) => b.id === device.build);
  return (
    <>
      <div className="head">
        <h2 className="stitch" id="get-h">Take it.</h2>
        <p id="gnote">{device.note ?? "Test builds. Downloads open with the first release."}</p>
      </div>
      <i className="via h l" />
      <div className="cells c4" id="builds">
        <div className="cell pad mine">
          <Vertices />
          {mine && <Icon id={mine.id} />}
          <h3>{mine ? mine.name : "No Mac build yet"}</h3>
          {mine && (
            <a className="btn" href="#get" data-get="">
              {cta}
            </a>
          )}
        </div>
        {BUILDS.filter((b) => b !== mine).map((b) => (
          <a key={b.id} className="cell pad build" href="#get" data-get="">
            <Vertices />
            <Icon id={b.id} />
            <b>{b.name}</b>
            <small>
              {b.file}
              {b.size && `, ${b.size}`}
            </small>
          </a>
        ))}
      </div>
    </>
  );
}
