// Every click in doc taps, and buttons and answers add their own note. Hovering stays silent.
export function press(doc: Document) {
  doc.addEventListener("click", (e) => {
    const at = e.target as Element, el = at.closest?.("a,button,summary");
    if (el?.id === "snd" || at.closest?.(".scene")) return; // the sound button and the footer's word answer for themselves
    window.SND?.spark();
    // the click arrives before the answer opens or closes
    if (el?.matches("summary")) window.SND?.press((el.parentElement as HTMLDetailsElement).open ? "shut" : "open");
    else if (el?.matches(".btn")) window.SND?.press("go");
  });
}
