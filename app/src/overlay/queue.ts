import type { Card } from "./types";

export function enqueue(waiting: Card[], card: Card): void {
  if (isAttempt(card)) {
    const outdated = waiting.findIndex((other) => isAttempt(other) && other.id === card.id);
    if (outdated >= 0) {
      waiting.splice(outdated, 1);
    }
  }
  waiting.push(card);
}

type Attempt = Extract<Card, { kind: "leaderboard_started" | "leaderboard_failed" }>;

function isAttempt(card: Card): card is Attempt {
  return card.kind === "leaderboard_started" || card.kind === "leaderboard_failed";
}
