// The drawings on the page. Lines and squares, like the arrow; the movement is in landing.css.
import type { ReactNode } from "react";
import { RULES } from "./facts";

const Pic = ({ label, children }: { label: string; children: ReactNode }) => (
  <svg className="art" viewBox="0 0 240 150" role="img" aria-label={label}>{children}</svg>
);
const Photo = ({ img, ...at }: { img: string; x: number; y: number; width: number; height: number; className?: string }) => (
  <image href={`/img/${img}.webp`} preserveAspectRatio="xMidYMid slice" {...at} />
);
export const WAYS = [
  {
    name: "Share", where: "Android",
    art: (
      <Pic label="A phone: the share sheet slides up and stash is picked.">
        <clipPath id="ph"><rect x="82" y="9" width="76" height="150" rx="8" /></clipPath>
        <g clipPath="url(#ph)">
          <Photo img="ocean" x={82} y={9} width={76} height={92} />
          <g className="sheet">
            <rect x="82" y="84" width="76" height="80" className="bg" />
            <path d="M82 84h76" className="ink" />
            {[90, 107, 124].map((x) => <rect key={x} x={x} y="94" width="11" height="11" className="dim" />)}
            <g className="tapped"><rect x="139" y="92" width="15" height="15" className="hot" /></g>
            <path d="M90 120h60M90 130h40" className="line" />
          </g>
        </g>
        <path d="M82 150V17a8 8 0 0 1 8-8h60a8 8 0 0 1 8 8v133" className="ink" />
      </Pic>
    ),
  },
  {
    name: "Paste", where: "Android, desktop, web",
    art: (
      <Pic label="A link is pasted into a field, the bar fills and a file drops out.">
        <rect x="24" y="30" width="192" height="34" className="ink" />
        <g className="typed"><text x="36" y="52">youtu.be/dQw4w9</text></g>
        <rect x="24" y="64" width="192" height="4" className="hot fill" />
        <g className="drop"><Photo img="lagoon" x={92} y={84} width={56} height={40} /><rect x="92" y="84" width="56" height="40" className="ink" /></g>
      </Pic>
    ),
  },
  {
    name: "Type", where: "Linux, Windows",
    art: (
      <Pic label={'A terminal running: download "link" as music'}>
        <rect x="14" y="16" width="212" height="112" className="ink" />
        <path d="M14 32h212" className="ink" />
        <rect x="21" y="21" width="6" height="6" className="hot" />
        <g className="typed"><text x="26" y="56" className="mono">{'download "link" as music'}</text></g>
        <g className="blocks">{Array.from({ length: 14 }, (_, i) => <rect key={i} x={26 + i * 13.4} y="76" width="10" height="18" style={{ animationDelay: `${1.7 + i * 0.09}s` }} />)}</g>
      </Pic>
    ),
  },
  {
    name: "Click", where: "Chromium, Firefox",
    art: (
      <Pic label="A browser: right click a picture, send it to stash.">
        <rect x="14" y="16" width="212" height="134" className="ink" />
        <path d="M14 36h212M24 26h60" className="ink" />
        <Photo img="forest" x={28} y={50} width={92} height={86} />
        <g className="menu">
          <rect x="84" y="72" width="104" height="58" className="bg ink" />
          <path d="M94 86h58M94 100h42" className="line" />
          <rect x="85" y="109" width="102" height="20" className="hot" />
          <text x="94" y="123" className="on">Send to stash</text>
        </g>
        <path className="cursor" d="M0 0v14l4-4 3 6 3-1-3-6h5z" />
      </Pic>
    ),
  },
  {
    name: "Hand off", where: "iPhone + computer",
    art: (
      <Pic label="An iPhone hands a link to a computer, which saves the file.">
        <rect x="22" y="34" width="46" height="88" rx="7" className="ink" />
        <path d="M38 41h14" className="ink" />
        <rect x="126" y="48" width="92" height="60" className="ink" /><path d="M114 116h116" className="ink" />
        <path d="M68 78h58" className="line dash" />
        <rect x="40" y="73" width="10" height="10" className="hot hop" />
        <g className="saved"><Photo img="bokeh" x={134} y={56} width={76} height={44} /></g>
      </Pic>
    ),
  },
];

const FOLDER = "M0 8a4 4 0 0 1 4-4h26l8 8h52a4 4 0 0 1 4 4v44a4 4 0 0 1-4 4H4a4 4 0 0 1-4-4z";
export const Flow = () => (
  <svg className="flow" viewBox="0 0 960 470" role="img" aria-label={`Links file themselves: ${RULES.map((r) => `${r.src} goes to ${r.folder}`).join(", ")}.`}>
    {RULES.map((r, i) => {
      const y = 62 + i * 116, to = 62 + [2, 0, 3, 1][i] * 116, d = `M190 ${y}C430 ${y} 470 ${to} 700 ${to}`;
      const t = { dur: "4.8s", begin: `${i * 1.2 - 4.8}s`, repeatCount: "indefinite" } as const;
      return (
        <g key={r.folder}>
          <path d={d} className="line" />
          <rect x="1" y={y - 24} width="189" height="48" className="ink bg" />
          <text x="20" y={y + 8}>{r.src}</text>
          <g className="mover">
            <Photo img={r.img} x={-36} y={-25} width={72} height={50} />
            <rect x="-36" y="-25" width="72" height="50" className="ink" />
            <animateMotion path={d} calcMode="spline" keyPoints="0;1;1" keyTimes="0;.62;1" keySplines=".6 0 .3 1;0 0 1 1" {...t} />
            <animate attributeName="opacity" values="0;1;1;0;0" keyTimes="0;.06;.58;.63;1" {...t} />
          </g>
          <g transform={`translate(700 ${to - 34})`}>
            <path d={FOLDER} className="ink bg" />
            <path d={FOLDER} className="hot mover" opacity="0"><animate attributeName="opacity" values="0;0;1;0;0" keyTimes="0;.58;.63;.9;1" {...t} /></path>
            <text x="116" y="42" className="big-t">{r.folder}</text>
          </g>
        </g>
      );
    })}
  </svg>
);

// ten by ten pixel pictures for the builds
const ICONS: Record<string, string> = {
  android: "..xxxxxx..|..x....x..|..x....x..|..x.oo.x..|..x.oo.x..|..xoooox..|..x.oo.x..|..x....x..|..x.xx.x..|..xxxxxx..",
  linux: "xxxxxxxxxx|x........x|x...oo...x|x...oo...x|x..oooo..x|x...oo...x|xxxxxxxxxx|....xx....|..xxxxxx..|..........",
  "cli-linux": "xxxxxxxxxx|x........x|x.o......x|x..o.....x|x...o....x|x..o.....x|x.o..ooo.x|x........x|xxxxxxxxxx|..........",
  "cli-win": "xxxx.xxxxx|xxxx.xxxxx|xxxx.xxxxx|xxxx.xxxxx|..........|oooo.xxxxx|oooo.xxxxx|oooo.xxxxx|oooo.xxxxx|..........",
  ext: "...xx.....|...xx.....|xxxxxxxx..|x......x..|x..oo..xx.|x..oo..xx.|x......x..|x......x..|xxxxxxxx..|..........",
  ios: "..xxxxxx..|..x.xx.x..|..x....x..|..x..o.x..|..x.ooox..|..x..o.x..|..x....x..|..x....x..|..x....x..|..xxxxxx..",
};
export const Icon = ({ id }: { id: string }) => (
  <svg className="icon" viewBox="0 0 100 100" aria-hidden="true">
    {ICONS[id].split("|").flatMap((row, y) => [...row].map((c, x) => c !== "." && (
      <rect key={`${x}-${y}`} x={x * 10} y={y * 10} width="8.6" height="8.6" className={c === "o" ? "hot" : undefined} style={{ transitionDelay: `${(x + y) * 14}ms` }} />
    )))}
  </svg>
);
