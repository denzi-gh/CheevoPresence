import { add, addBadge, ease, drawPop, span, spring } from "./motion";
import { Reels } from "./reels";
import { glowAt, rolled, type Times } from "./timing";
import type { Unlocked, View } from "./types";

export class CardView implements View {
  readonly #popup: Unlocked;
  readonly #times: Times;
  readonly #root: HTMLElement;
  readonly #points: HTMLElement;
  readonly #score: HTMLElement | undefined;
  readonly #coin: HTMLElement | undefined;
  readonly #reels: Reels | undefined;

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
      const sum = add(this.#score, "score-sum");
      sum.setAttribute("aria-label", (score + points).toLocaleString("en-US"));
      this.#reels = new Reels(sum, score + points);
      this.#coin = add(this.#root, "coin", String(points));
    }
  }

  draw(t: number): void {
    drawPop(this.#root, t, this.#times.pop, this.#times.end);
    this.#drawScore(t);
  }

  #drawScore(t: number): void {
    const { score, points } = this.#popup;
    if (score === null || !this.#score || !this.#reels || !this.#coin) {
      return;
    }
    const { fly, land, done } = this.#times;
    const value = Math.min(score + points, score + points * rolled(span(t, land, done)));
    this.#reels.show(value);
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
