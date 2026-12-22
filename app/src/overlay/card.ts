import trophy from "../assets/trophy.png";
import { isComplete, rolled, tierOf, timesOf, type Times } from "./timing";
import type { Card } from "./types";

const UNLIT = { frame: "#4a4640", title: "#96918a", text: "#7d7871", points: "#6d6861", cell: "#3a3733" };
const RIM = "var(--rim)";
const WIDTH = 408;
const FLICKER: [at: number, strength: number][][] = [
  [[-0.09, 0.35]],
  [
    [-0.3, 0.4],
    [-0.15, 0.6],
  ],
  [
    [-0.62, 0.35],
    [-0.45, 0.45],
    [-0.3, 0.6],
    [-0.17, 0.75],
    [-0.08, 0.9],
  ],
];

const clamp = (x: number, low = 0, high = 1): number => Math.min(high, Math.max(low, x));
const span = (t: number, from: number, to: number): number => clamp((t - from) / (to - from));
const slow = (x: number): number => 1 - (1 - x) ** 4;
const fast = (x: number): number => x * x * x;
const kick = (t: number, frequency: number, damping: number): number =>
  t < 0 ? 0 : Math.exp(-damping * t) * Math.sin(frequency * t);
const mix = (from: string, to: string, part: number): string =>
  `color-mix(in srgb, ${to} ${clamp(part) * 100}%, ${from})`;
const move = (x: number, y: number): string => `translate(${x}px, ${y}px)`;
const format = (value: number): string => value.toLocaleString("en-US");

function add(parent: HTMLElement, name: string, text = ""): HTMLElement {
  const node = document.createElement("div");
  node.className = name;
  node.textContent = text;
  parent.append(node);
  return node;
}

function addBadge(parent: HTMLElement, url: string | null, name = ""): HTMLImageElement {
  const image = document.createElement("img");
  image.className = name;
  image.alt = "";
  image.addEventListener("error", () => (image.src = trophy), { once: true });
  image.src = url ?? trophy;
  parent.append(image);
  return image;
}

function addLine(parent: HTMLElement, name: string, text: string): HTMLElement {
  return add(add(parent, `line ${name}`), "words", text);
}

function rarityText({ percent, rarity }: Card): string {
  if (percent === null) {
    return "";
  }
  const digits = percent < 10 ? 1 : 0;
  const share = `${percent < 0.1 ? "under 0.1" : percent.toFixed(digits)}%`;
  switch (rarity) {
    case "common":
      return `${share} of players have this`;
    case "rare":
      return `Rare, only ${share}`;
    case "very-rare":
      return `Very rare, only ${share}`;
  }
}

export function wheelAt(value: number, place: number): number {
  const unit = 10 ** place;
  const whole = Math.floor(value / unit);
  return (whole + Math.max(0, (value / unit - whole - 1) * unit + 1)) % 10;
}

export function cellsFor(total: number): { columns: number; pitch: number; size: number } {
  const columns = Math.max(30, Math.ceil(total / 2));
  const pitch = WIDTH / columns;
  const gap = pitch > 6 ? 1.65 : pitch > 3 ? 1 : 0;
  return { columns, pitch, size: pitch - gap };
}

export function tilesFor(total: number): { columns: number; pitch: number } {
  let columns = 10;
  while (Math.ceil(total / columns) * (410 / columns) > 246) {
    columns += 1;
  }
  return { columns, pitch: 410 / columns };
}

interface Tile {
  node: HTMLElement;
  lit: HTMLElement;
  order: number;
}

export class CardView {
  readonly times: Times;
  readonly #card: Card;
  readonly #top: boolean;
  readonly #tier: 0 | 1 | 2;
  readonly #halo: HTMLElement;
  readonly #body: HTMLElement;
  readonly #wash: HTMLElement;
  readonly #title: HTMLElement;
  readonly #text: HTMLElement;
  readonly #rarity: HTMLElement;
  readonly #points: HTMLElement;
  readonly #bloom: HTMLElement;
  readonly #badge: HTMLElement;
  readonly #lit: HTMLElement;
  readonly #cells: HTMLElement[];
  readonly #tiles: Tile[];
  readonly #score: HTMLElement | undefined;
  readonly #sum: HTMLElement | undefined;
  readonly #coin: HTMLElement | undefined;
  readonly #wheels: { reel: HTMLElement; place: number }[] = [];

  constructor(parent: HTMLElement, card: Card, top = false) {
    this.#card = card;
    this.#top = top;
    this.#tier = tierOf(card);
    this.times = timesOf(card);
    const root = add(parent, "card");
    root.style.setProperty("--rim", card.hardcore ? "#e8b54a" : "#d9d3c6");
    this.#halo = add(root, "halo");
    this.#body = add(root, "body");
    const face = add(this.#body, "face");
    this.#wash = add(face, "wash");
    this.#title = addLine(face, "title", card.title);
    this.#text = addLine(face, "text", card.text);
    this.#rarity = addLine(face, "rarity", rarityText(card));
    this.#points = add(face, "points", card.points > 0 ? String(card.points) : "");
    if (card.score !== null) {
      this.#score = add(this.#body, "score");
      add(this.#score, "score-kind", card.hardcore ? "Hardcore points" : "Softcore points");
      this.#sum = add(this.#score, "score-sum");
      this.#addWheels(this.#sum, card.score + card.points);
    }
    this.#cells = this.#addCells();
    this.#bloom = add(this.#body, "bloom");
    addBadge(this.#bloom, card.badge);
    this.#badge = add(this.#body, "tile");
    addBadge(this.#badge, card.badge, "grey");
    this.#lit = addBadge(this.#badge, card.badge);
    if (card.score !== null) {
      this.#coin = add(this.#body, "coin", String(card.points));
    }
    this.#tiles = this.#addTiles(root);
  }

  draw(t: number): void {
    const { burst, end } = this.times;
    const since = t - burst;
    const leaving = fast(span(t, end, end + 0.3));
    const away = (this.#top ? -210 : 190) * (1 - slow(span(t, 0, 0.34)) + leaving);
    this.#body.style.transform = move(0, away);
    const spark = this.#sparkAt(since);
    this.#drawBadge(since, spark);
    const front = since >= 0 ? span(since, 0.05, 0.5) * 440 - 60 : -100;
    this.#drawText(t, since, front, spark);
    this.#drawScore(t, since);
    this.#drawCells(t, front);
    this.#drawTiles(t);
  }

  #addWheels(sum: HTMLElement, highest: number): void {
    sum.setAttribute("aria-label", format(highest));
    for (let place = String(highest).length - 1; place >= 0; place -= 1) {
      const reel = add(add(sum, "digit"), "reel", "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n0");
      this.#wheels.push({ reel, place });
      if (place > 0 && place % 3 === 0) {
        add(sum, "comma", ",");
      }
    }
  }

  #addCells(): HTMLElement[] {
    const { total } = this.#card;
    const { columns, pitch, size } = cellsFor(total);
    return Array.from({ length: total }, (_, index) => {
      const cell = add(this.#body, "cell");
      cell.style.left = `${(index % columns) * pitch}px`;
      cell.style.top = `${92 + Math.floor(index / columns) * 14}px`;
      cell.style.width = `${size}px`;
      return cell;
    });
  }

  #addTiles(root: HTMLElement): Tile[] {
    const { set } = this.#card;
    const { columns, pitch } = tilesFor(set.length);
    const rows = Math.ceil(set.length / columns);
    return set.map((badge, index) => {
      const column = index % columns;
      const row = Math.floor(index / columns);
      const node = add(root, "big");
      node.style.left = `${column * pitch}px`;
      node.style.top = `${this.#top ? 134 + row * pitch : -58 - (rows - row) * pitch}px`;
      node.style.width = node.style.height = `${pitch - 3}px`;
      addBadge(node, badge, "grey");
      const order = ((columns - 1 - column) / columns) * 3.5 + ((rows - 1 - row) / rows) * 6;
      return { node, lit: addBadge(node, badge), order };
    });
  }

  #sparkAt(since: number): number {
    if (since >= 0) {
      return 0;
    }
    return FLICKER[this.#tier]!.reduce(
      (spark, [at, strength]) =>
        since >= at ? Math.max(spark, strength * Math.exp(-(since - at) * 22)) : spark,
      0,
    );
  }

  #drawBadge(since: number, spark: number): void {
    const force = 1 + this.#tier * 0.3;
    const lit = since >= 0;
    const flare = lit ? Math.exp(-since * 3.4) : spark * 0.5;
    const rest = lit ? 0.3 + 0.06 * Math.sin(since * 2.6) : 0;
    const spread = lit ? slow(span(since, 0, 0.42)) * 130 : 0;
    this.#lit.style.opacity = String(lit ? 1 : spark);
    this.#lit.style.maskImage =
      lit && spread < 128
        ? `radial-gradient(circle at 50% 50%, #000 ${spread - 25}%, transparent ${spread}%)`
        : "none";
    this.#lit.style.filter = `brightness(${1 + flare * 1.5 * force}) saturate(${1 + flare * 0.4})`;
    this.#badge.style.background = lit
      ? mix(RIM, "#fff8e2", flare * 1.3)
      : mix(UNLIT.frame, RIM, spark);
    this.#badge.style.transform = `scale(${1 + kick(since, 15, 7) * 0.17 * force})`;
    this.#bloom.style.opacity = String(Math.min(1, Math.max(flare, rest) * 1.25));
    this.#bloom.style.transform = `scale(${1 + 0.3 * force * (lit ? flare : spark * 0.4)})`;
    const halo = lit ? Math.exp(-since * 2.6) * 0.62 : spark * 0.22;
    this.#halo.style.opacity = String(halo * (0.75 + this.#tier * 0.2));
  }

  #drawText(t: number, since: number, front: number, spark: number): void {
    const { launch, full } = this.times;
    const card = this.#card;
    const lit = since >= 0;
    const reached = (x: number): number => (lit ? span(front, x, x + 90) : spark * 0.3);
    this.#wash.style.transform = move(front, 0);
    this.#wash.style.opacity = String(lit && front < 370 ? 1 - 0.5 * span(front, 0, 360) : 0);
    this.#title.style.color = mix(UNLIT.title, "#fff", reached(0));
    this.#text.style.color = mix(UNLIT.text, "#c3bdb3", reached(20));
    this.#rarity.style.color = mix(UNLIT.text, this.#tier > 0 ? RIM : "#b1aba2", reached(40));
    const mastered = isComplete(card) && t > full + 0.92;
    this.#title.textContent = mastered
      ? card.hardcore
        ? "Set mastered"
        : "Set completed"
      : card.title;
    this.#text.textContent = mastered ? `All ${card.total} achievements` : card.text;
    const arrived = reached(230);
    const taken = card.score !== null && t >= launch;
    this.#points.style.color = taken ? "#4b4741" : mix(UNLIT.points, RIM, arrived);
    this.#points.style.transform = `scale(${1 + 0.3 * Math.sin(Math.PI * arrived)})`;
  }

  #drawScore(t: number, since: number): void {
    const { score, points } = this.#card;
    if (score === null || !this.#score || !this.#sum || !this.#coin) {
      return;
    }
    const { launch, plus, roll, done } = this.times;
    const raised = slow(span(since, 0.5, 0.74));
    const heat =
      t < plus ? 0 : Math.exp(-(t - plus) * 5) + (t < done ? 0 : 0.5 * Math.exp(-(t - done) * 5));
    const plate = this.#score.style;
    plate.visibility = raised > 0 ? "visible" : "hidden";
    plate.clipPath = `inset(-60px -60px ${100 - raised * 100}% -60px)`;
    plate.transform = move(0, 42 * (1 - raised) + kick(t - plus, 30, 11) * 8);
    plate.background = mix("#1d1c1a", RIM, heat * 0.55);
    plate.boxShadow = `0 0 ${34 * clamp(heat)}px ${mix("transparent", RIM, clamp(heat) * 0.75)}`;
    this.#sum.style.color = t >= plus ? mix(RIM, "#fff", heat) : "#eeebe6";
    const value = Math.min(score + points, score + points * rolled(span(t, plus, plus + roll)));
    for (const { reel, place } of this.#wheels) {
      reel.style.transform = move(0, -28 * wheelAt(value, place));
    }

    const flying = t >= launch && t < plus;
    this.#coin.style.visibility = flying ? "visible" : "hidden";
    if (flying) {
      const way = span(t, launch, plus);
      const back = Math.sin(Math.PI * clamp(way / 0.3)) * 9;
      const go = fast(span(way, 0.22, 1));
      const arc = Math.sin(Math.PI * go);
      const size = 1 + 0.55 * Math.sin(Math.PI * span(way, 0.1, 1)) - 0.25 * go;
      const place = move(-114 * go + back * 0.4, -66 * go + back - 58 * arc);
      this.#coin.style.transform = `${place} rotate(${-14 * arc}deg) scale(${size})`;
    }
  }

  #drawCells(t: number, front: number): void {
    const { earned, added, total } = this.#card;
    const { columns, pitch } = cellsFor(total);
    const landed = t - this.times.set;
    const heat = landed < 0 ? 0 : Math.exp(-landed * 3);
    this.#cells.forEach((cell, index) => {
      if (index >= earned && index < earned + added) {
        cell.style.background = landed < 0 ? UNLIT.cell : mix(RIM, "#fff", heat);
        cell.style.boxShadow =
          landed < 0
            ? "none"
            : `0 0 ${6 + 20 * heat}px ${2 + 5 * heat}px ${mix("transparent", RIM, 0.35 + 0.6 * heat)}`;
        cell.style.transform = `scale(${1 + Math.max(0, kick(landed, 16, 7))})`;
        cell.style.zIndex = "2";
        return;
      }
      if (index >= earned) {
        cell.style.background = UNLIT.cell;
        return;
      }
      const x = (index % columns) * pitch;
      const away = Math.abs(x - (earned % columns) * pitch) / 13.6;
      const ripple =
        landed < 0 || added === 0 ? 0 : Math.exp(-(((landed * 34 - away) / 2.2) ** 2)) * 0.8;
      const base = mix("#625d55", RIM, span(front, x - 60, x + 20) * 0.8);
      cell.style.background = ripple > 0.01 ? mix(base, "#fff", ripple) : base;
    });
  }

  #drawTiles(t: number): void {
    const { full, end } = this.times;
    for (const { node, lit, order } of this.#tiles) {
      const appear = slow(span(t, full - 0.5 + order * 0.03, full - 0.2 + order * 0.03));
      const gone = span(t, end + (9.5 - order) * 0.02, end + 0.2 + (9.5 - order) * 0.02);
      const own = t - (full + 0.92 + order * 0.1);
      const heat = own < 0 ? 0 : Math.exp(-own * 3.5);
      node.style.visibility = appear > 0 ? "visible" : "hidden";
      node.style.opacity = String(appear * (1 - gone));
      node.style.boxShadow =
        heat > 0.02
          ? `0 0 ${26 * heat}px ${6 * heat}px ${mix("transparent", RIM, 0.8 * heat)}`
          : "none";
      node.style.transform = `scale(${1 + Math.max(0, kick(own, 16, 7)) * 0.3})`;
      lit.style.opacity = own < 0 ? "0" : "1";
      lit.style.filter = heat > 0.02 ? `brightness(${1 + heat * 1.8})` : "none";
    }
  }
}
