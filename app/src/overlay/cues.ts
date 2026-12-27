import type { PopupSound } from "../backend";
import { ticksOf, type Times } from "./timing";
import type { Cue, Unlocked } from "./types";

const GAINS: Record<PopupSound, { pop: number; tick: number; end: number }> = {
  ps5: { pop: 0.74, tick: 0.11, end: 0.51 },
  xbox: { pop: 1.48, tick: 0.26, end: 1.02 },
  steam: { pop: 1.08, tick: 0.19, end: 0.74 },
};

export function cuesOf({ points, score }: Unlocked, times: Times, sound: PopupSound): Cue[] {
  const gains = GAINS[sound];
  const cues: Cue[] = [{ at: times.pop, sample: `${sound}_pop`, gain: gains.pop }];
  if (score === null) {
    return cues;
  }
  for (const at of ticksOf(times, points)) {
    cues.push({ at, sample: `${sound}_tick`, gain: gains.tick });
  }
  cues.push({ at: times.done, sample: `${sound}_end`, gain: gains.end });
  return cues;
}
