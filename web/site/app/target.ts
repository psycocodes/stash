// Four corners fly from the cursor to whatever can be pressed and hold on to it until the mouse moves off.
let box: HTMLElement | null = null, on: Element | null = null, running = false, mx = 0, my = 0;
const at = { x: 0, y: 0, w: 0, h: 0 };

function frame() {
  if (on && !on.isConnected) on = null;
  const r = on?.getBoundingClientRect(), to = r ? { x: r.left - 5, y: r.top - 5, w: r.width + 10, h: r.height + 10 } : { x: mx, y: my, w: 0, h: 0 };
  for (const k of ["x", "y", "w", "h"] as const) at[k] += (to[k] - at[k]) * 0.24;
  running = !!on || at.w > 3;
  box!.style.cssText = `transform:translate(${at.x}px,${at.y}px);width:${at.w}px;height:${at.h}px;opacity:${running ? Math.min(1, at.w / 40) : 0}`;
  if (running) requestAnimationFrame(frame);
}

export function target(doc: Document) {
  if (!box) {
    box = document.createElement("div");
    box.className = "target";
    box.innerHTML = "<i></i><i></i><i></i><i></i>";
    document.body.append(box);
  }
  const go = (el: Element | null) => {
    on = el;
    if (!on || running) return;
    Object.assign(at, { x: mx, y: my, w: 0, h: 0 });
    running = true;
    requestAnimationFrame(frame);
  };
  const over = (e: PointerEvent) => {
    if (e.pointerType !== "mouse") return;
    mx = e.clientX, my = e.clientY;
    const el = (e.target as Element).closest?.("a,button,summary") ?? null;
    if (el !== on) go(el);
  };
  doc.addEventListener("pointerover", over);
  doc.addEventListener("pointermove", over);
  doc.documentElement.addEventListener("pointerleave", () => go(null));
}
