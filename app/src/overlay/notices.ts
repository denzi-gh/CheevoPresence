import { CrossedBadge, drawCross, shakeAt } from "./crossed";
import { add, drawPop, ease, span, spring } from "./motion";
import { Reels } from "./reels";
import { flag, podium, Sprite } from "./sprites";
import { glowAt, rolled, type Times } from "./timing";
import type { FailedChallenge, Submitted, View } from "./types";

function addWords(face: HTMLElement, kind: string, title: string, text: string): void {
  const words = add(face, "words");
  add(words, "kind", kind);
  add(words, "title", title);
  if (text) {
    add(words, "text", text);
  }
}

export class ChallengeFailedView implements View {
  readonly #times: Times;
  readonly #root: HTMLElement;
  readonly #face: HTMLElement;
  readonly #badge: CrossedBadge;

  constructor(parent: HTMLElement, { title, text, badge }: FailedChallenge, times: Times) {
    this.#times = times;
    this.#root = add(parent, "card challenge-failed");
    this.#face = add(this.#root, "face");
    this.#badge = new CrossedBadge(this.#face, badge);
    addWords(this.#face, "Challenge failed", title, text);
  }

  draw(t: number): void {
    drawPop(this.#root, t, this.#times.pop, this.#times.end);
    this.#face.style.transform = `translateX(${shakeAt(t)}px)`;
    this.#badge.draw(t);
  }
}

export class StartedView implements View {
  readonly #times: Times;
  readonly #root: HTMLElement;
  readonly #flag: Sprite;

  constructor(parent: HTMLElement, title: string, text: string, times: Times) {
    this.#times = times;
    this.#root = add(parent, "card started");
    const face = add(this.#root, "face");
    this.#flag = new Sprite(face);
    addWords(face, "Leaderboard started", title, text);
  }

  draw(t: number): void {
    drawPop(this.#root, t, this.#times.pop, this.#times.end);
    this.#flag.show(flag, Math.round(11 * ease(span(t, 0.12, 0.42))), Math.floor(t * 7) % 4);
  }
}

export class FailedView implements View {
  readonly #times: Times;
  readonly #root: HTMLElement;
  readonly #face: HTMLElement;
  readonly #cross: Sprite;

  constructor(parent: HTMLElement, title: string, times: Times) {
    this.#times = times;
    this.#root = add(parent, "card small failed");
    this.#face = add(this.#root, "face");
    this.#cross = new Sprite(this.#face);
    addWords(this.#face, "Leaderboard failed", title, "");
  }

  draw(t: number): void {
    drawPop(this.#root, t, this.#times.pop, this.#times.end);
    this.#face.style.transform = `translateX(${shakeAt(t)}px)`;
    drawCross(this.#cross, t);
  }
}

export class SubmittedView implements View {
  readonly #submitted: Submitted;
  readonly #times: Times;
  readonly #root: HTMLElement;
  readonly #podium: Sprite;
  readonly #rank: HTMLElement | undefined;
  readonly #reels: Reels | undefined;

  constructor(parent: HTMLElement, submitted: Submitted, times: Times) {
    const { title, score, rank } = submitted;
    this.#submitted = submitted;
    this.#times = times;
    this.#root = add(parent, "card submitted");
    const face = add(this.#root, "face");
    this.#podium = new Sprite(face);
    addWords(face, "Leaderboard submitted", title, "");
    if (rank) {
      this.#rank = add(face, "rank");
      const place = add(this.#rank, "place", "#");
      place.setAttribute("aria-label", `Rank ${rank.now}`);
      this.#reels = new Reels(place, Math.max(rank.before ?? rank.now, rank.now));
      add(this.#rank, "entries", `of ${rank.entries.toLocaleString("en-US")}`);
    }
    const plate = add(this.#root, "score counting");
    add(plate, "score-kind", "Your score");
    add(plate, "score-sum", score);
  }

  draw(t: number): void {
    const { rank } = this.#submitted;
    const { pop, land, done, end } = this.#times;
    drawPop(this.#root, t, pop, end);
    const rise = (height: number, from: number): number =>
      Math.round(height * ease(span(t, from, from + 0.18)));
    this.#podium.show(
      podium,
      rise(5, 0.1),
      rise(3, 0.22),
      rise(8, 0.34),
      Math.round(4 * span(t, done, done + 0.08)),
    );
    this.#root.style.setProperty("--glow", glowAt(t, this.#times).toFixed(3));
    if (rank && this.#rank && this.#reels) {
      const before = rank.before ?? rank.now;
      this.#reels.show(before + (rank.now - before) * rolled(span(t, land, done)));
      this.#rank.classList.toggle("reached", t >= done);
      this.#rank.style.transform = `translateY(${spring(t - done, 30, 11) * 8}px)`;
    }
  }
}
