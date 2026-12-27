import ReactDOM from "react-dom";
import engines from "./engines.json";
import { FAQ, RULES, WAYS, WHY } from "./facts";
import { GetStash, Runtime } from "./runtime";
import { Vertices } from "./vertices";

const INK = "#EDEBE5";
const RED = "#D42A1E";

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

// before: a downloader per site and files everywhere; after: one folder
const BeforeAfter = () => (
  <svg className="diagram" viewBox="0 0 520 360" role="img" aria-label="Before: each site needs its own downloader and files end up scattered. After: every link goes through stash into one folder.">
    <text x="0" y="14">Before</text>
    <text x="280" y="14">After</text>
    {([["YouTube", 60, 200, 70], ["X", 120, 214, 150], ["Pinterest", 180, 190, 230], ["songs", 240, 222, 300], ["memes", 300, 206, 330]] as const).map(([name, y, fx, fy], i) => (
      <g key={name}>
        {[0, 280].map((x) => (
          <g key={x}>
            <rect x={x + 0.5} y={y - 12} width="74" height="24" fill="none" stroke={INK} />
            <text x={x + 8} y={y + 5}>{name}</text>
          </g>
        ))}
        <path d={`M74 ${y}C150 ${y} 150 ${fy} ${fx} ${fy}`} stroke={`${INK}77`} fill="none" strokeDasharray="3 3" />
        <rect x={fx} y={fy - 5} width="10" height="10" fill={INK} transform={`rotate(${i * 17} ${fx} ${fy})`} />
        <path d={`M354 ${y}C390 ${y} 390 180 420 180`} stroke={INK} fill="none" />
      </g>
    ))}
    <rect x="420" y="160" width="100" height="40" fill={INK} />
    <text x="436" y="185" style={{ fill: "#0B0B0C" }}>stash</text>
    <path d="M470 200V250" stroke={RED} strokeWidth="2" />
    <rect x="430" y="250" width="80" height="54" fill="none" stroke={RED} strokeWidth="2" />
    <text x="444" y="282">Vault</text>
  </svg>
);

const Flow = () => (
  <svg className="flow" id="flow" viewBox="0 0 640 330" role="img" aria-label="Links on the left run to folders on the right by their rules.">
    {RULES.map((r, i) => {
      const y = 40 + i * 80, d = `M260 ${y}H430`;
      return (
        <g key={r.folder}>
          <rect x=".5" y={y - 18} width="260" height="36" fill="none" stroke={INK} />
          <text x="12" y={y + 5}>{`${r.src}, ${r.type}`}</text>
          <path className="ln" d={d} />
          <path className="run" d={d} style={{ animationDelay: `${i * 0.7}s` }} />
          <rect x="430" y={y - 20} width="209" height="40" fill="none" stroke={INK} />
          <rect x="426" y={y - 3} width="7" height="7" fill={RED} />
          <text x="446" y={y + 5}>{r.folder}</text>
        </g>
      );
    })}
  </svg>
);

export default function Home() {
  ReactDOM.preload("/fonts/archivo.woff2", { as: "font", type: "font/woff2", crossOrigin: "anonymous" });
  // the hero frame needs these first; asking here saves it a round trip, and the thread shares the same three.js
  engines.hero.forEach((src) => ReactDOM.preloadModule(src, { as: "script" }));
  return (
    <>
      <a className="skip" href="#why">Skip to content</a>
      {/* the thread engine draws on these */}
      <canvas id="back" aria-hidden="true" />
      <canvas id="shade" aria-hidden="true" />
      <canvas id="front" aria-hidden="true" />
      <canvas id="gl" aria-hidden="true" />

      <header className="bar" id="bar">
        <div className="in">
          <a className="brand" href="#hero" aria-label="stash, back to top"><Mark />stash</a>
          <nav aria-label="Sections">
            <a href="#why">Why</a>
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
            <p>Share or paste a link from any of more than a hundred sites. stash saves the file on your own device and puts it where it belongs.</p>
            <a className="btn" href="#get" data-cta="">Get stash</a>
          </div>
        </div>
        <iframe id="fly" src="/hero/index.html" title="Animation: the stash arrow flying through a tunnel. Hold to fly, move to steer." allow="autoplay" />
      </section>

      <main>
        <section className="big" aria-label="In short">
          <h2>Every site had its own way. Now there&apos;s one.</h2>
        </section>
        <div className="rails">
          <section className="rs sec" id="why" aria-labelledby="why-h">
            <i className="via l" />
            <div className="head">
              <div>
                <p className="no">Why it exists</p>
                <h2 className="stitch" id="why-h">One place.</h2>
              </div>
              <p id="short">{WHY.short}</p>
            </div>
            <i className="via h r" />
            <div className="cells c2">
              <div className="cell pad story">
                <Vertices />
                <ul id="wants">
                  {WHY.wants.map((w) => <li key={w}>{w}</li>)}
                </ul>
                <p id="pain">{WHY.pain}</p>
                <p className="turn" id="turn">{WHY.turn}</p>
              </div>
              <div className="cell pad">
                <Vertices />
                <BeforeAfter />
              </div>
            </div>
            <i className="via r b" />
          </section>

          <section className="rs sec" id="ways" aria-labelledby="ways-h">
            <i className="via r" />
            <div className="head">
              <div>
                <p className="no">Ways in</p>
                <h2 className="stitch" id="ways-h">Any way in.</h2>
              </div>
              <p>However the link reaches you, it ends in the same place: the file on your device, filed.</p>
            </div>
            <i className="via h l" />
            <div className="cells">
              <div className="cell">
                <Vertices />
                <table className="spec">
                  <thead>
                    <tr>
                      <th scope="col">Way in</th>
                      <th scope="col">What you do</th>
                      <th scope="col">Where</th>
                    </tr>
                  </thead>
                  <tbody>
                    {WAYS.map((w) => (
                      <tr key={w.name}>
                        <td>{w.name}</td>
                        <td>{w.code ? <code>{w.line}</code> : w.line}</td>
                        <td>{w.where}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
            <i className="via l b" />
          </section>

          <section className="rs sec" id="vault" aria-labelledby="vault-h">
            <i className="via l" />
            <div className="head">
              <div>
                <p className="no">The Vault</p>
                <h2 className="stitch" id="vault-h">It files itself.</h2>
              </div>
              <p>A folder&apos;s rule comes from its name. Call it YouTube and it takes youtube.com. Call it Music and it takes audio from anywhere.</p>
            </div>
            <i className="via h r" />
            <div className="cells c2 wide">
              <div className="cell pad">
                <Vertices />
                <Flow />
              </div>
              <div className="cell pad vnote">
                <Vertices />
                <p><b>No sorting.</b> A folder named after a site takes that site&apos;s links, short links included.</p>
                <p><b>The closest match wins.</b> YouTube / Podcasts takes audio from YouTube before YouTube does.</p>
                <p><b>Your call stays.</b> A rule you set by hand stays when you rename the folder.</p>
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
            <div className="head">
              <div>
                <p className="no">Questions</p>
                <h2 className="stitch" id="faq-h">Short answers.</h2>
              </div>
            </div>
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

      <footer id="end">
        <i className="via top" />
        <i id="last" />
        <div className="giant" aria-hidden="true">stash</div>
        <div id="stage" />
        <a className="flogo" href="#hero" aria-label="stash, back to top"><Mark />stash</a>
        <div className="fcopy">
          <h2>Every video, song and photo you save. <em>From every site, in one place.</em></h2>
        </div>
        <div className="fright">
          <p id="now" aria-live="off" />
          <a className="btn" href="#get" data-cta="">Get stash</a>
        </div>
      </footer>
      <Runtime />
    </>
  );
}
