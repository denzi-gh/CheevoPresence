import trophy from "../assets/trophy_gold.png";
import { glowAt, rolled, type Times } from "./timing";
import type { Unlocked } from "./types";

const DIGIT_HEIGHT = 28;
const DIGITS = "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n0";

const clamp = (x: number): number => Math.min(1, Math.max(0, x));
const span = (t: number, from: number, to: number): number => clamp((t - from) / (to - from));
const ease = (x: number): number => x * x * (3 - 2 * x);
const spring = (t: number, frequency: number, damping: number): number =>
  t < 0 ? 0 : Math.exp(-damping * t) * Math.sin(frequency * t);

function add(parent: HTMLElement, name: string, text = ""): HTMLElement {
  const node = document.createElement("div");
  node.className = name;
  node.textContent = text;
  parent.append(node);
  return node;
}

function addBadge(parent: HTMLElement, url: string | null): void {
  const image = document.createElement("img");
  image.className = "badge";
  image.alt = "";
  image.addEventListener("error", () => (image.src = trophy), { once: true });
  image.src = url ?? trophy;
  parent.append(image);
}

export function wheelAt(value: number, place: number): number {
  const unit = 10 ** place;
  const whole = Math.floor(value / unit);
  return (whole + Math.max(0, (value / unit - whole - 1) * unit + 1)) % 10;
}

interface Wheel {
  reel: HTMLElement;
  comma: HTMLElement | undefined;
  place: number;
}

export class CardView {
  readonly #popup: Unlocked;
  readonly #times: Times;
  readonly #root: HTMLElement;
  readonly #points: HTMLElement;
  readonly #score: HTMLElement | undefined;
  readonly #coin: HTMLElement | undefined;
  readonly #wheels: Wheel[] = [];

  constructor(parent: HTMLElement, popup: Unlocked, times: Times) {
    const { title, text, hardcore, badge, points, score } = popup;
    this.#popup = popup;
    this.#times = times;
    this.#root = add(parent, hardcore ? "card hardcore" : "card softcore");
    const face = add(this.#root, "face");
    addBadge(face, badge);
    const words = add(face, "words");
    add(words, "title", title);
    add(words, "text", text);
    this.#points = add(face, "points", points > 0 ? String(points) : "");
    if (score !== null) {
      this.#score = add(this.#root, "score");
      add(this.#score, "score-kind", hardcore ? "Hardcore points" : "Softcore points");
      this.#addWheels(add(this.#score, "score-sum"), score + points);
      this.#coin = add(this.#root, "coin", String(points));
    }
  }

  draw(t: number): void {
    const { pop, end } = this.#times;
    const since = Math.max(0, t - pop);
    const leaving = ease(span(t, end, end + 0.2));
    const size = 1 - 0.5 * Math.exp(-12 * since) * Math.cos(20 * since) - 0.15 * leaving;
    this.#root.style.transform = `scale(${size})`;
    this.#root.style.opacity = String(span(since, 0, 0.06) * (1 - leaving));
    this.#drawScore(t);
  }

  #addWheels(sum: HTMLElement, highest: number): void {
    sum.setAttribute("aria-label", highest.toLocaleString("en-US"));
    for (let place = String(highest).length - 1; place >= 0; place -= 1) {
      const reel = add(add(sum, "digit"), "reel", DIGITS);
      const comma = place > 0 && place % 3 === 0 ? add(sum, "comma", ",") : undefined;
      this.#wheels.push({ reel, comma, place });
    }
  }

  #drawScore(t: number): void {
    const { score, points } = this.#popup;
    if (score === null || !this.#score || !this.#coin) {
      return;
    }
    const { fly, land, done } = this.#times;
    const value = Math.min(score + points, score + points * rolled(span(t, land, done)));
    for (const { reel, comma, place } of this.#wheels) {
      const shown = place === 0 || value > 10 ** place - 1 ? "visible" : "hidden";
      reel.style.transform = `translateY(${-DIGIT_HEIGHT * wheelAt(value, place)}px)`;
      reel.style.visibility = shown;
      if (comma) {
        comma.style.visibility = shown;
      }
    }
    this.#score.style.transform = `translateY(${spring(t - land, 30, 11) * 8}px)`;
    this.#score.classList.toggle("counting", t >= land);
    this.#points.classList.toggle("taken", t >= fly);
    this.#root.style.setProperty("--glow", glowAt(t, this.#times).toFixed(3));

    const way = ease(span(t, fly, land));
    const arc = Math.sin(Math.PI * way);
    this.#coin.style.visibility = t >= fly && t < land ? "visible" : "hidden";
    this.#coin.style.transform = `translate(${-114 * way}px, ${-66 * way - 36 * arc}px) scale(${1 + 0.4 * arc - 0.3 * way})`;
  }
}
