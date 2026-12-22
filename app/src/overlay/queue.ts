import type { Card, Rarity, Unlocked } from "./types";

const STREAK_MS = 8000;
const GROUP_FROM = 4;
const RARITIES: Rarity[] = ["common", "rare", "very-rare"];

export class PopupQueue {
  #waiting: Unlocked[] = [];
  #streak = 0;
  #endedAt = -Infinity;

  add(popup: Unlocked): void {
    this.#waiting.push(popup);
  }

  next(now: number): Card | undefined {
    const first = this.#waiting.shift();
    if (!first) {
      this.#endedAt = now;
      return undefined;
    }
    this.#streak = now - this.#endedAt < STREAK_MS ? this.#streak + 1 : 0;
    this.#endedAt = Infinity;
    const grouped = this.#waiting.length + 1 >= GROUP_FROM ? this.#waiting.splice(0) : [];
    const popup = grouped.length > 0 ? group([first, ...grouped]) : first;
    return {
      ...popup,
      added: [first, ...grouped].filter(({ fresh }) => fresh).length,
      streak: this.#streak,
      hurry: this.#waiting.length > 0,
    };
  }
}

function group(popups: Unlocked[]): Unlocked {
  const rank = ({ rarity }: Unlocked): number => RARITIES.indexOf(rarity);
  const rarest = popups.reduce((best, popup) => (rank(popup) > rank(best) ? popup : best));
  const counted = popups.filter(({ score }) => score !== null);
  const known = popups.find(({ total }) => total > 0) ?? popups[0]!;
  return {
    ...rarest,
    title: `${popups.length} achievements`,
    text: popups.map(({ title }) => title).join(", "),
    percent: null,
    points: counted.reduce((sum, { points }) => sum + points, 0),
    score: counted[0]?.score ?? null,
    earned: known.earned,
    total: known.total,
    set: popups.find(({ set }) => set.length > 0)?.set ?? [],
  };
}
