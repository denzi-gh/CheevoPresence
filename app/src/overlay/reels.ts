import { add } from "./motion";

const DIGITS = "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n0";

export function wheelAt(value: number, place: number): number {
  const unit = 10 ** place;
  const whole = Math.floor(value / unit);
  return (whole + Math.max(0, (value / unit - whole - 1) * unit + 1)) % 10;
}

interface Wheel {
  digit: HTMLElement;
  comma: HTMLElement | undefined;
  place: number;
}

export class Reels {
  readonly #wheels: Wheel[] = [];

  constructor(parent: HTMLElement, highest: number) {
    for (let place = String(highest).length - 1; place >= 0; place -= 1) {
      const digit = add(parent, "digit");
      add(digit, "reel", DIGITS);
      const comma = place > 0 && place % 3 === 0 ? add(parent, "comma", ",") : undefined;
      this.#wheels.push({ digit, comma, place });
    }
  }

  show(value: number): void {
    for (const { digit, comma, place } of this.#wheels) {
      const empty = place > 0 && value <= 10 ** place - 1;
      digit.style.setProperty("--digit", String(wheelAt(value, place)));
      digit.classList.toggle("empty", empty);
      comma?.classList.toggle("empty", empty);
    }
  }
}
