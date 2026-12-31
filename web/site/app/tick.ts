import { useEffect, useRef, type RefObject } from "react";

// calls fn every ms while the element is on screen, and never for people who asked for less movement; a new `from` starts the wait again
export function useTick(ref: RefObject<Element | null>, ms: number, fn: () => void, from?: unknown) {
  const now = useRef(fn);
  useEffect(() => {
    now.current = fn;
  });
  useEffect(() => {
    if (!ref.current || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let timer = 0;
    const seen = new IntersectionObserver(([e]) => {
      clearInterval(timer);
      if (e.isIntersecting) timer = window.setInterval(() => now.current(), ms);
    }, { threshold: 0.3 });
    seen.observe(ref.current);
    return () => (clearInterval(timer), seen.disconnect());
  }, [ref, ms, from]);
}
