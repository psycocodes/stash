"use client";

// Four folders. The open one turns red and holds up its files as a stack of flat cards, a new one in front each time.
// Pointing at a folder opens it; otherwise the next one opens by itself.
import { useRef, useState, type CSSProperties } from "react";
import { FOLDERS } from "./facts";
import { useTick } from "./tick";

// a picture that is still on its way has a light running over its place; the load event can come before React does
const ready = (img: HTMLImageElement | null) => void (img?.complete && img.classList.add("ok"));

export function Folders() {
  const box = useRef<HTMLDivElement>(null), [open, setOpen] = useState(0), [turn, setTurn] = useState(0), [picked, setPicked] = useState(false);
  const pick = (i: number) => (setPicked(true), setOpen(i));
  useTick(box, 2800, () => (setTurn((t) => t + 1), picked || setOpen((o) => (o + 1) % FOLDERS.length)), open);
  return (
    <div className="cells c4 folders" ref={box} role="group" aria-label="Folder" onPointerLeave={() => setPicked(false)}>
      {FOLDERS.map((f, i) => (
        <div className="cell" key={f.name}>
          {/* move, not enter: scrolling past under a resting mouse should not open a folder */}
          <button type="button" aria-pressed={i === open} onClick={() => pick(i)} onPointerMove={(e) => e.pointerType === "mouse" && i !== open && pick(i)}>
            {f.files.map(([img, title], n) => (
              <span className={f.square ? "card square" : "card"} key={img} style={{ "--o": (n + turn) % f.files.length } as CSSProperties}>
                <img src={`${img}.webp`} alt="" loading="lazy" decoding="async" ref={ready} onLoad={(e) => ready(e.currentTarget)} />
                <small>{title}</small>
              </span>
            ))}
            <i />
            <b>{f.name}</b>
          </button>
        </div>
      ))}
    </div>
  );
}
