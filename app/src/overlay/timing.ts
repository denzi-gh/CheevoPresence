import type { Submitted, Unlocked } from "./types";

const FLY = 1;
const LAND = 1.32;
const MAX_ROLL = 1.2;
const REST = 2.4;
const SHORT_REST = 0.6;
const TICK_GAP = 0.07;
const POP = 0.02;
const EXIT = 0.25;
const MESSAGE = 3;
const SHORT_MESSAGE = 1.2;
const RANK_ROLL = 0.7;

export interface Times {
  pop: number;
  fly: number;
  land: number;
  done: number;
  end: number;
  duration: number;
}

export function timesOf({ points, score }: Unlocked, hurry: boolean): Times {
  const roll = score === null ? 0 : Math.min(MAX_ROLL, 0.35 + points * 0.012);
  const done = LAND + roll;
  const end = done + (hurry ? SHORT_REST : REST);
  return { pop: POP, fly: FLY, land: LAND, done, end, duration: end + EXIT };
}

export function messageTimes(hurry: boolean): Times {
  const end = hurry ? SHORT_MESSAGE : MESSAGE;
  return { pop: POP, fly: end, land: end, done: end, end, duration: end + EXIT };
}

export function submittedTimes({ rank }: Submitted, hurry: boolean): Times {
  const moves = rank !== null && rank.before !== null && rank.before !== rank.now;
  const done = moves ? FLY + RANK_ROLL : FLY;
  const end = done + (hurry ? SHORT_REST : REST);
  return { pop: POP, fly: FLY, land: FLY, done, end, duration: end + EXIT };
}

export const rolled = (part: number): number => 1 - (1 - part) ** 2.2;

export const fading = (since: number, speed: number): number =>
  since < 0 ? 0 : Math.exp(-speed * since);

export function glowAt(t: number, { land, done }: Times): number {
  return Math.min(1, 0.6 * fading(t - land, 6) + fading(t - done, 3));
}

const rolledAt = (part: number): number => 1 - (1 - part) ** (1 / 2.2);

export function ticksOf({ land, done }: Times, points: number): number[] {
  const ticks = [];
  let last = -1;
  for (let point = 1; point <= points; point += 1) {
    const at = land + (done - land) * rolledAt(point / points);
    if (at - last >= TICK_GAP && at < done - TICK_GAP / 2) {
      ticks.push(at);
      last = at;
    }
  }
  return ticks;
}
