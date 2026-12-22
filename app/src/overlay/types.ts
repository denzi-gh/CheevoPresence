import type { Corner } from "../backend";

export type Rarity = "common" | "rare" | "very-rare";

export interface Unlocked {
  title: string;
  text: string;
  hardcore: boolean;
  rarity: Rarity;
  percent: number | null;
  badge: string | null;
  points: number;
  score: number | null;
  earned: number;
  total: number;
  fresh: boolean;
  set: (string | null)[];
}

export type Message =
  | { kind: "prepare"; badges: (string | null)[] }
  | { kind: "show"; popup: Unlocked; volume: number; scale: number; corner: Corner };

export interface Card extends Unlocked {
  added: number;
  streak: number;
  hurry: boolean;
}

export type SampleName = "bell" | "block" | "chime" | "clack" | "click" | "drum" | "knock";

export interface Cue {
  at: number;
  sample: SampleName;
  gain: number;
  semitones?: number;
  loose?: number;
}
