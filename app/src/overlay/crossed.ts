import { add, addBadge, ease, span, spring } from "./motion";
import { cross, Sprite, thinCross } from "./sprites";
import type { View } from "./types";

export function drawCross(sprite: Sprite, t: number): void {
  sprite.show(cross, ...strokesAt(t, 10));
}

export const shakeAt = (t: number): number => spring(t - 0.3, 42, 9) * 8;

export class CrossedBadge implements View {
  readonly #root: HTMLElement;
  readonly #cross: Sprite;

  constructor(parent: HTMLElement, badge: string | null) {
    this.#root = add(parent, "crossed");
    addBadge(this.#root, badge);
    this.#cross = new Sprite(this.#root);
  }

  draw(t: number): void {
    this.#cross.show(thinCross, ...strokesAt(t, 13));
    this.#root.style.setProperty("--grey", ease(span(t, 0.4, 0.7)).toFixed(2));
  }
}

function strokesAt(t: number, length: number): [number, number] {
  return [
    Math.round(length * span(t, 0.12, 0.22)),
    Math.round(length * span(t, 0.24, 0.34)),
  ];
}
