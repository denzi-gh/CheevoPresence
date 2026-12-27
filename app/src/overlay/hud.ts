import { CrossedBadge } from "./crossed";
import { add, animate, stopwatch } from "./motion";
import { ProgressCounter } from "./progress";
import { flag, Sprite } from "./sprites";
import type { ChallengeState, Indicator, Progress } from "./types";

const LEAVE_MS = 180;
const FAIL_SECONDS = 1.3;

export class Hud {
  readonly #stage: HTMLElement;
  readonly #root: HTMLElement;
  readonly #onEmpty: () => void;
  readonly #badges = new Map<number, { node: HTMLElement; badge: CrossedBadge }>();
  readonly #trackers = new Map<number, { node: HTMLElement; value: HTMLElement }>();
  #progress: { node: HTMLElement; counter: ProgressCounter } | undefined;

  constructor(stage: HTMLElement, onEmpty: () => void) {
    this.#stage = stage;
    this.#root = add(stage, "hud");
    this.#onEmpty = onEmpty;
  }

  get empty(): boolean {
    return this.#root.childElementCount === 0;
  }

  show(popup: Indicator): boolean {
    const before = this.#root.childElementCount;
    switch (popup.kind) {
      case "progress":
        void this.#showProgress(popup);
        break;
      case "challenge":
        void this.#showChallenge(popup.id, popup.badge, popup.state);
        break;
      case "tracker":
        this.#showTracker(popup.id, popup.display);
    }
    return this.#root.childElementCount > before;
  }

  track(id: number, display: string | null): void {
    const tracker = this.#trackers.get(id);
    if (tracker && display !== null) {
      tracker.value.textContent = display;
    } else {
      this.#trackers.delete(id);
      this.#remove(tracker?.node);
    }
  }

  async #showProgress(progress: Progress): Promise<void> {
    if (this.#progress?.counter.id === progress.id) {
      this.#progress.counter.move(progress.now);
      return;
    }
    this.#progress?.node.remove();
    const node = this.#add("progress small");
    const shown = { node, counter: new ProgressCounter(node, progress) };
    this.#progress = shown;
    await shown.counter.play();
    if (this.#progress === shown) {
      this.#progress = undefined;
      this.#remove(node);
    }
  }

  #showTracker(id: number, display: string | null): void {
    if (display === null || this.#trackers.has(id)) {
      this.track(id, display);
    } else {
      const node = this.#add("tracker");
      new Sprite(node).show(flag, 11, 0);
      this.#trackers.set(id, { node, value: add(node, "value", display) });
    }
  }

  async #showChallenge(id: number, url: string | null, state: ChallengeState): Promise<void> {
    const shown = this.#badges.get(id);
    if (state === "active") {
      if (!shown) {
        const node = this.#add("challenge");
        this.#badges.set(id, { node, badge: new CrossedBadge(node, url) });
      }
      return;
    }
    this.#badges.delete(id);
    if (shown && state === "failed") {
      await animate(stopwatch(), FAIL_SECONDS, (t) => shown.badge.draw(t));
    }
    this.#remove(shown?.node);
  }

  #add(name: string): HTMLElement {
    const node = add(this.#root, name);
    this.#stage.classList.add("has-hud");
    return node;
  }

  #remove(node: HTMLElement | undefined): void {
    if (!node) {
      return;
    }
    node.classList.add("leaving");
    const stays = this.#root.querySelector(":scope > :not(.leaving)") !== null;
    this.#stage.classList.toggle("has-hud", stays);
    setTimeout(() => {
      node.remove();
      if (this.empty) {
        this.#onEmpty();
      }
    }, LEAVE_MS);
  }
}
