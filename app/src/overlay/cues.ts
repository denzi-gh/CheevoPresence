import { clicksOf, type Times } from "./timing";
import type { Cue, Unlocked } from "./types";

const MAX_CHIMES = 8;

export function cuesOf({ points, score }: Unlocked, times: Times): Cue[] {
  const { pop, fly, land, done } = times;
  const cues: Cue[] = [
    { at: pop, sample: "knock", gain: 0.7, semitones: -5 },
    { at: pop, sample: "drum", gain: 0.5, semitones: 4 },
    { at: pop, sample: "chime", gain: 0.75 },
    { at: pop, sample: "bell", gain: 0.35, semitones: -3 },
  ];
  if (score === null) {
    return cues;
  }
  cues.push(
    { at: fly, sample: "block", gain: 0.4, semitones: 5 },
    { at: land, sample: "knock", gain: 0.8, semitones: -3 },
  );
  for (const { at, part } of clicksOf(times, points)) {
    cues.push({ at, sample: "click", gain: 0.6 * (1 + 0.6 * part), semitones: 3 * part });
  }
  const chimes = Math.min(MAX_CHIMES, Math.ceil(points / 5));
  for (let index = 0; index < chimes; index += 1) {
    const at = land + ((done - land) * index) / chimes;
    cues.push({ at, sample: "chime", gain: 0.4, semitones: -5 });
  }
  cues.push({ at: done, sample: "bell", gain: 0.6 }, { at: done, sample: "knock", gain: 0.6 });
  return cues;
}
