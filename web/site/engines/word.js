// The big word in the footer: a dim light drifts over it by itself and leans to the mouse, always a little behind it.
// A click sends one thin ring out through the letters, and each letter lifts a little as the ring passes.
const { RM: still, whenVisible } = window.STASH, word = document.querySelector(".giant"), LAST = 1100, out = (u) => 1 - (1 - u) ** 1.6;
let on = false, last = 0, mouse = null, x = .5, y = .5, hit = null, size = "", L = [], count = 0, before = -9e9;

// every letter becomes a window onto one shared background, so it can move by itself
function cut() {
  word.innerHTML = [...word.textContent].map((c) => `<b>${c}</b>`).join(""), word.classList.add("cut");
}
function measure() {
  L = [...word.children].map((e) => ({ e, mid: e.offsetLeft + e.offsetWidth / 2, w: e.offsetWidth }));
  L.forEach(({ e }) => (e.style.setProperty("--x", -e.offsetLeft + "px"), e.style.setProperty("--y", -e.offsetTop + "px")));
  word.style.setProperty("--w", word.offsetWidth + "px"), word.style.setProperty("--h", word.offsetHeight + "px");
}
function ring(now) {
  const u = Math.max(0, now - hit.t) / LAST;
  if (u >= 1) return (hit = null), word.style.removeProperty("--ring"), word.style.removeProperty("--ring2"), L.forEach(({ e }) => (e.style.transform = ""));
  const { em } = hit, wide = em * (1.9 + .5 * hit.full), r = wide * out(u), one = (r, w, a) => `radial-gradient(circle at ${hit.x}px ${hit.y}px,#0000 ${r - w}px,color-mix(in srgb,var(--lit) ${a * 100}%,#0000) ${r}px,#0000 ${r + w}px)`;
  word.style.setProperty("--ring", one(r, 4, 1 - u));
  word.style.setProperty("--ring2", hit.full > 1 && u > .11 ? one(wide * out(u - .11), 3, .5 * (1 - u)) : "none");
  for (const { e, mid, w } of L) {
    const d = mid - hit.x, near = 1 - Math.abs(r - Math.abs(d)) / (em * .42), v = near > 0 ? Math.sin(near * Math.PI / 2) ** 2 * (1 - u) : 0;
    e.style.transform = v ? `translate(${Math.sign(d) * em * .022 * v * Math.min(1, Math.abs(d) / w)}px,${-em * .04 * v}px)` : "";
  }
}
function frame(now) {
  if (!on) return;
  requestAnimationFrame(frame);
  const r = word.getBoundingClientRect(), t = now / 1e3, k = 1 - Math.exp(-Math.min(t - last, .05) * 2.5), key = r.width + "/" + r.height + document.fonts.status;
  if (key !== size) (size = key), measure();
  last = t;
  x += ((mouse ? (mouse.clientX - r.left) / r.width : .5 + Math.sin(t * .35) * .4) - x) * k;
  y += ((mouse ? (mouse.clientY - r.top) / r.height : .5 + Math.sin(t * .8) * .2) - y) * k;
  word.style.setProperty("--lx", x * 100 + "%"), word.style.setProperty("--ly", y * 100 + "%");
  if (hit) ring(now);
}
if (!still) {
  cut();
  addEventListener("pointermove", (e) => e.pointerType === "mouse" && (mouse = e), { passive: true });
  // every click is the next note of a climb. Clicks close together build it up: more notes, wider rings. A mouse plays on the way down, a finger only once it is a tap
  const strike = (e) => {
    if (e.button || e.target.closest(".hang") || (e.type === "click") === (e.pointerType === "mouse")) return;
    const r = word.getBoundingClientRect(), t = performance.now(), x = e.clientX - r.left;
    count = t - before < 1100 ? count + 1 : 0, before = t;
    const full = Math.min(3, count >> 2);
    hit = { x, y: e.clientY - r.top, em: parseFloat(getComputedStyle(word).fontSize), t, full };
    window.SND?.climb(count, full, Math.max(-.6, Math.min(.6, x / r.width * 1.2 - .6)));
  };
  word.parentElement.addEventListener("pointerdown", strike), word.parentElement.addEventListener("click", strike);
  whenVisible(word, () => on || (on = true, last = performance.now() / 1e3, requestAnimationFrame(frame)), () => (on = false));
}
