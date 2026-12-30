import { CardView } from "./card";
import {
  ChallengeFailedView,
  FailedView,
  StartedView,
  SubmittedView,
} from "./notices";
import { messageTimes, submittedTimes, timesOf, type Times } from "./timing";
import type { Card, View } from "./types";

export function cardTimes(card: Card, hurry: boolean): Times {
  switch (card.kind) {
    case "unlocked":
      return timesOf(card, hurry);
    case "leaderboard_submitted":
      return submittedTimes(card, hurry);
    case "challenge_failed":
    case "leaderboard_started":
    case "leaderboard_failed":
      return messageTimes(hurry);
  }
}

export function viewOf(parent: HTMLElement, card: Card, times: Times): View {
  switch (card.kind) {
    case "unlocked":
      return new CardView(parent, card, times);
    case "challenge_failed":
      return new ChallengeFailedView(parent, card, times);
    case "leaderboard_started":
      return new StartedView(parent, card.title, card.text, times);
    case "leaderboard_failed":
      return new FailedView(parent, card.title, times);
    case "leaderboard_submitted":
      return new SubmittedView(parent, card, times);
  }
}
