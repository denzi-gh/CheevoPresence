import type { PopupSound } from "../backend";
import { ticksOf, type Times } from "./timing";
import type { Cue, Part, Popup, Unlocked } from "./types";

const GAINS: Record<PopupSound, Record<Part, number>> = {
  ps5: { pop: 0.74, tick: 0.11, end: 0.51 },
  xbox: { pop: 1.48, tick: 0.26, end: 1.02 },
  steam: { pop: 1.08, tick: 0.19, end: 0.74 },
};
const RANK_TICKS = 8;
const PROGRESS_COUNTED = 0.8;

export function cuesOf({ points, score }: Unlocked, times: Times, sound: PopupSound): Cue[] {
  const cue = cueOf(sound);
  const cues = [cue("pop", times.pop)];
  if (score === null) {
    return cues;
  }
  for (const at of ticksOf(times, points)) {
    cues.push(cue("tick", at));
  }
  cues.push(cue("end", times.done));
  return cues;
}

export function popupCues(popup: Popup, times: Times, sound: PopupSound): Cue[] {
  const cue = cueOf(sound);
  switch (popup.kind) {
    case "unlocked":
      return cuesOf(popup, times, sound);
    case "progress":
      return [cue("tick", times.pop, 2), cue("tick", PROGRESS_COUNTED, 3, 1.25)];
    case "leaderboard_started":
      return [cue("pop", times.pop, 0.7)];
    case "challenge_failed":
    case "leaderboard_failed":
      return [cue("end", times.pop, 0.8, 0.6)];
    case "leaderboard_submitted": {
      const ticks = times.done > times.land ? ticksOf(times, RANK_TICKS) : [];
      return [cue("pop", times.pop), ...ticks.map((at) => cue("tick", at)), cue("end", times.done)];
    }
    case "challenge":
      return popup.state === "active" ? [cue("tick", times.pop, 3)] : [];
    case "tracker":
      return [];
  }
}

function cueOf(sound: PopupSound): (part: Part, at: number, loud?: number, rate?: number) => Cue {
  return (part, at, loud = 1, rate = 1) => ({
    at,
    sample: `${sound}_${part}`,
    gain: GAINS[sound][part] * loud,
    rate,
  });
}
