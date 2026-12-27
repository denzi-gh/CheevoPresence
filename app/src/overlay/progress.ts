import { add, addBadge, animate, ease, span, spring, stopwatch } from "./motion";
import { fading } from "./timing";
import type { Progress } from "./types";

const MOST_STEPS = 20;
const MOST_LARGE_DIGITS = 3;
const COUNT_FROM = 0.35;
const COUNT_FOR = 0.45;
const STAY = 3;

export class ProgressCounter {
  readonly id: number;
  readonly #clock = stopwatch();
  readonly #target: number;
  readonly #done: HTMLElement;
  readonly #gain: HTMLElement;
  readonly #count: HTMLElement;
  #before: number;
  #now: number;
  #start = COUNT_FROM;

  constructor(parent: HTMLElement, { id, task, badge, before, now, target }: Progress) {
    this.id = id;
    this.#target = target;
    this.#before = before;
    this.#now = now;
    const face = add(parent, "face");
    addBadge(face, badge);
    const words = add(face, "words");
    add(words, "title", task);
    const bar = add(words, target <= MOST_STEPS ? "bar steps" : "bar");
    bar.style.setProperty("--steps", String(target));
    this.#done = add(bar, "done");
    this.#gain = add(bar, "gain");
    const digits = String(target).length;
    const count = add(face, digits > MOST_LARGE_DIGITS ? "count long" : "count");
    this.#count = add(count, "now");
    this.#count.style.minWidth = `${digits}ch`;
    add(count, "target", `/${target}`);
    this.#draw(0);
  }

  move(now: number): void {
    const t = this.#clock();
    this.#before = this.#reached(t);
    this.#now = now;
    this.#start = t;
  }

  async play(): Promise<void> {
    while (this.#clock() < this.#start + STAY) {
      await animate(this.#clock, this.#start + STAY, (t) => this.#draw(t));
    }
  }

  #reached(t: number): number {
    const part = ease(span(t, this.#start, this.#start + COUNT_FOR));
    return this.#before + (this.#now - this.#before) * part;
  }

  #draw(t: number): void {
    const reached = this.#reached(t);
    const since = t - this.#start - COUNT_FOR;
    const gained = Math.max(0, this.#now - this.#before);
    this.#done.style.transform = `scaleX(${reached / this.#target})`;
    this.#gain.style.left = `${(this.#before / this.#target) * 100}%`;
    this.#gain.style.width = `${(gained / this.#target) * 100}%`;
    this.#gain.style.opacity = String(fading(since, 4));
    this.#count.textContent = String(Math.round(reached));
    this.#count.style.transform = `translateY(${spring(since, 30, 11) * 9}px)`;
  }
}
