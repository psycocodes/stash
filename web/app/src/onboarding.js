// First run: one arrow that is never cut or swapped. Upright, a coin in the middle turns from the words to the
// buttons; sideways, it slides left and keeps pointing right. Then it becomes Home's arrow.
import { $, $$, IC, sv, esc, anim, reduced, toast, EASE_IN, EASE_OUT } from './util.js';
import { paint, redraw, coin, turnAngle, TURN, linkWall, shadePortrait, shadeLandscape } from './draw.js';

const SLIDE = 720;
const FOLD = '<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>';
const BELL = sv('<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 20a2 2 0 0 0 4 0"/>', 1.8, 17);
let root, ctx, done, step, land, geo, tapAt, pressAt, slide, folder, granted, busy, alive = false;

export function mount(el, c, onDone) {
  root = el; ctx = c; done = onDone; step = 1; tapAt = pressAt = 0; slide = null; busy = false; alive = true;
  folder = c.info?.folder || 'Downloads/Stash'; granted = { notifications: false, storage: false };
  el.classList.add('s-first');
  el.innerHTML = '<canvas class="bgc" aria-hidden="true"></canvas><button class="btc" type="button"><canvas aria-hidden="true"></canvas></button><div class="dots" role="img"><i></i><i></i></div><div class="ob"></div>';
  paint($('.bgc', el), background);
  paint($('.btc canvas', el), (x, w, h) => {
    const now = performance.now(), t = now / 1000, u = tapAt && !land ? Math.min(1, (now - tapAt) / TURN) : 1, turn = u < 1 ? u : null, at = coinNow();
    coin(x, w / 2, h / 2, t, { d: at.d, ang: land ? -Math.PI / 2 : turnAngle(turn, step), turn, press: pressAt && now - pressAt < 240 ? (now - pressAt) / 240 : null });
    const b = $('.btc', el); b.style.left = at.x + 'px'; b.style.top = at.y + 'px';
  });
  el.addEventListener('click', e => {
    const a = e.target.closest('[data-a]')?.dataset.a;
    if (a === 'press') press(); else if (a === 'grant') grant(); else if (a === 'skip') toStep(3); else if (a === 'choose') choose(); else if (a === 'finish') finish();
  });
  for (const k of ['notifications', 'storage']) ctx.host.permission(k).then(v => { granted[k] = v === 'granted'; chips() }).catch(() => { });
  lay();
}
export function unmount() { alive = false }
export function relayout() { if (alive) { slide = null; lay() } }

function background(x, W, H) {
  const t = reduced() ? 0 : performance.now() / 1000;
  x.fillStyle = '#0e0e0e'; x.fillRect(0, 0, W, H); linkWall(x, W, H, t);
  if (land) shadeLandscape(x, W, H, geo.a, geo.b); else shadePortrait(x, W, H);
  // Most of the landing page goes quiet behind the two pages after it.
  if (step > 1 || tapAt) { x.fillStyle = `rgba(14,14,14,${.88 * (step > 2 || reduced() || !tapAt ? 1 : Math.min(1, (performance.now() - tapAt) / 480))})`; x.fillRect(0, 0, W, H) }
}

/** Where the coin is now: on its way left, or at rest. */
function coinNow() {
  if (!slide) return geo;
  const k = Math.min(1, (performance.now() - slide.t0) / SLIDE), e = k < .5 ? 4 * k ** 3 : 1 - (-2 * k + 2) ** 3 / 2, m = (a, b) => a + (b - a) * e;
  if (k >= 1) { slide = null; return geo }
  return { x: m(slide.x, geo.x), y: m(slide.y, geo.y), d: m(slide.d, geo.d) };
}

function body() {
  if (step === 1) return { top: '<h1>stash</h1><p>Save anything you can link to.</p>', bottom: land ? '' : '<button class="gl" type="button" data-a="press">Get Started</button>' };
  if (step === 2) return {
    top: '<h3>Know when it lands</h3><p>stash tells you when a save is done, and puts it where you can find it.</p>',
    bottom: `<div class="pcs"><span class="pc" data-p="notifications">${BELL}Notifications<i></i></span><span class="pc" data-p="storage">${sv(FOLD, 1.8, 16)}Storage<i></i></span></div><div class="bts"><button class="gb wh" type="button" data-a="grant">Grant permissions</button><button class="sk" type="button" data-a="skip">Skip for now</button></div>`,
  };
  return {
    top: '<h3>Where should saves go?</h3><p>stash sorts everything inside this folder.</p>',
    bottom: `<p class="pd">${sv(FOLD, 1.8, 18)}<span>Default: <b>${esc(folder.replace('Downloads/Stash', 'Download / stash'))}</b></span></p><div class="bts"><button class="gb wh" type="button" data-a="finish">Use this folder</button>${ctx.host.kind === 'android' ? '<button class="gb ln" type="button" data-a="choose">Choose another folder</button>' : ''}</div>`,
  };
}
/** Puts the words, the buttons and the coin where this window wants them. */
function lay() {
  const W = root.clientWidth || innerWidth, H = root.clientHeight || innerHeight, o = $('.ob', root), b = $('.btc', root), keys = root.contains(document.activeElement) && document.activeElement.matches(':focus-visible');
  land = W > H;
  const { top, bottom } = body();
  root.dataset.step = step; root.dataset.land = land;
  o.innerHTML = land ? `<div class="wd">${top}${bottom}</div>` : `<div class="wd">${top}</div><div class="ac">${bottom}</div>`;
  const z = land ? Math.max(.85, Math.min(1.45, W / 812)) : W >= 600 ? 1.25 : 1;
  root.style.setProperty('--z', z);
  o.removeAttribute('style');
  if (!land) {
    geo = { x: W / 2, y: H * .44, d: 134 * z };
    const r = geo.d / 2;
    root.style.setProperty('--w', Math.min(W - 52, 420) + 'px');
    $('.wd', o).style.bottom = H - geo.y + r + 34 * z + 'px'; $('.ac', o).style.top = geo.y + r + (step === 1 ? 20 : 30) * z + 'px';
  } else {
    const one = step === 1, d = (one ? 124 : 170) * z, gap = (one ? 44 : 56) * z, wd = $('.wd', o);
    if (!one) o.style.width = Math.min(386 * z, W - d - gap - 32) + 'px';
    const w = wd.offsetWidth, left = Math.max(16, (W - w - gap - d) / 2), y = H / 2 - 6;
    o.style.left = (one ? left : left + d + gap) + 'px'; o.style.top = y + 'px';
    geo = { x: one ? left + w + gap + d / 2 : left + d / 2, y, d, a: left, b: left + w + gap + d };
  }
  b.style.width = b.style.height = geo.d + 16 + 'px'; b.style.left = geo.x + 'px'; b.style.top = geo.y + 'px';
  $$('canvas', root).forEach(redraw);
  const act = step === 1;
  b.dataset.a = act ? 'press' : ''; b.disabled = !act;
  // Upright, "Get Started" is the button a keyboard reaches; sideways there is only the coin.
  b.tabIndex = act && land ? 0 : -1;
  if (act && land) { b.setAttribute('aria-label', 'Get Started'); b.removeAttribute('aria-hidden') } else b.setAttribute('aria-hidden', 'true');
  const dots = $('.dots', root); dots.hidden = step === 1; dots.setAttribute('aria-label', `Step ${step - 1} of 2`);
  $$('i', dots).forEach((e, i) => e.classList.toggle('on', i === step - 2));
  chips();
  if (keys) $('.ob button', root)?.focus({ focusVisible: true });
}
function chips() {
  if (!alive) return;
  $$('.pc', root).forEach(e => { const on = !!granted[e.dataset.p]; e.classList.toggle('ok', on); $('i', e).innerHTML = on ? IC.check : ''; e.setAttribute('role', 'img'); e.setAttribute('aria-label', `${e.textContent.trim()}, ${on ? 'allowed' : 'not allowed yet'}`) });
}
/** Swaps the words and buttons. The arrow stays on the page the whole time. */
function toStep(n, wait = 160) {
  if (!alive) return;
  const o = $('.ob', root), first = step === 1, was = coinNow();
  anim(o, [{ opacity: 1 }, { opacity: 0 }], { duration: 160, easing: EASE_OUT, fill: 'forwards' });
  setTimeout(() => {
    if (!alive) return;
    step = n; o.getAnimations().forEach(a => a.cancel()); lay();
    if (first && land && !reduced()) slide = { ...was, t0: performance.now() };
    $$('.ob>div>*', root).forEach((e, i) => anim(e, [{ opacity: 0, transform: first && land ? 'translateX(30px)' : 'translateY(12px)' }, { opacity: 1, transform: 'none' }], { duration: 440, easing: EASE_IN, delay: 55 * i + (first && land ? 220 : 0), fill: 'backwards' }));
  }, reduced() ? 0 : wait);
}
function press() {
  if (step !== 1 || tapAt) return;
  pressAt = performance.now(); tapAt = performance.now();
  toStep(2, land ? 160 : TURN * .5);
}
/** Asks for both, one straight after the other, then moves on by itself. */
async function grant() {
  if (busy) return; busy = true;
  for (const k of ['notifications', 'storage']) { try { granted[k] = (await ctx.host.requestPermission(k)) === 'granted' } catch { } chips() }
  setTimeout(() => { busy = false; if (alive && step === 2) toStep(3) }, reduced() ? 250 : 700);
}
async function choose() {
  try { const r = await ctx.host.chooseFolder(); if (r?.label && alive) { folder = r.label; ctx.info = { ...ctx.info, folder }; lay() } } catch (e) { toast(e.message) }
}
async function finish() {
  if (busy) return; busy = true;
  await anim($('.ob', root), [{ opacity: 1 }, { opacity: 0 }], { duration: 150, easing: EASE_OUT, fill: 'forwards' }).finished;
  if (!alive) return;
  // The coin's place in the window, so Home's arrow starts exactly there.
  const box = root.getBoundingClientRect();
  try { await done({ x: box.left + geo.x, y: box.top + geo.y, r: geo.d / 2, cell: geo.d * .092, ang: land ? -Math.PI / 2 : 0 }) } catch (e) { busy = false; toast(e.message); lay() }
}
