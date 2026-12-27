import type { Corner, PopupSound } from "../backend";

export interface Unlocked {
  title: string;
  text: string;
  hardcore: boolean;
  badge: string | null;
  points: number;
  score: number | null;
}

export interface Progress {
  id: number;
  task: string;
  badge: string | null;
  before: number;
  now: number;
  target: number;
}

export interface FailedChallenge {
  title: string;
  text: string;
  badge: string | null;
}

export interface Rank {
  before: number | null;
  now: number;
  entries: number;
}

export interface Submitted {
  id: number;
  title: string;
  score: string;
  rank: Rank | null;
}

export type Card =
  | ({ kind: "unlocked" } & Unlocked)
  | ({ kind: "challenge_failed" } & FailedChallenge)
  | { kind: "leaderboard_started"; id: number; title: string; text: string }
  | { kind: "leaderboard_failed"; id: number; title: string }
  | ({ kind: "leaderboard_submitted" } & Submitted);

export type ChallengeState = "active" | "earned" | "failed";

export type Indicator =
  | ({ kind: "progress" } & Progress)
  | { kind: "challenge"; id: number; badge: string | null; state: ChallengeState }
  | { kind: "tracker"; id: number; display: string | null };

export type Popup = Card | Indicator;

export type Message =
  | { kind: "prepare"; badges: (string | null)[] }
  | { kind: "show"; popup: Popup; sound: PopupSound; volume: number; scale: number; corner: Corner }
  | { kind: "track"; id: number; display: string | null };

export type Part = "pop" | "tick" | "end";
export type SampleName = `${PopupSound}_${Part}`;

export interface Cue {
  at: number;
  sample: SampleName;
  gain: number;
  rate: number;
}

export type Clock = () => number;

export interface View {
  draw(t: number): void;
}
