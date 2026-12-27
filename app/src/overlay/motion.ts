import trophy from "../assets/trophy_gold.png";
import type { Clock } from "./types";

const clamp = (x: number): number => Math.min(1, Math.max(0, x));
export const span = (t: number, from: number, to: number): number => clamp((t - from) / (to - from));
export const ease = (x: number): number => x * x * (3 - 2 * x);
export const spring = (t: number, frequency: number, damping: number): number =>
  t < 0 ? 0 : Math.exp(-damping * t) * Math.sin(frequency * t);

export function add(parent: HTMLElement, name: string, text = ""): HTMLElement {
  const node = document.createElement("div");
  node.className = name;
  node.textContent = text;
  parent.append(node);
  return node;
}

export function addBadge(parent: HTMLElement, url: string | null): void {
  const image = document.createElement("img");
  image.className = "badge";
  image.alt = "";
  image.addEventListener("error", () => (image.src = trophy), { once: true });
  image.src = url ?? trophy;
  parent.append(image);
}

export function drawPop(card: HTMLElement, t: number, pop: number, end: number): void {
  const since = Math.max(0, t - pop);
  const leaving = ease(span(t, end, end + 0.2));
  const size = 1 - 0.5 * Math.exp(-12 * since) * Math.cos(20 * since) - 0.15 * leaving;
  card.style.transform = `scale(${size})`;
  card.style.opacity = String(span(since, 0, 0.06) * (1 - leaving));
}

export function stopwatch(): Clock {
  const start = performance.now();
  return () => (performance.now() - start) / 1000;
}

export function animate(
  time: Clock,
  duration: number,
  draw: (t: number) => void,
): Promise<void> {
  return new Promise((resolve) => {
    const frame = (): void => {
      const now = time();
      if (now >= duration) {
        resolve();
        return;
      }
      draw(Math.max(0, now));
      requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  });
}
