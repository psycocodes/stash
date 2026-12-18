import '@fontsource-variable/geist'
import '@fontsource-variable/geist-mono'
import './style.css'
import gsap from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import Lenis from 'lenis'
import { ART, artUrl } from './art.js'
import { STICKERS, initStickers } from './stickers.js'

gsap.registerPlugin(ScrollTrigger)

const $ = (s, r = document) => r.querySelector(s)
const $$ = (s, r = document) => [...r.querySelectorAll(s)]
const params = new URLSearchParams(location.search)
// ?still previews the reduced-motion page, ?nogl the page without WebGL
const reduced = params.has('still') || location.hash === '#still' || matchMedia('(prefers-reduced-motion: reduce)').matches
const noGL = params.has('nogl') || location.hash === '#nogl'
const mobile = matchMedia('(max-width: 760px), (pointer: coarse)').matches
const seg = (t, a, b) => Math.min(Math.max((t - a) / (b - a), 0), 1)
const bg = (key, w, h) => `url("${artUrl(key, w, h)}")`
const FOLD_D = 'M0 12Q0 0 12 0H44Q50 0 54 4L60 10Q62 12 68 12H116Q128 12 128 24V72Q128 84 116 84H12Q0 84 0 72Z'
const SLEEVE_D = 'M4 52Q4 40 16 40H34Q40 40 44 44L50 50Q52 52 58 52H70Q76 52 78 50L84 44Q88 40 94 40H112Q124 40 124 52V96Q124 108 112 108H16Q4 108 4 96Z'

// ---------- pictures ----------
$$('[data-art]').forEach((el) => el.style.setProperty('--art', bg(el.dataset.art, 160, 120)))
$('.hero .poster').style.setProperty('--art', bg('swim', 1280, 800))
$('.queue .poster').style.setProperty('--art', bg('swim', 1280, 800))
$('.ph-video').style.setProperty('--art', bg('swim', 640, 400))
$$('.card .bg').forEach((el) => el.style.setProperty('--art', bg('swim', 640, 400)))

// ---------- building blocks ----------
function folderHTML({ name, tint, arts, big }) {
  return `<div class="fold${big ? ' big' : ''}" style="--tint:${tint}">
    <div class="f-glow"></div><div class="f-back"></div>
    ${arts.map((a, i) => `<div class="f-paper p${i + 1}" style="--art:${bg(a, 160, 120)}"></div>`).join('')}
    <div class="f-front"><div class="f-frost">${arts.map((a) => `<i style="--art:${bg(a, 160, 120)}"></i>`).join('')}</div><span class="f-name">${name}</span></div>
    <svg class="f-rim" viewBox="0 0 128 84" preserveAspectRatio="none" aria-hidden="true"><path d="${FOLD_D}"/></svg>
  </div>`
}
function sleeveHTML(key, { ext, round } = {}) {
  const a = ART[key]
  return `<div class="slv" style="--tint:${a.tint};--art:${bg(key, 200, 160)}">
    <div class="glow"></div><div class="cv${round ? ' round' : ''}"></div>
    <div class="fr"><div class="fz"><i></i></div></div>
    <svg class="rim" viewBox="0 0 128 110" aria-hidden="true"><path d="${SLEEVE_D}"/></svg>
    <span class="ext">${ext || a.ext}</span>
  </div>`
}
// pixel drawings in the logo's dot style
function pix(el, rows) {
  const p = 4.6
  el.innerHTML = rows.flatMap((row, r) => [...row].map((ch, c) => ch === '#' ? `<rect x="${1 + c * p}" y="${1 + r * p}" width="3.8" height="3.8" rx=".8" fill="currentColor"/>` : '')).join('')
}
const PIX = {
  'px-phone': ['.####.', '#....#', '#....#', '#....#', '#....#', '#....#', '#....#', '#..#.#', '.####.'],
  'px-site': ['..#####..', '.#..#..#.', '#..#.#..#', '#########', '#..#.#..#', '#########', '#..#.#..#', '.#..#..#.', '..#####..'],
  'px-laptop': ['.###########.', '.#.........#.', '.#.........#.', '.#.........#.', '.#.........#.', '.###########.', '#############', '.............', '.............'],
  'px-term': ['#############', '#...........#', '#.#.........#', '#..#........#', '#.#..###....#', '#...........#', '#...........#', '#############', '.............'],
}
Object.entries(PIX).forEach(([cls, rows]) => $$('.' + cls).forEach((el) => pix(el, rows)))

// page ring: the page is one download
const ringSvg = $('#pagering svg')
ringSvg.innerHTML = Array.from({ length: 24 }, (_, i) => {
  const a = -Math.PI / 2 + (i / 24) * Math.PI * 2
  return `<circle cx="${32 + Math.cos(a) * 26}" cy="${32 + Math.sin(a) * 26}" r="2.6"/>`
}).join('')
const ringDots = $$('circle', ringSvg)
const ringNum = $('.pr-n')
function setPageRing(p) {
  const n = Math.round(p * 24)
  ringDots.forEach((d, i) => d.classList.toggle('on', i < n))
  ringNum.textContent = p >= 0.995 ? '100%' : Math.round(p * 100) + '%'
}

// shelf: folders then files, like the Vault
$('#shelf').innerHTML = [
  `<li class="folder-item">${folderHTML({ name: 'Music', tint: '#2fd6a0', arts: ['radio', 'studio'] })}<span class="fn">Music</span><span class="fm">24 items</span></li>`,
  `<li class="folder-item">${folderHTML({ name: 'Sunday drive', tint: '#ffc24a', arts: ['bus', 'roof', 'swim'] })}<span class="fn">Sunday drive</span><span class="fm">8 items</span></li>`,
  ...[['swim'], ['radio', { round: true }], ['forest'], ['snow'], ['studio', { round: true }], ['pasta', { ext: 'SRT' }]].map(([k, o]) => {
    const a = ART[k]
    const name = o && o.ext === 'SRT' ? 'Seven-minute pasta (English)' : a.title
    const meta = o && o.ext === 'SRT' ? '4 KB' : a.meta
    return `<li class="file">${sleeveHTML(k, o)}<span class="fn" title="${name}">${name}</span><span class="fm">${meta}</span></li>`
  }),
].join('')

// big folder for stickers, and the Vault fallback
$('#bigfold').outerHTML = folderHTML({ name: 'Weekend', tint: '#7fa8ff', arts: ['snow', 'forest', 'studio'], big: true }).replace('<div class="fold big"', '<div class="fold big" id="bigfold"')
initStickers({ desk: $('#desk'), fold: $('#bigfold'), tray: $('#tray'), live: $('#stk-live'), peelAll: $('#peel-all'), reduced })

// ---------- hero demo: the share card ----------
const card = $('#card')
const FMT = {
  default: { size: ['128', 'MB'], word: 'video', folder: 'Videos', kind: 'Video' },
  best: { size: ['212', 'MB'], word: 'video', folder: 'Videos', kind: 'Video' },
  small: { size: ['46', 'MB'], word: 'video', folder: 'Videos', kind: 'Video' },
  audio: { size: ['5.1', 'MB'], word: 'audio', folder: 'Music', kind: 'Audio' },
}
let pasted = null
function applyFormat() {
  const f = FMT[$('#fmt input:checked').value]
  $('.dl-t', card.parentElement).textContent = 'Stash ' + f.word
  $('#card-folder').textContent = f.folder
  if (pasted) {
    $('#card-l').textContent = 'Saves as'
    $('#card-n').innerHTML = f.word === 'audio' ? 'M4A' : 'MP4'
    $('#card-kind').textContent = f.kind
  } else {
    $('#card-l').textContent = 'Size'
    $('#card-n').innerHTML = `${f.size[0]}<span class="u">${f.size[1]}</span>`
    $('#card-kind').textContent = f.kind + (f.word === 'audio' ? ', 3:41' : ', 3:41')
  }
}
$('#fmt').addEventListener('change', () => { applyFormat(); tickStat() })

// the resolved number ticks through a few near-final values, like the app
let tickTimers = []
function tickStat() {
  tickTimers.forEach(clearTimeout)
  tickTimers = []
  if (pasted || reduced) return
  const f = FMT[$('#fmt input:checked').value]
  const final = parseFloat(f.size[0]), dec = f.size[0].includes('.') ? 1 : 0
  ;[0.11, -0.06, 0.035, -0.012, 0].forEach((j, i) => tickTimers.push(setTimeout(() => {
    $('#card-n').innerHTML = `${j ? (final * (1 + j)).toFixed(dec) : f.size[0]}<span class="u">${f.size[1]}</span>`
  }, 70 + i * 85)))
}
// the title and source rise in once the picture is there
function riseIn() {
  if (reduced) return
  gsap.fromTo([$('.tabt', card), $('#card-title')], { y: 12, opacity: 0 }, { y: 0, opacity: 1, duration: 0.45, stagger: 0.08, ease: 'power3.out', clearProps: 'transform,opacity' })
}

// a link anywhere in the text, with or without https://
const LINK = /\bhttps?:\/\/[^\s<>"']+|\b(?:[a-z0-9-]+\.)+[a-z]{2,}\/[^\s<>"']*/i
function titleFrom(u) {
  const part = decodeURIComponent(u.pathname.split('/').filter(Boolean).pop() || '').replace(/\.[a-z0-9]{2,4}$/i, '').replace(/[-_+]+/g, ' ').trim()
  if (!part || /^[a-z0-9]{6,}$/i.test(part.replace(/\s/g, ''))) return 'Something from ' + u.hostname.replace(/^www\./, '')
  return part.charAt(0).toUpperCase() + part.slice(1)
}
const keys = Object.keys(ART)
function develop(after) {
  card.dataset.phase = 'loading'
  card.setAttribute('aria-busy', 'true')
  $('#stash-btn').disabled = true
  const t1 = reduced ? 0 : 900
  setTimeout(() => {
    after()
    if (reduced) { card.dataset.phase = 'done'; finish(); return }
    card.dataset.phase = 'dev'
    riseIn()
    tickStat()
    gsap.fromTo(card, { '--r': '0px' }, { '--r': '6px', duration: 0.56, ease: 'power2.inOut', onComplete: () => { card.dataset.phase = 'done'; finish() } })
  }, t1)
  function finish() { card.setAttribute('aria-busy', 'false'); $('#stash-btn').disabled = false }
}
// play the reveal once when the page opens on the hero
if (!reduced && $('.hero').getBoundingClientRect().bottom > 0) document.fonts.ready.then(() => develop(applyFormat))

$('#paste').addEventListener('submit', (e) => {
  e.preventDefault()
  const text = $('#paste-in').value
  const m = text.match(LINK)
  $('.paste-err')?.remove()
  if (!m) {
    const p = document.createElement('p')
    p.className = 'paste-err'
    p.setAttribute('role', 'alert')
    p.textContent = "There's no link in that text. Paste something with a web address in it."
    $('#paste').append(p)
    return
  }
  let u
  try { u = new URL(/^https?:/i.test(m[0]) ? m[0] : 'https://' + m[0]) } catch { u = null }
  if (!u) return
  pasted = u
  const key = keys[[...u.href].reduce((h, ch) => (h * 31 + ch.charCodeAt(0)) >>> 0, 7) % keys.length]
  develop(() => {
    $('#card-site').textContent = u.hostname.replace(/^www\./, '')
    $('#card-title').textContent = titleFrom(u)
    $$('.bg', card).forEach((el) => el.style.setProperty('--art', bg(key, 640, 400)))
    applyFormat()
  })
})

const stashBtn = $('#stash-btn')
stashBtn.innerHTML = '<span class="dl-t">Stash video</span><span class="dots" aria-hidden="true"><i></i><i></i><i></i></span><span class="ok"><svg aria-hidden="true"><use href="#i-check"/></svg>Added</span>'
stashBtn.addEventListener('click', () => {
  if (stashBtn.classList.contains('busy')) return
  stashBtn.classList.add('busy')
  const note = $('#demo-note')
  setTimeout(() => {
    stashBtn.classList.replace('busy', 'done')
    note.textContent = `Added to Vault › ${$('#card-folder').textContent}. On your phone it would be downloading now; this page saved nothing.`
    flyToRing($('.card .th', card.parentElement))
    setTimeout(() => stashBtn.classList.remove('done'), 2600)
  }, reduced ? 0 : 800)
})
// the file flies into the page ring, the way the app's button flies into the status bar
function flyToRing(from) {
  const ring = $('#pagering')
  const a = from.getBoundingClientRect(), b = ring.getBoundingClientRect()
  if (reduced) { ring.classList.remove('got'); void ring.offsetWidth; ring.classList.add('got'); return }
  const f = document.createElement('div')
  f.className = 'flyer-cover'
  f.style.backgroundImage = getComputedStyle($('.bg', from)).getPropertyValue('--art')
  f.style.left = a.left + a.width / 2 - 32 + 'px'
  f.style.top = a.top + a.height / 2 - 24 + 'px'
  document.body.append(f)
  const dx = b.left + b.width / 2 - (a.left + a.width / 2), dy = b.top + b.height / 2 - (a.top + a.height / 2)
  f.animate([
    { transform: 'translate(0,0) scale(1.6) rotate(0)', opacity: 1 },
    { transform: `translate(${dx * 0.5}px, ${dy * 0.5 - 120}px) scale(1.1) rotate(-8deg)`, opacity: 1, offset: 0.5 },
    { transform: `translate(${dx}px, ${dy}px) scale(.2) rotate(-14deg)`, opacity: 0.2 },
  ], { duration: 900, easing: 'cubic-bezier(.5,0,.3,1)' }).onfinish = () => { f.remove(); ring.classList.remove('got'); void ring.offsetWidth; ring.classList.add('got') }
}

// ---------- music: playlist in, album out ----------
const MIX = [['bus', 'Coast road'], ['roof', 'Tunnel lights'], ['swim', 'Low tide'], ['forest', 'Hills, part two'], ['snow', 'White noise'], ['pasta', 'Last exit'], ['studio', 'Long bridge'], ['radio', 'Home stretch']]
$('#mix-grid').innerHTML = MIX.map(([k, n]) => `<li>${sleeveHTML(k, { ext: 'MP4' })}<span class="fn">${n}</span></li>`).join('')
let mixTouched = false
function setMix(mode, animate = true) {
  const mix = $('#mix')
  if (mix.dataset.m === mode) return
  mix.dataset.m = mode
  const audio = mode === 'audio'
  $('#mix-count').textContent = audio ? '8 tracks' : '8 videos'
  $('#mix-btn').textContent = audio ? 'Stash 8 tracks' : 'Stash 8 videos'
  $(`#mixmode input[value="${mode}"]`).checked = true
  $$('#mix-grid li').forEach((li, i) => {
    const cv = $('.cv', li), ext = $('.ext', li)
    const swap = () => { cv.classList.toggle('round', audio); ext.textContent = audio ? 'M4A' : 'MP4'; li.querySelector('.slv').style.setProperty('--tint', audio ? '#2fd6a0' : ART[MIX[i][0]].tint) }
    if (!animate || reduced) return swap()
    gsap.timeline({ delay: i * 0.06 })
      .to(cv, { rotateY: 90, y: -18, duration: 0.22, ease: 'power2.in' })
      .add(swap)
      .to(cv, { rotateY: 0, y: 0, duration: 0.36, ease: 'back.out(1.6)' })
  })
}
$('#mixmode').addEventListener('change', (e) => { mixTouched = true; setMix(e.target.value) })

// ---------- close: the big Stash button ----------
const mega = $('#mega')
mega.addEventListener('click', () => {
  if (mega.dataset.state) return
  const live = $('#get-live')
  if (reduced) {
    live.textContent = "The test build isn't public yet. This button will link to it."
    return
  }
  mega.dataset.state = 'busy'
  gsap.timeline({ onComplete: () => { delete mega.dataset.state } })
    .to('.mega-t', { opacity: 0, y: -20, duration: 0.18 })
    .to('.mega-dots', { opacity: 1, duration: 0.1 }, '<0.1')
    .fromTo('.mega-dots i', { scale: 0.4 }, { scale: 1, duration: 0.3, stagger: 0.1, repeat: 1, yoyo: true })
    .to('.mega-dots', { opacity: 0, duration: 0.12 })
    .fromTo('.mega-ok', { opacity: 0, scale: 0.8 }, { opacity: 1, scale: 1, duration: 0.3, ease: 'back.out(2)' })
    .add(() => { live.textContent = "The test build isn't public yet. This button will link to it." })
    .to('.mega-ok', { opacity: 0, duration: 0.2, delay: 1.6 })
    .to('.mega-t', { opacity: 1, y: 0, duration: 0.3 })
})

// ---------- nav ----------
const nav = $('#nav')
const navSolid = () => nav.classList.toggle('solid', window.scrollY > 40)
addEventListener('scroll', navSolid, { passive: true })
navSolid()

// ---------- motion ----------
const state = { mode: 'hero', morph: 0, fill: 0, collapse: 0, vault: 0, ring: null, folderAt: null }

function staticScenes() {
  // reduced motion or no WebGL: show the finished states
  $('.queue .poster').innerHTML = (() => {
    let s = ''
    for (let k = 0; k < 5; k++) {
      const r = 150 + k * 11, n = Math.floor((Math.PI * 2 * r) / 11)
      for (let j = 0; j < n; j++) { const a = -Math.PI / 2 + (j / n) * Math.PI * 2; s += `<circle data-a="${(j / n).toFixed(4)}" cx="${(Math.cos(a) * r).toFixed(1)}" cy="${(Math.sin(a) * r).toFixed(1)}" r="3.3"/>` }
    }
    return `<svg class="ring-static" viewBox="-220 -220 440 440" aria-hidden="true">${s}</svg>`
  })()
  $('.queue .poster').style.removeProperty('--art')
  staticRing = $$('.ring-static circle').map((c) => [c, +c.dataset.a])
  if (reduced) {
    paintStaticRing(1)
    $('#rr-n').textContent = '100'
    $('#rr-t').textContent = 'Added to Vault › Videos'
    $('.ring-read').classList.add('done')
  }
  $('.vault .poster').innerHTML = folderHTML({ name: 'Videos', tint: '#ff8a5c', arts: ['swim', 'radio', 'roof'], big: true })
  $('.crumb').style.opacity = 1
}

let staticRing = null
function paintStaticRing(p) { if (staticRing) staticRing.forEach(([c, a]) => c.classList.toggle('on', a < p)) }

if (reduced) {
  staticScenes()
  document.documentElement.classList.add('still')
  ScrollTrigger.create({ start: 0, end: 'max', onUpdate: (s) => setPageRing(s.progress) })
} else {
  const lenis = new Lenis({ autoRaf: false, anchors: true })
  window.__lenis = lenis
  lenis.on('scroll', ScrollTrigger.update)
  gsap.ticker.add((t) => lenis.raf(t * 1000))
  gsap.ticker.lagSmoothing(0)
  ScrollTrigger.create({ start: 0, end: 'max', onUpdate: (s) => setPageRing(s.progress) })

  flowScene()
  queueScene()
  vaultScene()
  ScrollTrigger.create({ trigger: '#music', start: 'top 55%', once: true, onEnter: () => setTimeout(() => !mixTouched && setMix('audio'), 700) })
  if (noGL) staticScenes()
  else loadGL()
}

function offsetIn(el, root) {
  let x = el.offsetWidth / 2, y = el.offsetHeight / 2
  while (el && el !== root) { x += el.offsetLeft; y += el.offsetTop; el = el.offsetParent }
  return { x, y }
}

function flowScene() {
  const phone = $('#phone')
  const fitPhone = () => {
    if (innerWidth > 960) return phone.style.removeProperty('--phs')
    const top = $('.flow-copy').getBoundingClientRect().height + 100
    phone.style.setProperty('--phs', Math.min(0.9, (innerHeight - top - 12) / 660).toFixed(3))
  }
  fitPhone()
  addEventListener('resize', fitPhone)
  const tap = $('#tap'), flyer = $('#flyer'), mini = $('.card.mini'), pill = $('#ph-pill')
  const steps = $$('#steps li')
  const P = (sel) => offsetIn($(sel, phone), phone)
  const pos = () => ({ share: P('.ph-share'), stash: { x: P('.ph-stash i').x, y: P('.ph-stash i').y - $('.ph-chooser').offsetHeight * 0 }, dl: P('.ph-dl'), pill: P('.ph-pill') })
  let pp = pos()
  const tl = gsap.timeline({ defaults: { ease: 'power2.inOut', duration: 0.5 }, paused: true })
  tl.set(tap, { x: () => pp.share.x, y: () => pp.share.y }, 0)
    .to(tap, { opacity: 1, scale: 1, duration: 0.3 }, 0.2)
    .fromTo(tap, { scale: 1 }, { scale: 0.7, duration: 0.2, yoyo: true, repeat: 1 }, 0.5)
    .to('.ph-scrim', { opacity: 0.55, duration: 0.6 }, 0.8)
    .to('.ph-chooser', { yPercent: -105, duration: 0.7, ease: 'power3.out' }, 0.8)
    .to(tap, { x: () => pp.stash.x, y: () => pp.stash.y, duration: 0.6 }, 1.5)
    .fromTo(tap, { scale: 1 }, { scale: 0.7, duration: 0.2, yoyo: true, repeat: 1 }, 2.1)
    .to('.ph-chooser', { yPercent: 0, duration: 0.5, ease: 'power2.in' }, 2.5)
    .to(tap, { opacity: 0, duration: 0.2 }, 2.5)
    .to('.ph-sheet', { yPercent: -105, duration: 0.7, ease: 'power3.out' }, 2.8)
    .fromTo(mini, { '--r': '0px' }, { '--r': '6px', duration: 0.8, ease: 'none' }, 4.2)
    .to(tap, { x: () => pp.dl.x, y: () => pp.dl.y + ($('.ph-sheet').offsetTop ? 0 : 0), opacity: 1, duration: 0.5 }, 5.2)
    .fromTo(tap, { scale: 1 }, { scale: 0.7, duration: 0.2, yoyo: true, repeat: 1 }, 5.8)
    .to('.ph-dl .w-a', { opacity: 0, duration: 0.2 }, 6.1)
    .to('.ph-dl .w-b', { opacity: 1, duration: 0.2 }, 6.2)
    .to('.ph-dl .w-b', { opacity: 0, duration: 0.2 }, 6.9)
    .to('.ph-dl .w-c', { opacity: 1, duration: 0.25 }, 7.0)
    .to(tap, { opacity: 0, duration: 0.2 }, 6.3)
    .set(flyer, { x: () => pp.dl.x, y: () => pp.dl.y }, 7.5)
    .to(flyer, { opacity: 1, duration: 0.1 }, 7.6)
    .to('.ph-sheet', { yPercent: 0, duration: 0.6, ease: 'power2.in' }, 7.7)
    .to('.ph-scrim', { opacity: 0, duration: 0.6 }, 7.8)
    .to(flyer, { x: () => pp.pill.x, y: () => pp.pill.y, scale: 0.6, duration: 0.7, ease: 'power3.inOut' }, 7.7)
    .to(pill, { opacity: 1, scale: 1, duration: 0.3, ease: 'back.out(2)' }, 8.3)
    .to(flyer, { opacity: 0, duration: 0.1 }, 8.35)
    .fromTo(pill, { '--pp': 0 }, { '--pp': 0.36, duration: 1.4, ease: 'none' }, 8.6)
    .to({}, { duration: 0.1 }, 9.9)
  // the sheet and the tap target sit inside a sheet that moves; measure once it is up
  const D = tl.duration()
  ScrollTrigger.create({
    trigger: '.flow .pin', pin: true, start: 'top top', end: () => '+=' + innerHeight * 2.6, scrub: 0.6, animation: tl,
    invalidateOnRefresh: true,
    onRefresh: () => { pp = pos(); const sh = $('.ph-sheet'); pp.dl = { x: pp.dl.x, y: pp.dl.y }; void sh },
    onUpdate: (s) => {
      const t = s.progress * D
      mini.dataset.phase = t < 4.2 ? 'loading' : t < 5.0 ? 'dev' : 'done'
      const on = t < 2.6 ? 0 : t < 7.6 ? 1 : 2
      steps.forEach((li, i) => li.classList.toggle('on', i === on))
      $('b', pill).textContent = Math.round(4 + 32 * seg(t, 8.6, 10)) + '%'
    },
  })
}

function queueScene() {
  const n = $('#rr-n'), t = $('#rr-t'), read = $('.ring-read')
  const rows = $$('.qrows .ht')
  ScrollTrigger.create({
    trigger: '.queue .pin', pin: true, start: 'top top', end: () => '+=' + innerHeight * 2.4,
    onUpdate: (s) => {
      const p = s.progress
      state.morph = seg(p, 0.02, 0.3)
      state.fill = seg(p, 0.32, 0.8)
      state.collapse = seg(p, 0.85, 1)
      const pct = Math.round(state.fill * 100)
      n.textContent = pct
      read.style.opacity = seg(p, 0.18, 0.3) * (1 - seg(p, 0.84, 0.9))
      read.classList.toggle('done', pct === 100)
      paintStaticRing(state.fill)
      t.textContent = pct === 0 ? 'Reading the link' : pct < 78 ? `Downloading, ${Math.round(128 * state.fill)} of 128 MB` : pct < 96 ? 'Joining picture and sound' : 'Saving to Vault › Videos'
      rows[0].style.setProperty('--p', (0.62 + 0.3 * p).toFixed(3))
      rows[1].style.setProperty('--p', (0.28 + 0.4 * p).toFixed(3))
    },
  })
}

function vaultScene() {
  const crumb = $('.crumb')
  ScrollTrigger.create({
    trigger: '.vault .pin', pin: true, start: 'top top', end: () => '+=' + innerHeight * 2,
    onUpdate: (s) => {
      state.vault = s.progress
      crumb.style.opacity = seg(s.progress, 0.84, 0.95)
    },
  })
}

async function loadGL() {
  let gl
  try {
    const { startGL } = await import('./gl.js')
    const pick = (id) => STICKERS.find((s) => s.id === id).svg
    gl = startGL({ state, mobile, stickers: [{ svg: pick('star'), size: 28, x: 34, y: -2, r: -0.25 }, { svg: pick('phones'), size: 26, x: -38, y: -22, r: 0.18 }] })
  } catch (err) {
    staticScenes()
    return
  }
  const canvas = gl.canvas
  let dead = false
  // if the graphics context goes, fall back to the still scenes and keep the page working
  function fail() {
    if (dead) return
    dead = true
    gsap.ticker.remove(tick)
    canvas.style.display = 'none'
    $$('.stage').forEach((s) => s.classList.remove('gl'))
    $('.queue').style.removeProperty('--rx')
    $('.queue').style.removeProperty('--ry')
    staticScenes()
    paintStaticRing(state.fill)
  }
  canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); fail() })
  document.body.prepend(canvas)
  gl.layout()
  $$('.stage').forEach((s) => s.classList.add('gl'))
  const hero = $('.hero'), queue = $('.queue'), vaultPin = $('.vault .pin')
  const place = () => {
    if (!state.ring) return
    queue.style.setProperty('--rx', state.ring.x + 'px')
    queue.style.setProperty('--ry', state.ring.y + 'px')
    $('.vault').style.setProperty('--fx', state.ring.x + 'px')
  }
  state.onLayout = place
  place()
  let shown = true
  const tick = (time) => {
    const H = innerHeight
    const vs = vaultPin.parentElement.getBoundingClientRect()
    const qs = queue.getBoundingClientRect()
    const hs = hero.getBoundingClientRect()
    let mode = 'off'
    if (vs.top <= 1 && vs.bottom > 0) mode = 'vault'
    else if (qs.top < H && vs.top > 1) mode = 'queue'
    else if (hs.bottom > 0) mode = 'hero'
    if (mode === 'off') {
      if (shown) { canvas.style.visibility = 'hidden'; shown = false }
      return
    }
    if (!shown) { canvas.style.visibility = 'visible'; shown = true }
    state.mode = mode
    if (mode === 'hero') { state.morph = 0; state.fill = 0; state.collapse = 0 }
    if (mode === 'vault') { state.morph = 1; state.fill = 1; state.collapse = 1 }
    try { gl.frame(time) } catch (err) { fail() }
  }
  gsap.ticker.add(tick)
  document.fonts.ready.then(() => ScrollTrigger.refresh())
}
