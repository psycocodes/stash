import type { Metadata } from "next";
import { Files, Steps } from "../builds";
import { BUILDS, SOURCE } from "../facts";
import { GLYPHS } from "../glyphs";
import { Mark } from "../mark";

export const metadata: Metadata = { title: "Install stash", description: "stash for Android, Windows, Mac, Linux, the terminal, the browser and iPhone.", alternates: { canonical: "/install" } };

export default function Install() {
  return (
    <main className="install">
      {/* a plain link: the home page starts its engines on a full load */}
      <a className="brand" href="/" aria-label="stash, home"><Mark />stash</a>
      <h1>Install stash.</h1>
      <nav aria-label="Devices">
        {BUILDS.map((b) => (
          <a href={`#${b.id}`} key={b.id}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS[b.id]} /></svg>
            <span>{b.name}</span>
          </a>
        ))}
      </nav>
      {BUILDS.map((b) => (
        <section id={b.id} key={b.id} aria-labelledby={`${b.id}-h`}>
          <div>
            <h2 id={`${b.id}-h`}>{b.name}</h2>
            <p>{b.size}</p>
            <Files build={b} />
          </div>
          <div><Steps build={b} /></div>
        </section>
      ))}
      <p>
        Every download is checked against its published checksum when a script installs it.{" "}
        <a href={`${SOURCE}/releases/latest`}>All files and checksums</a>
      </p>
    </main>
  );
}
