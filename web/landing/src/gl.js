// One WebGL canvas for the hero, the queue ring and the Vault folder.
// Units are CSS pixels at z = 0, so DOM labels and GL shapes share coordinates.
import * as THREE from 'three'
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js'
import { paint, ART } from './art.js'

const VERT = /* glsl */ `
attribute vec2 aGrid; attribute vec2 aUv; attribute vec2 aRing; attribute float aAng; attribute vec2 aCover; attribute float aRnd;
uniform float uTime, uMorph, uFill, uCollapse, uDpr, uSize, uFade, uAspect, uPOn;
uniform vec2 uPointer, uCenter;
varying vec3 vCol; varying float vA;

vec3 picture(vec2 uv, float t) {
  float hz = 0.34;
  vec2 sp = vec2(0.6, 0.53);
  vec2 dd = (uv - sp) * vec2(uAspect, 1.0);
  float sd = length(dd);
  float sy = clamp((uv.y - hz) / (1.0 - hz), 0.0, 1.0);
  vec3 sky = mix(vec3(1.0, 0.80, 0.58), vec3(0.93, 0.50, 0.40), smoothstep(0.0, 0.3, sy));
  sky = mix(sky, vec3(0.20, 0.20, 0.42), smoothstep(0.25, 0.75, sy));
  sky = mix(sky, vec3(0.07, 0.08, 0.18), smoothstep(0.7, 1.0, sy));
  sky += vec3(1.0, 0.62, 0.38) * 0.45 * exp(-sd * 5.0);
  sky = mix(sky, vec3(1.0, 0.95, 0.80), smoothstep(0.10, 0.092, sd));
  float wy = uv.y / hz;
  vec3 water = mix(vec3(0.03, 0.09, 0.16), vec3(0.12, 0.30, 0.45), wy);
  float rip = sin(uv.y * 150.0 + t * 1.4 + sin(uv.x * 16.0 + t * 0.7) * 2.2);
  float lane = exp(-pow((uv.x - sp.x) * uAspect * 4.5, 2.0));
  water += vec3(1.0, 0.76, 0.52) * lane * smoothstep(0.1, 1.0, rip) * (0.3 + 0.7 * wy);
  water += vec3(0.95, 0.62, 0.5) * 0.10 * smoothstep(0.7, 1.0, sin(uv.x * 70.0 + uv.y * 210.0 + t * 1.8));
  vec3 c = uv.y > hz ? sky : water;
  // headland on the left keeps the headline area dark
  float land = hz + 0.30 * smoothstep(0.5, 0.0, uv.x) + 0.025 * sin(uv.x * 23.0) * smoothstep(0.5, 0.1, uv.x);
  if (uv.y > hz && uv.y < land) c = vec3(0.035, 0.05, 0.09);
  // a swimmer in the sun's lane
  vec2 sw = (uv - vec2(0.58 + 0.01 * sin(t * 0.4), 0.22)) * vec2(uAspect, 1.0);
  c = mix(c, vec3(0.02, 0.04, 0.07), smoothstep(0.016, 0.012, length(sw)));
  return c;
}

void main() {
  vec3 pic = picture(aUv, uTime);
  float lum = dot(pic, vec3(0.299, 0.587, 0.114));
  float m = smoothstep(0.0, 1.0, clamp(uMorph * 1.7 - aRnd * 0.7, 0.0, 1.0));
  float c = smoothstep(0.0, 1.0, clamp(uCollapse * 1.7 - aRnd * 0.7, 0.0, 1.0));
  vec2 p = mix(aGrid, aRing, m);
  // the dots swirl a little on the way in
  vec2 rel = p - uCenter;
  float fl = m * (1.0 - m) * 4.0;
  p += vec2(-rel.y, rel.x) * 0.28 * fl;
  p = mix(p, aCover, c);
  vec2 d = p - uPointer;
  float dist = length(d);
  float inf = uPOn * (1.0 - m) * smoothstep(170.0, 0.0, dist);
  p += d / max(dist, 1.0) * inf * 16.0;
  float lit = step(aAng, uFill);
  float head = smoothstep(0.03, 0.0, abs(aAng - uFill)) * step(0.001, uFill) * (1.0 - step(0.999, uFill));
  float gridS = uSize * (0.16 + 0.84 * pow(lum, 0.85)) * (1.0 + inf * 0.9);
  float ringS = uSize * mix(0.38, 0.66, lit) * (1.0 + head * 0.5);
  float coverS = uSize * 0.42 * (0.4 + 0.6 * lum);
  float size = mix(mix(gridS, ringS, m), coverS, c);
  vec3 ringC = mix(vec3(0.2), vec3(0.95, 0.95, 0.94), lit);
  vCol = mix(mix(pic, ringC, m), pic, c);
  vA = uFade;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 0.0, 1.0);
  gl_PointSize = size * uDpr;
}`

const FRAG = /* glsl */ `
varying vec3 vCol; varying float vA;
void main() {
  float d = length(gl_PointCoord - 0.5);
  float a = smoothstep(0.5, 0.40, d);
  if (a < 0.02) discard;
  gl_FragColor = vec4(vCol, a * vA);
}`

// the app's folder front: a raised tab on the left (128 x 84)
function foldShape() {
  const s = new THREE.Shape()
  const P = (x, y) => [x - 64, 42 - y]
  s.moveTo(...P(0, 12))
  s.quadraticCurveTo(...P(0, 0), ...P(12, 0))
  s.lineTo(...P(44, 0))
  s.quadraticCurveTo(...P(50, 0), ...P(54, 4))
  s.lineTo(...P(60, 10))
  s.quadraticCurveTo(...P(62, 12), ...P(68, 12))
  s.lineTo(...P(116, 12))
  s.quadraticCurveTo(...P(128, 12), ...P(128, 24))
  s.lineTo(...P(128, 72))
  s.quadraticCurveTo(...P(128, 84), ...P(116, 84))
  s.lineTo(...P(12, 84))
  s.quadraticCurveTo(...P(0, 84), ...P(0, 72))
  s.closePath()
  return s
}

function roundRect(w, h, r) {
  const s = new THREE.Shape()
  s.moveTo(-w / 2 + r, -h / 2)
  s.lineTo(w / 2 - r, -h / 2); s.quadraticCurveTo(w / 2, -h / 2, w / 2, -h / 2 + r)
  s.lineTo(w / 2, h / 2 - r); s.quadraticCurveTo(w / 2, h / 2, w / 2 - r, h / 2)
  s.lineTo(-w / 2 + r, h / 2); s.quadraticCurveTo(-w / 2, h / 2, -w / 2, h / 2 - r)
  s.lineTo(-w / 2, -h / 2 + r); s.quadraticCurveTo(-w / 2, -h / 2, -w / 2 + r, -h / 2)
  return s
}

// a cover: picture with the app's white print edge and rounded corners
function coverTexture(key) {
  const W = 256, H = 200, b = 10, r = 22
  const cv = document.createElement('canvas')
  cv.width = W; cv.height = H
  const c = cv.getContext('2d')
  c.fillStyle = '#f2f2f0'
  c.beginPath(); c.roundRect(0, 0, W, H, r); c.fill()
  c.save(); c.beginPath(); c.roundRect(b, b, W - 2 * b, H - 2 * b, r - b); c.clip()
  c.drawImage(paint(key, 240, 180), b, b, W - 2 * b, H - 2 * b)
  c.restore()
  const t = new THREE.CanvasTexture(cv)
  t.colorSpace = THREE.SRGBColorSpace
  t.anisotropy = 4
  return t
}

function labelTexture(text) {
  const cv = document.createElement('canvas')
  cv.width = 512; cv.height = 64
  const c = cv.getContext('2d')
  c.font = '600 30px "Geist Mono Variable", monospace'
  c.letterSpacing = '9px'
  c.fillStyle = 'rgba(255,255,255,.55)'
  c.fillText(text, 4, 44)
  c.fillStyle = 'rgba(30,34,48,.55)'
  c.fillText(text, 4, 42)
  const t = new THREE.CanvasTexture(cv)
  t.colorSpace = THREE.SRGBColorSpace
  return t
}

function glowTexture(hex) {
  const cv = document.createElement('canvas')
  cv.width = cv.height = 128
  const c = cv.getContext('2d')
  const g = c.createRadialGradient(64, 64, 0, 64, 64, 64)
  g.addColorStop(0, hex); g.addColorStop(1, 'rgba(0,0,0,0)')
  c.fillStyle = g; c.fillRect(0, 0, 128, 128)
  return new THREE.CanvasTexture(cv)
}

async function svgTexture(svg, px = 160) {
  const img = new Image()
  img.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg)
  await img.decode()
  const cv = document.createElement('canvas')
  cv.width = cv.height = px
  const c = cv.getContext('2d')
  const pad = px * 0.1, s = px - pad * 2
  // die-cut white border, the same trick the app uses with drop-shadow
  c.filter = 'drop-shadow(5px 0 0 #fff) drop-shadow(-5px 0 0 #fff) drop-shadow(0 5px 0 #fff) drop-shadow(0 -5px 0 #fff) drop-shadow(0 6px 6px rgba(0,0,0,.35))'
  c.drawImage(img, pad, pad, s, s)
  const t = new THREE.CanvasTexture(cv)
  t.colorSpace = THREE.SRGBColorSpace
  return t
}

export function startGL({ state, mobile, stickers }) {
  const canvas = document.createElement('canvas')
  canvas.className = 'glcanvas'
  canvas.setAttribute('aria-hidden', 'true')
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: !mobile, alpha: true, powerPreference: 'high-performance' })
  if (!renderer.capabilities.isWebGL2) throw new Error('webgl2 missing')
  const dpr = Math.min(window.devicePixelRatio || 1, mobile ? 1 : 1.5)
  renderer.setPixelRatio(dpr)
  renderer.setClearColor(0x000000, 0)
  renderer.toneMapping = THREE.ACESFilmicToneMapping
  renderer.toneMappingExposure = 1.05
  if ('transmissionResolutionScale' in renderer) renderer.transmissionResolutionScale = 0.5

  const camera = new THREE.PerspectiveCamera(35, 1, 10, 6000)
  const scene = new THREE.Scene()
  const pmrem = new THREE.PMREMGenerator(renderer)
  scene.environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture

  // ---------- dots ----------
  const uniforms = {
    uTime: { value: 0 }, uMorph: { value: 0 }, uFill: { value: 0 }, uCollapse: { value: 0 },
    uDpr: { value: dpr }, uSize: { value: 10 }, uFade: { value: 1 }, uAspect: { value: 1.6 },
    uPOn: { value: 0 }, uPointer: { value: new THREE.Vector2(9999, 9999) }, uCenter: { value: new THREE.Vector2() },
  }
  const dotMat = new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: FRAG, uniforms, transparent: true, depthWrite: false, depthTest: false })
  let dots = null

  // ---------- folder ----------
  const tint = new THREE.Color('#ff8a5c')
  const folder = new THREE.Group()
  const hinge = new THREE.Group() // front pivots on its bottom edge
  const back = new THREE.Mesh(
    new THREE.ExtrudeGeometry(roundRect(120, 92, 12), { depth: 3, bevelEnabled: false }),
    new THREE.MeshStandardMaterial({ color: tint.clone().lerp(new THREE.Color('#1a1a1a'), 0.18), roughness: 0.55 }),
  )
  back.position.set(0, 18, -14)
  const frontGeo = new THREE.ExtrudeGeometry(foldShape(), { depth: 3, bevelEnabled: true, bevelThickness: 1.2, bevelSize: 1.2, bevelSegments: 3, curveSegments: 14 })
  frontGeo.translate(0, 42, 0)
  const frontMat = mobile
    ? new THREE.MeshPhysicalMaterial({ color: '#c5ccd8', roughness: 0.45, transparent: true, opacity: 0.94, clearcoat: 0.5 })
    : new THREE.MeshPhysicalMaterial({ color: '#eef2f8', roughness: 0.38, transmission: 1, thickness: 18, ior: 1.32, attenuationColor: '#c7d2e6', attenuationDistance: 120, clearcoat: 0.6, clearcoatRoughness: 0.35, specularIntensity: 0.6 })
  const front = new THREE.Mesh(frontGeo, frontMat)
  const rimPts = foldShape().getPoints(14).map((p) => new THREE.Vector3(p.x, p.y + 42, 4.6))
  const rim = new THREE.LineLoop(new THREE.BufferGeometry().setFromPoints(rimPts), new THREE.LineBasicMaterial({ color: 0xffffff, transparent: true, opacity: 0.55 }))
  const label = new THREE.Mesh(new THREE.PlaneGeometry(64, 8), new THREE.MeshBasicMaterial({ map: labelTexture('VIDEOS'), transparent: true, depthWrite: false }))
  label.position.set(-24, 9, 4.8)
  hinge.add(front, rim, label)
  hinge.position.set(0, -42, 0)
  const glow = new THREE.Mesh(new THREE.PlaneGeometry(220, 120), new THREE.MeshBasicMaterial({ map: glowTexture('#ff8a5c'), transparent: true, opacity: 0.55, blending: THREE.AdditiveBlending, depthWrite: false }))
  glow.position.set(0, -44, -30)
  glow.rotation.x = -0.25
  folder.add(glow, back, hinge)

  // covers that fly into the folder; the first is the file from the ring
  const covers = ['swim', 'radio', 'roof', 'snow'].map((k, i) => {
    const m = new THREE.Mesh(new THREE.PlaneGeometry(56, 44), new THREE.MeshBasicMaterial({ map: coverTexture(k), alphaTest: 0.5, toneMapped: false }))
    m.userData.slot = [[-22, 34, -9, -0.2], [0, 40, -7, 0.04], [22, 33, -5, 0.2], [-6, 30, -3, -0.08]][i]
    folder.add(m)
    return m
  })

  // stickers on the glass
  const stickerMeshes = []
  Promise.all(stickers.map((s) => svgTexture(s.svg))).then((texs) => {
    texs.forEach((t, i) => {
      const s = stickers[i]
      const m = new THREE.Mesh(new THREE.PlaneGeometry(s.size, s.size), new THREE.MeshBasicMaterial({ map: t, transparent: true, depthWrite: false, toneMapped: false }))
      m.position.set(s.x, s.y + 42, 5.2)
      m.rotation.z = s.r
      m.userData.r = s.r
      m.scale.setScalar(0.001)
      hinge.add(m)
      stickerMeshes.push(m)
    })
  }).catch(() => {})

  scene.add(folder)
  const key = new THREE.DirectionalLight(0xffffff, 1.2)
  key.position.set(-200, 400, 600)
  scene.add(key)

  // ---------- layout ----------
  let W = 0, H = 0, spacing = 10, ringCenter = new THREE.Vector2(), coverW = 300
  function layout() {
    W = window.innerWidth
    H = window.innerHeight
    renderer.setSize(W, H, false)
    camera.aspect = W / H
    camera.position.z = (H / 2) / Math.tan(THREE.MathUtils.degToRad(camera.fov / 2))
    camera.updateProjectionMatrix()
    spacing = W < 700 ? 11 : W < 1100 ? 10 : 11
    uniforms.uSize.value = spacing * 0.98
    uniforms.uAspect.value = W / H
    const narrow = W < 960
    const cx = narrow ? 0 : W * 0.64 - W / 2
    const cy = narrow ? H / 2 - H * 0.53 : 0
    ringCenter.set(cx, cy)
    uniforms.uCenter.value.copy(ringCenter)
    state.ring = { x: cx + W / 2, y: H / 2 - cy }
    buildDots(narrow)
    const scale = narrow ? Math.min(W / 128 * 0.62, 2.7) : Math.min(W * 0.27 / 128, H * 0.5 / 110)
    folder.scale.setScalar(scale)
    state.folderAt = { x: cx, y: cy - 10 * scale, scale }
    state.onLayout && state.onLayout()
  }

  function buildDots(narrow) {
    if (dots) { dots.geometry.dispose(); scene.remove(dots) }
    const s = spacing
    const cols = Math.ceil(W / s) + 1, rows = Math.ceil(H / s) + 1
    const N = cols * rows
    // ring slots, five rows of dots, ordered by angle from 12 o'clock
    const R = narrow ? Math.min(W * 0.36, H * 0.2) : Math.min(H * 0.33, W * 0.2)
    const slots = []
    for (let k = 0; k < 5; k++) {
      const r = R - 2 * s + k * s
      const n = Math.floor((Math.PI * 2 * r) / s)
      for (let j = 0; j < n; j++) {
        const a = j / n
        const th = Math.PI / 2 - a * Math.PI * 2
        slots.push([ringCenter.x + Math.cos(th) * r, ringCenter.y + Math.sin(th) * r, a])
      }
    }
    slots.sort((a, b) => a[2] - b[2])
    coverW = Math.min(R * 1.5, 340)
    const coverH = coverW * 0.62
    const grid = new Float32Array(N * 2), uv = new Float32Array(N * 2), ring = new Float32Array(N * 2)
    const ang = new Float32Array(N), cover = new Float32Array(N * 2), rnd = new Float32Array(N)
    const order = []
    let i = 0
    for (let y = 0; y < rows; y++) {
      for (let x = 0; x < cols; x++, i++) {
        const px = x * s - W / 2 + (y % 2) * s * 0.5, py = H / 2 - y * s
        grid[i * 2] = px; grid[i * 2 + 1] = py
        const u = (px + W / 2) / W, v = (py + H / 2) / H
        uv[i * 2] = u; uv[i * 2 + 1] = v
        cover[i * 2] = ringCenter.x + (u - 0.5) * coverW
        cover[i * 2 + 1] = ringCenter.y + (v - 0.5) * coverH
        let a = (Math.PI / 2 - Math.atan2(py - ringCenter.y, px - ringCenter.x)) / (Math.PI * 2)
        a -= Math.floor(a)
        order.push([a, i])
        rnd[i] = Math.random()
      }
    }
    order.sort((p, q) => p[0] - q[0])
    order.forEach(([, idx], rank) => {
      const sl = slots[Math.floor((rank * slots.length) / N)]
      ring[idx * 2] = sl[0]; ring[idx * 2 + 1] = sl[1]; ang[idx] = sl[2]
    })
    const g = new THREE.BufferGeometry()
    g.setAttribute('position', new THREE.BufferAttribute(grid.slice().fill(0), 2))
    g.setAttribute('aGrid', new THREE.BufferAttribute(grid, 2))
    g.setAttribute('aUv', new THREE.BufferAttribute(uv, 2))
    g.setAttribute('aRing', new THREE.BufferAttribute(ring, 2))
    g.setAttribute('aAng', new THREE.BufferAttribute(ang, 1))
    g.setAttribute('aCover', new THREE.BufferAttribute(cover, 2))
    g.setAttribute('aRnd', new THREE.BufferAttribute(rnd, 1))
    g.boundingSphere = new THREE.Sphere(new THREE.Vector3(), Math.max(W, H) * 2)
    dots = new THREE.Points(g, dotMat)
    dots.frustumCulled = false
    dots.renderOrder = -1
    scene.add(dots)
  }

  // ---------- per-frame ----------
  const ease = (t) => 1 - Math.pow(1 - Math.min(Math.max(t, 0), 1), 3)
  const seg = (t, a, b) => Math.min(Math.max((t - a) / (b - a), 0), 1)
  let pointer = { x: 9999, y: 9999, on: 0 }
  window.addEventListener('pointermove', (e) => { pointer.x = e.clientX - W / 2; pointer.y = H / 2 - e.clientY; pointer.on = 1 }, { passive: true })
  document.addEventListener('pointerleave', () => { pointer.on = 0 })

  function frame(time) {
    const mode = state.mode
    uniforms.uTime.value = time
    const v = state.vault
    // dots: visible for hero and queue, fade as the cover lands
    uniforms.uMorph.value = state.morph
    uniforms.uFill.value = state.fill
    uniforms.uCollapse.value = state.collapse
    uniforms.uFade.value = mode === 'vault' ? 1 - ease(seg(v, 0, 0.12)) : 1
    uniforms.uPOn.value += ((mode === 'hero' ? pointer.on : 0) - uniforms.uPOn.value) * 0.08
    uniforms.uPointer.value.set(pointer.x, pointer.y)
    dots.visible = uniforms.uFade.value > 0.01

    folder.visible = mode === 'vault'
    if (folder.visible) {
      const f = state.folderAt
      const rise = ease(seg(v, 0, 0.18))
      folder.position.set(f.x, f.y - (1 - rise) * H * 0.6, 0)
      folder.rotation.y = -0.32 + 0.22 * ease(seg(v, 0.1, 1)) + (pointer.on ? pointer.x / W * 0.15 : 0)
      folder.rotation.x = 0.12
      const open = ease(seg(v, 0.16, 0.38)) - ease(seg(v, 0.7, 0.86))
      hinge.rotation.x = -0.37 - open * 0.95
      covers.forEach((m, i) => {
        const [sx, sy, sz, sr] = m.userData.slot
        const t = ease(seg(v, 0.12 + i * 0.1, 0.4 + i * 0.1))
        // start: the file sits where the ring collapsed; the others come in from the sides
        const start = i === 0 ? [(-f.x + ringCenter.x) / f.scale, (ringCenter.y - f.y) / f.scale + 10, 40] : [(i % 2 ? 1 : -1) * 150, 120 + i * 20, 30]
        m.position.set(start[0] + (sx - start[0]) * t, start[1] + (sy - start[1]) * t + Math.sin(t * Math.PI) * 30, start[2] + (sz - start[2]) * t)
        m.rotation.z = sr * t + (1 - t) * (i % 2 ? 0.5 : -0.4) * (i ? 1 : 0)
        m.scale.setScalar(i === 0 ? 1 + (coverW / 56 / f.scale - 1) * (1 - t) : 1)
        m.visible = i === 0 ? true : t > 0.001
      })
      stickerMeshes.forEach((m, i) => {
        const t = seg(v, 0.84 + i * 0.05, 0.92 + i * 0.05)
        const pop = t < 1 ? 1 + Math.sin(t * Math.PI) * 0.35 : 1
        m.scale.setScalar(Math.max(t * pop, 0.001))
        m.rotation.z = m.userData.r + (1 - t) * 0.6
      })
    }
    renderer.render(scene, camera)
  }

  layout()
  let rid = 0
  window.addEventListener('resize', () => { cancelAnimationFrame(rid); rid = requestAnimationFrame(layout) })
  return { canvas, frame, layout }
}
