// Die-cut stickers: drag onto the folder to stick, drag off to peel.
// Keyboard: Enter picks one up, arrows move it, Enter sticks it, Delete peels, Escape puts it back.

const logoRects = [[0, 2], [1, 2], [2, 2], [3, 0], [3, 2], [3, 4], [4, 1], [4, 2], [4, 3], [5, 2]]
  .map(([r, c]) => `<rect x="${4 + c * 4.6}" y="${3 + r * 4.6}" width="3.8" height="3.8" rx=".8" fill="#f2f2f0"/>`).join('')

export const STICKERS = [
  { id: 'stash', name: 'Stash logo', svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 30 34"><rect width="30" height="34" rx="7" fill="#0a0a0a"/>${logoRects}</svg>` },
  { id: 'star', name: 'star', svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 2.5l2.9 6 6.6.8-4.9 4.5 1.3 6.5L12 17l-5.9 3.3 1.3-6.5L2.5 9.3l6.6-.8z" fill="#FFD34E" stroke="#e0a800" stroke-width=".8" stroke-linejoin="round"/></svg>' },
  { id: 'heart', name: 'heart', svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 22"><path d="M12 21s-9-5.6-9-12.2C3 5.3 5.5 3 8.4 3c1.6 0 3 .8 3.6 2 .6-1.2 2-2 3.6-2C18.5 3 21 5.3 21 8.8 21 15.4 12 21 12 21z" fill="#FF5A6E"/></svg>' },
  { id: 'phones', name: 'headphones', svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4.5 15v-3a7.5 7.5 0 0 1 15 0v3" fill="none" stroke="#c46bff" stroke-width="2.8" stroke-linecap="round"/><rect x="2.5" y="13" width="6" height="8.5" rx="2.6" fill="#ff5aa8"/><rect x="15.5" y="13" width="6" height="8.5" rx="2.6" fill="#ff5aa8"/></svg>' },
  { id: 'bolt', name: 'lightning bolt', svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M13.5 2L4 13.5h6.5L9 22l11-12.5h-6.8z" fill="#FFD34E" stroke="#e0a800" stroke-width=".8" stroke-linejoin="round"/></svg>' },
  { id: 'note', name: 'music note', svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="11" fill="#7c6bff"/><path d="M10 16.5V8l6-1.5v8" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/><circle cx="8.6" cy="16.6" r="1.9" fill="#fff"/><circle cx="14.6" cy="15.1" r="1.9" fill="#fff"/></svg>' },
  { id: 'live', name: 'live', svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 44 20"><rect width="44" height="20" rx="6" fill="#E5484D"/><circle cx="9" cy="10" r="3" fill="#fff"/><path d="M16 6v8h4.5M22.5 6v8M25 6l2.6 8L30.2 6M37.5 6H33v8h4.5M33 10h3.6" fill="none" stroke="#fff" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>' },
]
const byId = Object.fromEntries(STICKERS.map((s) => [s.id, s]))

export function initStickers({ desk, fold, tray, live, peelAll, reduced }) {
  let carrying = null
  let drag = null
  const say = (t) => { live.textContent = ''; requestAnimationFrame(() => { live.textContent = t }) }

  STICKERS.forEach((s) => {
    const b = document.createElement('button')
    b.type = 'button'
    b.dataset.id = s.id
    b.setAttribute('aria-label', `${s.name} sticker`)
    b.innerHTML = `<span class="die" aria-hidden="true">${s.svg}</span>`
    tray.append(b)
  })

  const deskBox = () => desk.getBoundingClientRect()
  // the glass front is the lower 76% of the folder
  function onFront(x, y) {
    const r = fold.getBoundingClientRect()
    return x > r.left + r.width * 0.04 && x < r.right - r.width * 0.04 && y > r.top + r.height * 0.3 && y < r.bottom - r.height * 0.04
  }
  function place(el, x, y) {
    const d = deskBox()
    el.style.left = ((x - d.left) / d.width) * 100 + '%'
    el.style.top = ((y - d.top) / d.height) * 100 + '%'
  }
  const center = (el) => { const r = el.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2] }

  function make(id) {
    const s = byId[id]
    const el = document.createElement('button')
    el.type = 'button'
    el.className = 'stk'
    el.dataset.id = id
    el.style.setProperty('--rot', (Math.random() * 30 - 15).toFixed(1) + 'deg')
    el.style.rotate = el.style.getPropertyValue('--rot')
    el.innerHTML = `<span class="die" aria-hidden="true">${s.svg}</span><span class="curl"></span>`
    el.setAttribute('aria-label', `${s.name} sticker`)
    desk.append(el)
    return el
  }
  const label = (el, stuck) => el.setAttribute('aria-label', `${byId[el.dataset.id].name} sticker${stuck ? ', on the folder' : ''}`)

  function stick(el, announce = true) {
    el.classList.remove('carry', 'peeling')
    el.dataset.stuck = '1'
    label(el, true)
    if (!reduced) el.animate([{ scale: 1.3 }, { scale: 0.94, offset: 0.6 }, { scale: 1 }], { duration: 320, easing: 'cubic-bezier(.2,.8,.2,1)' })
    if (announce) say(`${byId[el.dataset.id].name} stuck on the folder.`)
  }
  function peel(el, announce = true) {
    el.classList.add('peeling')
    const done = () => el.remove()
    if (reduced) done()
    else el.animate([{ transform: 'none', opacity: 1 }, { transform: 'translateY(-46px) rotate(24deg) scale(.8)', opacity: 0 }], { duration: 300, easing: 'ease-in' }).onfinish = done
    if (announce) say(`${byId[el.dataset.id].name} peeled off.`)
  }

  // ---- pointer ----
  function startDrag(el, e, fresh) {
    drag = { el, id: e.pointerId, fresh, moved: false, sx: e.clientX, sy: e.clientY }
    el.classList.add('carry')
    if (el.dataset.stuck) el.classList.add('peeling')
    el.setPointerCapture(e.pointerId)
    place(el, e.clientX, e.clientY)
  }
  tray.addEventListener('pointerdown', (e) => {
    const b = e.target.closest('button')
    if (!b || e.button !== 0) return
    e.preventDefault()
    const el = make(b.dataset.id)
    startDrag(el, e, true)
  })
  desk.addEventListener('pointerdown', (e) => {
    const el = e.target.closest('.stk')
    if (!el || e.button !== 0) return
    e.preventDefault()
    startDrag(el, e, false)
  })
  desk.addEventListener('pointermove', (e) => {
    if (!drag || e.pointerId !== drag.id) return
    if (Math.hypot(e.clientX - drag.sx, e.clientY - drag.sy) > 4) drag.moved = true
    place(drag.el, e.clientX, e.clientY)
    drag.el.classList.toggle('peeling', !onFront(e.clientX, e.clientY))
  })
  function endDrag(e) {
    if (!drag || e.pointerId !== drag.id) return
    const { el, fresh, moved } = drag
    drag = null
    if (fresh && !moved) {
      // a tap on the tray sticks it somewhere on the glass
      const r = fold.getBoundingClientRect()
      place(el, r.left + r.width * (0.15 + Math.random() * 0.7), r.top + r.height * (0.45 + Math.random() * 0.4))
      stick(el)
    } else if (onFront(e.clientX, e.clientY)) stick(el)
    else peel(el)
  }
  desk.addEventListener('pointerup', endDrag)
  desk.addEventListener('pointercancel', endDrag)
  // pointerdown on the tray captures to the new sticker, so moves and ups land on it inside desk

  // ---- keyboard ----
  tray.addEventListener('click', (e) => {
    const b = e.target.closest('button')
    if (!b || e.detail !== 0) return // pointer clicks are handled above
    const el = make(b.dataset.id)
    const [x, y] = center(fold)
    place(el, x, y + fold.getBoundingClientRect().height * 0.15)
    el.classList.add('carry')
    carrying = el
    el.focus()
    say(`${byId[el.dataset.id].name} picked up. Arrow keys move it, Enter sticks it down, Escape puts it back.`)
  })
  desk.addEventListener('keydown', (e) => {
    const el = e.target.closest('.stk')
    if (!el) return
    const step = e.shiftKey ? 6 : 2
    const mv = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key]
    if (mv) {
      e.preventDefault()
      if (carrying !== el) { carrying = el; el.classList.add('carry') }
      el.style.left = Math.min(98, Math.max(2, parseFloat(el.style.left) + mv[0])) + '%'
      el.style.top = Math.min(98, Math.max(2, parseFloat(el.style.top) + mv[1])) + '%'
      return
    }
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      if (carrying === el) {
        carrying = null
        const [x, y] = center(el)
        if (onFront(x, y)) stick(el)
        else { say('Not on the folder, so it went back.'); peel(el, false); tray.querySelector(`[data-id="${el.dataset.id}"]`).focus() }
      } else { carrying = el; el.classList.add('carry'); say(`${byId[el.dataset.id].name} picked up.`) }
    } else if (e.key === 'Delete' || e.key === 'Backspace' || e.key === 'Escape') {
      e.preventDefault()
      const back = tray.querySelector(`[data-id="${el.dataset.id}"]`)
      carrying = null
      peel(el, e.key !== 'Escape')
      if (e.key === 'Escape') say('Put back.')
      back.focus()
    }
  })

  peelAll.addEventListener('click', () => {
    const all = desk.querySelectorAll('.stk')
    all.forEach((el, i) => setTimeout(() => peel(el, false), reduced ? 0 : i * 70))
    say(all.length ? 'All stickers peeled off.' : 'No stickers to peel.')
  })

  // two to start with
  requestAnimationFrame(() => {
    const r = fold.getBoundingClientRect()
    ;[['star', 0.76, 0.56, -12], ['phones', 0.24, 0.74, 9]].forEach(([id, fx, fy, rot]) => {
      const el = make(id)
      el.style.rotate = rot + 'deg'
      place(el, r.left + r.width * fx, r.top + r.height * fy)
      el.dataset.stuck = '1'
      label(el, true)
    })
  })
}
