import type { Corner } from "../backend";

export interface Unlocked {
  title: string;
  text: string;
  hardcore: boolean;
  badge: string | null;
  points: number;
  score: number | null;
}

export type Message =
  | { kind: "prepare"; badges: (string | null)[] }
  | { kind: "show"; popup: Unlocked; volume: number; scale: number; corner: Corner };

export type SampleName = "bell" | "block" | "chime" | "click" | "drum" | "knock";

export interface Cue {
  at: number;
  sample: SampleName;
  gain: number;
  semitones?: number;
}
