import ReactDOM from "react-dom";
import { Got } from "./builds";
import engines from "./engines.json";
import { BUILDS, COFFEE, FAQ, ME, SOURCE } from "./facts";
import { GLYPHS } from "./glyphs";
import { Mark } from "./mark";
import { GetStash, Runtime } from "./runtime";
import { Folders } from "./vault";
import { Versus } from "./versus";
import { Ways } from "./ways";

const Coffee = () => (
  <a className="coffee" href={COFFEE} target="_blank" rel="noopener" aria-label="Buy me a coffee">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS.coffee} /></svg>
    <span>Buy me a coffee</span>
  </a>
);

const SECTIONS = [["#ways", "Platforms"], ["#vault", "Autosorting"], ["#speed", "Next to yt-dlp"], ["#get", "Install"], ["#faq", "Questions"]];
const TABS = [["#speed", "vs yt-dlp"], ["#get", "Install"], ["#faq", "FAQ"], [SOURCE, "GitHub"]];

export default function Home() {
  ReactDOM.preload("/fonts/archivo.woff2", { as: "font", type: "font/woff2", crossOrigin: "anonymous" });
  // the hero frame needs these first; asking here saves it a round trip, and the thread shares the same three.js
  engines.hero.forEach((src) => ReactDOM.preloadModule(src, { as: "script" }));
  return (
    <>
      <a className="skip" href="#ways">Skip to content</a>
      {/* the thread engine draws on these */}
      <canvas id="back" aria-hidden="true" />
      <canvas id="shade" aria-hidden="true" />
      <canvas id="front" aria-hidden="true" />
      <canvas id="gl" aria-hidden="true" />

      <header className="bar" id="bar">
        <div className="in">
          <a className="brand" href="#hero" aria-label="stash, back to top"><Mark />stash</a>
          <nav aria-label="Sections">
            {TABS.map(([to, name]) => <a href={to} key={to}>{name}</a>)}
          </nav>
          {/* off until the browser lets it play, which takes a first press (runtime.tsx) */}
          <button type="button" id="snd" aria-label="Sound" aria-pressed="false">
            <span className="meter" aria-hidden="true"><i /><i /><i /><i /><i /></span>
            <span>Sound off</span>
          </button>
          <Coffee />
          <a className="btn" href="/install" data-get="">Get stash</a>
        </div>
      </header>

      <section className="hero" id="hero" aria-label="Introduction">
        <div className="stage">
          <div className="copy">
            <h1>
              The whole <span id="eye">i</span>nternet,
              <em id="one">one folder<span id="dot">.</span></em>
            </h1>
            <p>Download anything with a link.</p>
            <a className="btn" href="/install" data-get="" data-cta="">Get stash</a>
          </div>
        </div>
        {/* until the flight has loaded: the arrow, square by square */}
        <div className="wait" role="status" aria-label="Loading"><Mark /></div>
        <iframe id="fly" src="/hero/index.html" title="Animation: the stash arrow flying through a tunnel. Hold to fly, move to steer." allow="autoplay" />
      </section>

      <main>
        <div className="rails">
          <section className="rs sec" id="ways" aria-labelledby="ways-h">
            <div className="head"><h2 className="stitch" id="ways-h">On every platform.</h2></div>
            <Ways><Mark /></Ways>
          </section>

          <section className="rs sec flip" id="vault" aria-labelledby="vault-h">
            <div className="head">
              <h2 className="stitch" id="vault-h">Autosorting.</h2>
              <p>Each file goes into a folder for the site it came from. Change the rules any time.</p>
            </div>
            <Folders />
          </section>

          <section className="rs sec" id="speed" aria-labelledby="speed-h">
            <div className="head">
              <h2 className="stitch" id="speed-h">Next to yt-dlp.</h2>
              <div>
                <p>stash is built in Rust. yt-dlp, the well-known downloader, runs on Python. Here both save the same 21 MB YouTube video.</p>
                <p className="key" aria-hidden="true"><span>stash</span><span>yt-dlp</span></p>
              </div>
            </div>
            <Versus />
          </section>

          <section className="rs sec flip" id="get" aria-labelledby="get-h">
            <GetStash />
          </section>

          <section className="rs sec" id="faq" aria-labelledby="faq-h">
            <div className="head"><h2 className="stitch" id="faq-h">Questions.</h2></div>
            <div className="cells">
              {FAQ.map(([q, a]) => (
                <details className="cell" key={q} name="faq">
                  <summary>{q}</summary>
                  <p>{a}</p>
                </details>
              ))}
            </div>
          </section>
        </div>
      </main>

      <footer id="end" aria-label="stash">
        <div className="scene">
          <div className="giant" aria-hidden="true">stash</div>
        </div>
        <div className="foot">
          <div className="fcols">
            <div>
              <a className="flogo" href="#hero" aria-label="stash, back to top"><Mark />stash</a>
              <p>Download anything with a link.</p>
              {/* the thread ends in this button */}
              <div className="acts">
                <a className="btn" id="plug" href="/install" data-get="">
                  <span data-cta="">Get stash</span>
                  <span className="on" data-cta="" aria-hidden="true">Get stash</span>
                  <svg aria-hidden="true"><rect width="100%" height="100%" pathLength="100" /></svg>
                </a>
                <Coffee />
              </div>
            </div>
            <nav aria-labelledby="f-page">
              <h2 id="f-page">This page</h2>
              {SECTIONS.map(([to, name]) => <a href={to} key={to}>{name}</a>)}
            </nav>
            <nav aria-labelledby="f-get">
              <h2 id="f-get">Get it for</h2>
              {BUILDS.map((b) => <a href={`/install#${b.id}`} key={b.id}>{b.name}</a>)}
            </nav>
          </div>
          <nav className="me" aria-label="Who made this">
            <a href="https://mohikshit.me" target="_blank" rel="noopener">mohikshit.me</a>
            {ME.map((m) => (
              <a href={m.to} key={m.id} target="_blank" rel="noopener" aria-label={m.name}>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS[m.id]} /></svg>
                <span>{m.name}</span>
              </a>
            ))}
          </nav>
          <div className="fbase">
            <span>© 2026 stash</span>
            <a href={SOURCE} target="_blank" rel="noopener"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS.github} /></svg>Source code</a>
            <span>Not affiliated with the sites it saves from.</span>
            <a href="#hero">Back to top</a>
          </div>
        </div>
      </footer>
      <Got />
      <Runtime />
    </>
  );
}
