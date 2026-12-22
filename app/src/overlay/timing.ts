import type { Card } from "./types";

const MAX_ROLL = 1.6;
const MAX_CHIMES = 10;

export interface Times {
  enter: number;
  burst: number;
  launch: number;
  plus: number;
  roll: number;
  done: number;
  set: number;
  full: number;
  end: number;
  duration: number;
}

export const tierOf = ({ rarity }: Card): 0 | 1 | 2 =>
  rarity === "very-rare" ? 2 : rarity === "rare" ? 1 : 0;

export const isComplete = ({ set }: Card): boolean => set.length > 0;

export function timesOf(card: Card): Times {
  const burst = [0.72, 0.85, 1.25][tierOf(card)]!;
  const scored = card.score !== null;
  const plus = burst + (scored ? 1.2 : 0.7);
  const roll = scored ? Math.min(MAX_ROLL, 0.35 + card.points * 0.012) : 0;
  const done = plus + roll;
  const set = done + 0.3;
  const rest = isComplete(card) ? 5.6 : card.hurry ? 0.75 : 2.9;
  const end = set + rest;
  return {
    enter: 0.02,
    burst,
    launch: plus - 0.32,
    plus,
    roll,
    done,
    set,
    full: set + 0.5,
    end,
    duration: end + 0.5,
  };
}

export const rolled = (part: number): number => 1 - (1 - part) ** 2.2;

const rolledAt = (part: number): number => 1 - (1 - part) ** (1 / 2.2);

export function clicksOf({ plus, roll }: Times, points: number): { at: number; part: number }[] {
  const clicks = [];
  let last = -1;
  for (let point = 1; point <= points; point += 1) {
    const at = plus + roll * rolledAt(point / points);
    if (at - last >= 0.024) {
      clicks.push({ at, part: point / points });
      last = at;
    }
  }
  return clicks;
}

export const chimesOf = (points: number): number => Math.min(MAX_CHIMES, Math.ceil(points / 5));
