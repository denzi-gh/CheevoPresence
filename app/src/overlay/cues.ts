import { chimesOf, clicksOf, isComplete, tierOf, timesOf } from "./timing";
import type { Card, Cue, SampleName } from "./types";

const STEPS = [0, 2, 4, 5, 7];

export function cuesOf(card: Card): Cue[] {
  const times = timesOf(card);
  const { enter, burst, launch, plus, roll, done, set, full } = times;
  const tier = tierOf(card);
  const up = STEPS[Math.min(card.streak, STEPS.length - 1)]!;
  const cues: Cue[] = [];
  const play = (at: number, sample: SampleName, gain: number, semitones = 0, loose = 0): void => {
    cues.push({ at, sample, gain, semitones, loose });
  };

  play(enter, "clack", 0.4, 0, 1);
  play(enter + 0.16, "knock", 0.4, -3, 1);
  if (tier === 2) {
    [0.62, 0.48, 0.35, 0.23, 0.12].forEach((before, index) =>
      play(burst - before, "knock", 0.3 + index * 0.08, index),
    );
  }

  play(burst, "knock", 0.7, -5);
  play(burst, "drum", 0.5 + tier * 0.2, 4);
  play(burst, "chime", 0.75, up);
  play(burst, "bell", 0.3 + tier * 0.25, up - 3);
  if (tier > 0) {
    play(burst + 0.13, "chime", 0.7, up);
    play(burst + 0.26, "chime", 0.7, up + 5);
  }

  if (card.score !== null) {
    play(launch, "block", 0.4, 5, 1);
    play(plus, "knock", 0.8, -3);
    play(plus, "drum", 0.5, 6);
    for (const { at, part } of clicksOf(times, card.points)) {
      play(at, "click", 0.6 * (1 + 0.6 * part), 3 * part);
    }
    const chimes = chimesOf(card.points);
    for (let index = 0; index < chimes; index += 1) {
      play(plus + (roll * index) / chimes, "chime", 0.4, up - 5);
    }
    play(done, "bell", 0.6, up);
    play(done, "knock", 0.6);
  }
  if (card.added > 0) {
    play(set, "block", 0.5, 0, 1);
  }

  if (isComplete(card)) {
    for (let index = 0; index < 12; index += 1) {
      play(full + index * 0.075, "bell", 0.35 + index * 0.02, 0, 0.3);
      play(full + index * 0.075, "click", 0.5, 0, 1);
    }
    play(full + 0.95, "clack", 1, -5);
    play(full + 0.95, "drum", 1);
    play(full + 0.95, "bell", 0.8, -5);
    play(full + 0.95, "chime", 0.7, -5);
  }
  return cues;
}
