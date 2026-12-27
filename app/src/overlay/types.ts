import type { Corner, PopupSound } from "../backend";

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
  | { kind: "show"; popup: Unlocked; sound: PopupSound; volume: number; scale: number; corner: Corner };

export type SampleName = `${PopupSound}_${"pop" | "tick" | "end"}`;

export interface Cue {
  at: number;
  sample: SampleName;
  gain: number;
}
