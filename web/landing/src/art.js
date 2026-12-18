// Stand-in pictures, drawn in code so the page ships no third-party media.
// Every title here is invented.

export const ART = {
  swim: { title: 'Morning swim, east beach', kind: 'Video', ext: 'MP4', meta: '128 MB · 3:41', tint: '#ff8a5c' },
  bus: { title: 'Night bus, window seat', kind: 'Video', ext: 'MP4', meta: '64 MB · 2:05', tint: '#ffc24a' },
  roof: { title: 'Rooftop timelapse', kind: 'Video', ext: 'MP4', meta: '212 MB · 6:30', tint: '#a58bff' },
  radio: { title: 'Kitchen radio, side B', kind: 'Audio', ext: 'M4A', meta: '38 MB · 41:20', tint: '#2fd6a0' },
  pasta: { title: 'Seven-minute pasta', kind: 'Video', ext: 'MP4', meta: '47 MB · 7:02', tint: '#ffd36e' },
  forest: { title: 'Forest walk in the rain', kind: 'Photo', ext: 'JPG', meta: '4.1 MB', tint: '#5fd38a' },
  snow: { title: 'Snow day loop', kind: 'GIF', ext: 'GIF', meta: '3.8 MB', tint: '#9cc8ff' },
  studio: { title: 'Studio session, take four', kind: 'Audio', ext: 'M4A', meta: '22 MB · 4:12', tint: '#ff7ab8' },
}

const TAU = Math.PI * 2

// Small seeded random so every render of a picture matches.
function rng(seed) {
  let s = seed >>> 0
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296)
}

function sky(c, w, h, stops) {
  const g = c.createLinearGradient(0, 0, 0, h)
  stops.forEach(([o, col]) => g.addColorStop(o, col))
  c.fillStyle = g
  c.fillRect(0, 0, w, h)
}

const PAINT = {
  swim(c, w, h) {
    sky(c, w, h, [[0, '#2b3a67'], [0.42, '#f08a6a'], [0.56, '#ffd2a0'], [0.57, '#1d4e7a'], [1, '#0d2238']])
    c.fillStyle = '#fff1c9'
    c.beginPath(); c.arc(w * 0.62, h * 0.5, h * 0.11, 0, TAU); c.fill()
    const r = rng(7)
    c.strokeStyle = 'rgba(255,214,170,.55)'
    for (let i = 0; i < 26; i++) {
      const y = h * (0.6 + r() * 0.38), x = w * (0.3 + r() * 0.6), l = w * (0.04 + r() * 0.12)
      c.lineWidth = 1 + r() * h * 0.008
      c.beginPath(); c.moveTo(x, y); c.lineTo(x + l, y); c.stroke()
    }
    c.fillStyle = '#0b1626'
    c.beginPath(); c.moveTo(0, h * 0.58); c.quadraticCurveTo(w * 0.18, h * 0.47, w * 0.36, h * 0.57); c.lineTo(0, h * 0.6); c.fill()
  },
  bus(c, w, h) {
    sky(c, w, h, [[0, '#0b1020'], [1, '#1a1430']])
    const r = rng(11)
    const cols = ['#ffc24a', '#ff6a4a', '#ffe28a', '#7fb2ff', '#ff9a3c']
    for (let i = 0; i < 34; i++) {
      c.globalAlpha = 0.25 + r() * 0.6
      c.fillStyle = cols[i % cols.length]
      c.beginPath(); c.arc(r() * w, h * (0.25 + r() * 0.5), h * (0.03 + r() * 0.1), 0, TAU); c.fill()
    }
    c.globalAlpha = 1
    c.fillStyle = '#05070d'
    c.fillRect(0, 0, w, h * 0.16); c.fillRect(0, h * 0.84, w, h * 0.16)
    c.fillRect(w * 0.48, 0, w * 0.03, h)
  },
  roof(c, w, h) {
    sky(c, w, h, [[0, '#1b1440'], [0.55, '#7a4fd0'], [0.8, '#ff9aa8'], [1, '#ffd0a8']])
    const r = rng(5)
    c.fillStyle = '#fff'
    for (let i = 0; i < 40; i++) { c.globalAlpha = r() * 0.8; c.fillRect(r() * w, r() * h * 0.45, 1.6, 1.6) }
    c.globalAlpha = 1
    c.fillStyle = '#120c22'
    let x = 0
    while (x < w) {
      const bw = w * (0.06 + r() * 0.1), bh = h * (0.18 + r() * 0.42)
      c.fillRect(x, h - bh, bw, bh)
      c.fillStyle = '#ffd98a'
      for (let k = 0; k < 6; k++) if (r() > 0.55) c.fillRect(x + bw * (0.2 + r() * 0.6), h - bh * (0.2 + r() * 0.7), 2, 3)
      c.fillStyle = '#120c22'
      x += bw + 2
    }
  },
  radio(c, w, h) {
    sky(c, w, h, [[0, '#1a6fb0'], [1, '#2fd6a0']])
    const cx = w * 0.5, cy = h * 0.52, R = Math.min(w, h) * 0.38
    c.fillStyle = '#0d1418'
    c.beginPath(); c.arc(cx, cy, R, 0, TAU); c.fill()
    c.strokeStyle = 'rgba(255,255,255,.12)'
    for (let i = 1; i < 9; i++) { c.lineWidth = 1; c.beginPath(); c.arc(cx, cy, R * (0.3 + i * 0.08), 0, TAU); c.stroke() }
    c.fillStyle = '#ffd36e'
    c.beginPath(); c.arc(cx, cy, R * 0.28, 0, TAU); c.fill()
    c.fillStyle = '#0d1418'
    c.beginPath(); c.arc(cx, cy, R * 0.04, 0, TAU); c.fill()
  },
  pasta(c, w, h) {
    sky(c, w, h, [[0, '#ffcf5a'], [1, '#ff8f3a']])
    const r = rng(3)
    c.lineCap = 'round'
    for (let i = 0; i < 16; i++) {
      c.strokeStyle = i % 4 ? '#fff4d6' : '#e2492f'
      c.lineWidth = h * (0.018 + r() * 0.02)
      c.beginPath()
      let x = w * (0.1 + r() * 0.2), y = h * (0.15 + r() * 0.7)
      c.moveTo(x, y)
      for (let k = 0; k < 3; k++) {
        const nx = x + w * (0.15 + r() * 0.2), ny = h * (0.1 + r() * 0.8)
        c.quadraticCurveTo((x + nx) / 2, ny + (r() - 0.5) * h * 0.6, nx, ny)
        x = nx; y = ny
      }
      c.stroke()
    }
  },
  forest(c, w, h) {
    sky(c, w, h, [[0, '#cfe8d8'], [1, '#8fbf9f']])
    const r = rng(19)
    const greens = ['#1f5a3a', '#2f7a4c', '#173f2a', '#3f9a5e']
    for (let i = 0; i < 22; i++) {
      c.fillStyle = greens[i % 4]
      const x = r() * w, bh = h * (0.35 + r() * 0.6), bw = w * (0.08 + r() * 0.1)
      c.beginPath(); c.moveTo(x, h - bh); c.lineTo(x + bw, h); c.lineTo(x - bw, h); c.fill()
    }
    c.strokeStyle = 'rgba(255,255,255,.35)'
    c.lineWidth = 1
    for (let i = 0; i < 50; i++) { const x = r() * w, y = r() * h; c.beginPath(); c.moveTo(x, y); c.lineTo(x - 3, y + 10); c.stroke() }
  },
  snow(c, w, h) {
    sky(c, w, h, [[0, '#6c8fd6'], [1, '#d8e6ff']])
    c.fillStyle = '#f4f8ff'
    c.beginPath(); c.moveTo(0, h * 0.72); c.quadraticCurveTo(w * 0.5, h * 0.55, w, h * 0.75); c.lineTo(w, h); c.lineTo(0, h); c.fill()
    const r = rng(23)
    for (let i = 0; i < 70; i++) { c.globalAlpha = 0.5 + r() * 0.5; c.beginPath(); c.arc(r() * w, r() * h, 1 + r() * h * 0.012, 0, TAU); c.fill() }
    c.globalAlpha = 1
  },
  studio(c, w, h) {
    sky(c, w, h, [[0, '#3a1450'], [1, '#ff5a9e']])
    const r = rng(29), n = 28, bw = w / n
    c.fillStyle = 'rgba(255,240,250,.9)'
    for (let i = 0; i < n; i++) {
      const bh = h * (0.08 + Math.abs(Math.sin(i * 0.7)) * 0.4 + r() * 0.12)
      c.fillRect(i * bw + bw * 0.25, h * 0.55 - bh / 2, bw * 0.5, bh)
    }
  },
}

const cache = new Map()

/** Paint a stand-in picture into a canvas of the given size. */
export function paint(key, w = 480, h = 360) {
  const id = key + w + 'x' + h
  if (cache.has(id)) return cache.get(id)
  const cv = document.createElement('canvas')
  cv.width = w; cv.height = h
  PAINT[key](cv.getContext('2d'), w, h)
  cache.set(id, cv)
  return cv
}

const urls = new Map()
/** Same picture as a data URL for CSS backgrounds and <img>. */
export function artUrl(key, w = 360, h = 270) {
  const id = key + w + 'x' + h
  if (!urls.has(id)) urls.set(id, paint(key, w, h).toDataURL('image/jpeg', 0.86))
  return urls.get(id)
}
