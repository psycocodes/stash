import ReactDOM from "react-dom";
import engines from "./engines.json";
import { Flow, WAYS } from "./art";
import { FAQ } from "./facts";
import { GetStash, Runtime } from "./runtime";
import { Vertices } from "./vertices";

// the stash arrow drawn as squares
const ARROW = [[2, 0], [2, 1], [2, 2], [0, 3], [2, 3], [4, 3], [1, 4], [2, 4], [3, 4], [2, 5]];
const Mark = () => (
  <span data-mark="">
    <svg viewBox="0 0 22 26" aria-hidden="true">
      {ARROW.map(([x, y]) => (
        <rect key={`${x}-${y}`} x={1 + x * 4} y={1 + y * 4} width="3.4" height="3.4" fill="currentColor" />
      ))}
    </svg>
  </span>
);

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
            <a href="#ways">Ways in</a>
            <a href="#vault">Vault</a>
            <a href="#get">Get</a>
          </nav>
          <button type="button" id="snd" aria-label="Sound" aria-pressed="true">
            <svg viewBox="0 0 22 14" aria-hidden="true">
              <path d="M1 7h2M6 3v8M10 1v12M14 4v6M18 6v2" stroke="currentColor" strokeWidth="2" fill="none" />
            </svg>
            <span>Sound on</span>
          </button>
          <a className="btn" href="#get">Get stash</a>
        </div>
      </header>

      <section className="hero" id="hero" aria-label="Introduction">
        <div className="stage">
          <div className="copy">
            <h1>
              The whole <span id="eye">i</span>nternet,
              <em id="one">one folder<span id="dot">.</span></em>
            </h1>
            <p>Paste any link. The file lands on your device.</p>
            <a className="btn" href="#get" data-cta="">Get stash</a>
          </div>
        </div>
        <iframe id="fly" src="/hero/index.html" title="Animation: the stash arrow flying through a tunnel. Hold to fly, move to steer." allow="autoplay" />
      </section>

      <main>
        {/* links, then the things behind them, then one folder: drawn in letters by engines/wall.js */}
        <section className="wall" id="why">
          <canvas id="wall" aria-hidden="true" />
          <h2>Every site had its own way. Now there&apos;s one.</h2>
        </section>
        <div className="rails">
          <section className="rs sec" id="ways" aria-labelledby="ways-h">
            <i className="via r" />
            <div className="head"><h2 className="stitch" id="ways-h">Any way in.</h2></div>
            <i className="via h l" />
            <div className="cells ways">
              {WAYS.map((w) => (
                <div className="cell pad way" key={w.name}>
                  <Vertices />
                  {w.art}
                  <h3>{w.name}</h3>
                  <small>{w.where}</small>
                </div>
              ))}
            </div>
            <i className="via l b" />
          </section>

          <section className="rs sec" id="vault" aria-labelledby="vault-h">
            <i className="via l" />
            <div className="head"><h2 className="stitch" id="vault-h">It files itself.</h2></div>
            <i className="via h r" />
            <div className="cells">
              <div className="cell pad">
                <Vertices />
                <Flow />
              </div>
            </div>
            <i className="via r b" />
          </section>

          <section className="rs sec" id="get" aria-labelledby="get-h">
            <i className="via r" />
            <GetStash />
            <i className="via l b" />
          </section>

          <section className="rs sec" id="faq" aria-labelledby="faq-h">
            <i className="via l" />
            <div className="head"><h2 className="stitch" id="faq-h">Short answers.</h2></div>
            <i className="via h r" />
            <dl className="cells c3 qs" id="qs">
              {FAQ.map(([q, a]) => (
                <div className="cell pad" key={q}>
                  <Vertices />
                  <dt>{q}</dt>
                  <dd>{a}</dd>
                </div>
              ))}
            </dl>
            <i className="via r b" />
          </section>
        </div>
      </main>

      <footer id="end" aria-label="stash">
        <i className="via top" />
        <i id="last" />
        <div className="giant" aria-hidden="true">stash</div>
        <div id="stage" />
        <a className="flogo" href="#hero" aria-label="stash, back to top"><Mark />stash</a>
        <div className="fright">
          <a className="btn" href="#get" data-cta="">Get stash</a>
        </div>
      </footer>
      <Runtime />
    </>
  );
}
