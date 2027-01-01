"use client";

// How to put stash on a device: the files, the steps and a line to paste. In the page, in the box after a download, and on /install.
import { useEffect, useRef, useState } from "react";
import { BUILDS, file, type Build } from "./facts";

// `code` and *names of buttons* inside a step
const rich = (s: string) => s.split(/(`[^`]+`|\*[^*]+\*)/).map((w, i) => (w[0] === "`" ? <code key={i}>{w.slice(1, -1)}</code> : w[0] === "*" ? <b key={i}>{w.slice(1, -1)}</b> : w));

function Line({ label, line }: { label: string; line: string }) {
  const [said, say] = useState("Copy"), timer = useRef(0);
  const copy = async () => {
    // without https, or when the browser refuses, the line can still be selected by hand
    say(await navigator.clipboard?.writeText(line).then(() => "Copied", () => "Select it") ?? "Select it");
    clearTimeout(timer.current);
    timer.current = window.setTimeout(say, 1600, "Copy");
  };
  return (
    <div className="line">
      <span>{label}</span>
      <pre tabIndex={0}><code>{line}</code></pre>
      <button type="button" onClick={copy} aria-label={`Copy: ${label}`}><span aria-live="polite">{said}</span></button>
    </div>
  );
}

export const Steps = ({ build: b }: { build: Build }) => (
  <>
    <ol>{b.steps.map((s) => <li key={s}>{rich(s)}</li>)}</ol>
    {b.lines?.map(([label, line]) => <Line key={label} {...{ label, line }} />)}
    {b.stuck && (
      <details className="stuck">
        <summary>{b.stuck[0]}</summary>
        <p>{b.stuck[1]}</p>
        <ol>{b.stuck[2].map((s) => <li key={s}>{rich(s)}</li>)}</ol>
        <p><a href={b.stuck[3][1]} target="_blank" rel="noopener">{b.stuck[3][0]}</a></p>
      </details>
    )}
  </>
);

export const Files = ({ build: b }: { build: Build }) => (
  <div className="files">
    {b.files?.map(([label, name]) => <a className="btn" href={file(name)} key={name}>{label}</a>)}
    {b.guide && <a className="btn" href={b.guide} target="_blank" rel="noopener">Open the guide</a>}
  </div>
);

// starts the download for this device, if it has one, and opens the box with what to do next
export function get() {
  const id = window.STASH.device().build, name = BUILDS.find((b) => b.id === id)?.files?.[0][1];
  if (name) Object.assign(document.createElement("a"), { href: file(name) }).click();
  dispatchEvent(new CustomEvent("stash-get", { detail: id }));
}

export function Got() {
  const box = useRef<HTMLDialogElement>(null), [id, setId] = useState("");
  useEffect(() => {
    const open = (e: Event) => {
      setId((e as CustomEvent<string>).detail);
      if (!box.current!.open) box.current!.showModal();
    };
    addEventListener("stash-get", open);
    return () => removeEventListener("stash-get", open);
  }, []);
  const b = BUILDS.find((x) => x.id === id), shut = () => box.current!.close();
  return (
    <dialog className="got" ref={box} aria-labelledby="got-h" onClick={(e) => e.target === box.current && shut()}>
      <div>
        <button type="button" className="shut" onClick={shut} aria-label="Close" />
        {b && (
          <>
            <h2 id="got-h">{b.files ? "It is downloading." : `stash for ${b.name}.`}</h2>
            <Steps build={b} />
            {b.guide && <Files build={b} />}
            <p>
              {b.files && <a href={file(b.files[0][1])}>Download again</a>}
              <a href="/install">Other devices</a>
            </p>
          </>
        )}
      </div>
    </dialog>
  );
}
