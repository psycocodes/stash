// A few short lines fly out of every click in doc, always drawn on the page itself so the hero frame cannot cover them.
export function spark(doc: Document) {
  doc.addEventListener("click", ({ clientX, clientY, detail }) => {
    if (!detail) return; // pressed with the keyboard
    const at = document.createElement("div");
    at.className = "spark";
    at.style.cssText = `left:${clientX}px;top:${clientY}px`;
    for (let i = 0; i < 8; i++) {
      const line = at.appendChild(document.createElement("i")), turn = `rotate(${i * 45 + 22.5}deg)`;
      line.animate([{ transform: `${turn} translateX(12px)` }, { transform: `${turn} translateX(30px) scaleX(0)` }], { duration: 420, easing: "cubic-bezier(.2,.8,.2,1)", fill: "forwards" });
    }
    document.body.append(at);
    setTimeout(() => at.remove(), 450);
  });
}
