import { add } from "./motion";

const SIZE = 18;
const COLORS = {
  outline: "#383747",
  light: "#fff36b",
  gold: "#ffcb00",
  amber: "#ff9700",
  white: "#f4f1ec",
  silver: "#c9ccd8",
  steel: "#9498aa",
  bronze: "#d98a4b",
  rust: "#a95f33",
  pink: "#ff8d77",
  red: "#e9503b",
  wine: "#a92f26",
};

type Color = keyof typeof COLORS;
type Pixels = Map<number, Color>;

export class Sprite {
  readonly #paths: SVGElement;
  #shown = "";

  constructor(parent: HTMLElement) {
    const sign = add(parent, "sprite");
    sign.innerHTML = `<svg viewBox="0 0 ${SIZE} ${SIZE}" shape-rendering="crispEdges" aria-hidden="true"></svg>`;
    this.#paths = sign.querySelector("svg")!;
  }

  show<Args extends number[]>(sprite: (...args: Args) => Pixels, ...args: Args): void {
    const key = args.join();
    if (this.#shown !== key) {
      this.#shown = key;
      this.#paths.innerHTML = markup(sprite(...args));
    }
  }
}

export function flag(width: number, wave: number): Pixels {
  const pixels: Pixels = new Map();
  fill(pixels, 2, 2, 1, 15, "white");
  fill(pixels, 3, 2, 1, 15, "steel");
  fill(pixels, 2, 1, 2, 1, "gold");
  for (let column = 0; column < width; column += 1) {
    const angle = column * 0.6 - (wave * Math.PI) / 2;
    const top = 3 + (column > 1 && Math.sin(angle) > 0 ? 1 : 0);
    const shaded = Math.cos(angle) > 0.5;
    fill(pixels, 4 + column, top, 1, 8, shaded ? "amber" : "gold");
    fill(pixels, 4 + column, top, 1, 1, shaded ? "gold" : "light");
  }
  return withOutline(pixels);
}

export function cross(first: number, second: number): Pixels {
  const pixels: Pixels = new Map();
  for (let step = 0; step < second; step += 1) {
    stroke(pixels, 12 - step, 3 + step);
  }
  for (let step = 0; step < first; step += 1) {
    stroke(pixels, 3 + step, 3 + step);
  }
  return withOutline(pixels);
}

export function thinCross(first: number, second: number): Pixels {
  const pixels: Pixels = new Map();
  for (let step = 0; step < second; step += 1) {
    fill(pixels, 14 - step, 2 + step, 2, 3, "wine");
    fill(pixels, 14 - step, 2 + step, 2, 2, "red");
  }
  for (let step = 0; step < first; step += 1) {
    fill(pixels, 2 + step, 2 + step, 2, 3, "wine");
    fill(pixels, 2 + step, 2 + step, 2, 2, "red");
  }
  return pixels;
}

export function podium(left: number, right: number, middle: number, star: number): Pixels {
  const pixels: Pixels = new Map();
  if (star > 0) {
    const top = 5 - star;
    fill(pixels, 8, top, 2, 1, "light");
    fill(pixels, 6, top + 1, 6, 1, "gold");
    fill(pixels, 7, top + 2, 4, 1, "gold");
    fill(pixels, 7, top + 3, 1, 1, "amber");
    fill(pixels, 10, top + 3, 1, 1, "amber");
  }
  block(pixels, 1, 5, left, "white", "silver", "steel");
  block(pixels, 12, 5, right, "bronze", "bronze", "rust");
  block(pixels, 6, 6, middle, "light", "gold", "amber");
  return withOutline(pixels);
}

function block(
  pixels: Pixels,
  x: number,
  width: number,
  height: number,
  top: Color,
  front: Color,
  side: Color,
): void {
  fill(pixels, x, 17 - height, width, height, front);
  fill(pixels, x + width - 1, 17 - height, 1, height, side);
  fill(pixels, x, 17 - height, width, Math.min(1, height), top);
}

function stroke(pixels: Pixels, x: number, y: number): void {
  fill(pixels, x, y, 3, 3, "red");
  fill(pixels, x, y, 2, 1, "pink");
  fill(pixels, x, y + 2, 3, 1, "wine");
}

function fill(
  pixels: Pixels,
  x: number,
  y: number,
  width: number,
  height: number,
  color: Color,
): void {
  for (let row = y; row < y + height; row += 1) {
    for (let column = x; column < x + width; column += 1) {
      pixels.set(row * SIZE + column, color);
    }
  }
}

function withOutline(pixels: Pixels): Pixels {
  const outlined: Pixels = new Map();
  for (const at of pixels.keys()) {
    for (const row of [-SIZE, 0, SIZE]) {
      for (const column of [-1, 0, 1]) {
        outlined.set(at + row + column, "outline");
      }
    }
  }
  pixels.forEach((color, at) => outlined.set(at, color));
  return outlined;
}

function markup(pixels: Pixels): string {
  const paths = new Map<Color, string>();
  pixels.forEach((color, at) => {
    const pixel = `M${at % SIZE} ${Math.floor(at / SIZE)}h1v1h-1z`;
    paths.set(color, (paths.get(color) ?? "") + pixel);
  });
  return Array.from(paths, ([color, d]) => `<path fill="${COLORS[color]}" d="${d}"/>`).join("");
}
