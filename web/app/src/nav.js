// The four tabs: a floating or flush bar, or the side rail. Dragging along it moves one number, the finger's
// place in tabs (0 to 3), and every part follows that number (docs/BUILD-REQUIREMENTS.md, Nav bar motion).
import { $, $$, sv, reduced } from './util.js';
import { approach, tabAt, pillShape } from './logic.js';

export const TABS = [
  ['home', 'Home', '<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>'],
  ['queue', 'Queue', '<path d="M5 7h14M5 12h14M5 17h9"/>'],
  ['vault', 'Vault', '<path class="fl" d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>'],
  ['settings', 'Settings', '<path class="fl" d="M12 3l7.5 4.3v9.4L12 21l-7.5-4.3V7.3z"/><circle class="ho" cx="12" cy="12" r="3"/>'],
];

export function createNav(app, go) {
  const fade = document.createElement('div'), nav = document.createElement('nav'), peek = document.createElement('div');
  fade.className = 'navfade'; nav.className = 'nav'; peek.className = 'peek';
  fade.setAttribute('aria-hidden', 'true'); peek.setAttribute('aria-hidden', 'true'); nav.setAttribute('aria-label', 'stash');
  nav.innerHTML = `<i class="was" aria-hidden="true"></i><i class="pill" aria-hidden="true"></i>${TABS.map(([k, l, p]) => `<a href="#/${k}" data-k="${k}" aria-label="${l}" draggable="false">${sv(p, 1.8, 23)}${k === 'queue' ? '<span class="bd" hidden aria-hidden="true"></span>' : ''}</a>`).join('')}<span class="tag" aria-hidden="true"><span></span></span>`;
  peek.innerHTML = TABS.map(([, , p]) => `<span>${sv(p, 1.5, 92)}</span>`).join('');
  app.append(fade, nav, peek);
  const pill = $('.pill', nav), was = $('.was', nav), tag = $('.tag', nav), tabs = $$('a', nav), icons = $$('span', peek);
  const rail = () => app.classList.contains('rail');
  let sel = 0, aim = 0, pos = 0, spd = 0, tpos = 0, show = 0, rise = 0, press = 0, dim = 0, down = false, drag = false, hover = -1, raf = 0, last = 0, moved = false;

  // Where tab i sits, along the bar or down the rail, in the nav's own px.
  const spot = i => { const a = tabs[0], b = tabs[1], v = rail() ? a.offsetTop : a.offsetLeft, step = (rail() ? b.offsetTop : b.offsetLeft) - v; return { at: v + i * step, step, size: rail() ? a.offsetHeight : a.offsetWidth } };
  function place(el, i, extra = '') {
    const { at, size } = spot(i), r = rail(), own = r ? el.offsetHeight : el.offsetWidth, d = at + (size - own) / 2;
    el.style.transform = `translate${r ? 'Y' : 'X'}(${d}px) ${extra}`;
  }
  function frame(now) {
    const dt = Math.min(.05, (now - (last || now - 16)) / 1000); last = now; const still = reduced(), r = rail(), q = (v, t, rate) => still ? t : approach(v, t, rate, dt);
    const before = pos; pos = q(pos, aim, 17.3); spd = q(spd, dt ? Math.abs(pos - before) / dt : 0, 41.6);
    const named = drag || down ? Math.round(pos) : hover;
    if (named >= 0) { const l = TABS[named][1], s = tag.firstChild; if (s.textContent !== l) { s.textContent = l; tag.style.width = s.offsetWidth + 28 + 'px' } }
    tpos = show < .05 ? (named < 0 ? pos : drag || down ? pos : named) : q(tpos, named < 0 ? tpos : drag || down ? pos : named, 13);
    show = q(show, named >= 0 ? 1 : 0, 14.9); rise = q(rise, named >= 0 ? 1 : 0, 13.4); press = q(press, down ? 1 : 0, 17.3); dim = q(dim, drag ? 1 : 0, 13.4);
    const { along, across } = pillShape(still ? 0 : spd, still ? 0 : press);
    place(pill, pos, `scale(${r ? across : along},${r ? along : across})`);
    tabs.forEach((a, i) => a.style.setProperty('--k', Math.max(0, 1 - Math.abs(pos - i) * 1.25).toFixed(3)));
    was.style.opacity = dim; place(was, sel);
    tag.style.opacity = show.toFixed(3);
    const s = .7 + .3 * show;
    if (r) tag.style.transform = `translate(${-14 * (1 - show)}px,${spot(tpos).at + (spot(0).size - tag.offsetHeight) / 2}px) scale(${s})`;
    else { const c = spot(tpos); tag.style.transform = `translate(${c.at + c.size / 2 - tag.offsetWidth / 2}px,${36 * (1 - rise)}px) scale(${s})` }
    const page = $('.scr', app);
    peek.style.opacity = dim > .004 ? 1 : 0;
    icons.forEach((e, i) => { const d = i - pos; e.style.opacity = (dim * Math.max(0, 1 - Math.abs(d) * 1.5)).toFixed(3); e.style.transform = still ? '' : `translate${r ? 'Y' : 'X'}(${d * 130}px)` });
    if (page) { page.style.opacity = dim > .004 ? 1 - .94 * dim : ''; page.style.transform = dim > .004 && !still ? `translate${r ? 'Y' : 'X'}(${(sel - pos) * 14 * dim}px)` : '' }
    const moving = down || drag || Math.abs(aim - pos) > .002 || spd > .02 || Math.abs(show - (named >= 0 ? 1 : 0)) > .005 || Math.abs(rise - (named >= 0 ? 1 : 0)) > .005 || dim > .004 || press > .005;
    raf = moving ? requestAnimationFrame(frame) : 0;
  }
  const wake = () => { if (!raf) { last = 0; raf = requestAnimationFrame(frame) } };
  const rest = () => { aim = pos = tpos = sel; spd = 0; wake() };

  const finger = e => { const box = nav.getBoundingClientRect(), r = rail(), { at, step, size } = spot(0); return tabAt((r ? e.clientY - box.top : e.clientX - box.left), at + size / 2 - step / 2, step) };
  nav.addEventListener('pointerdown', e => {
    if (e.button) return;
    const x0 = e.clientX, y0 = e.clientY; down = true; moved = false; aim = sel = Math.round(sel); wake();
    // A press shows the name of the tab under the finger; the pill only leaves once the finger moves 5 px.
    const first = Math.round(finger(e)); if (first !== sel) aim = first;
    const move = m => { if (!moved && Math.hypot(m.clientX - x0, m.clientY - y0) > 5) { moved = drag = true; nav.classList.add('drag'); nav.setPointerCapture(e.pointerId) } if (drag) { aim = finger(m); wake() } };
    const up = m => {
      removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up);
      const i = Math.round(drag ? aim : first), was = drag; down = drag = false; nav.classList.remove('drag');
      if (m.type === 'pointercancel') { aim = sel; return wake() }
      aim = i; wake(); if (was) go(TABS[i][0]);
    };
    addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  });
  nav.addEventListener('pointermove', e => { if (!down && e.pointerType === 'mouse' && rail()) { const i = Math.round(finger(e)); if (i !== hover) { hover = i; wake() } } });
  nav.addEventListener('pointerleave', () => { if (hover >= 0) { hover = -1; wake() } });
  nav.addEventListener('contextmenu', e => e.preventDefault());
  nav.addEventListener('click', e => {
    const a = e.target.closest('a'); if (!a) return; e.preventDefault();
    if (moved) { moved = false; return }
    go(a.dataset.k);
  });
  new ResizeObserver(rest).observe(nav);

  return {
    nav,
    set(name, count, flush) {
      const i = TABS.findIndex(t => t[0] === name); app.dataset.at = name; nav.classList.toggle('flush', flush); app.classList.toggle('flush', flush);
      tabs.forEach((a, k) => { a.classList.toggle('on', k === i); if (k === i) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current') });
      const bd = $('.bd', nav); bd.hidden = !count; bd.textContent = count;
      tabs[1].setAttribute('aria-label', count ? `Queue, ${count} downloading` : 'Queue');
      if (i >= 0 && i !== sel) { sel = i; if (!down) { aim = i; wake() } }
      pill.hidden = i < 0; if (!raf) wake();
    },
  };
}
