import { element } from "./dom";
import { renderEmptyMosaic, renderMosaic } from "./mosaic";
import type { Snapshot, Status } from "./state";

type Tone = "live" | "warn" | "error" | "off";

const NO_GAME: Partial<Record<Status["kind"], [title: string, note: string]>> = {
  starting: ["Looking for your game", ""],
  not_playing: [
    "No game running",
    "Start a game in an emulator that supports RetroAchievements. It shows up here on the next check.",
  ],
  stopped: ["Presence is off", "Discord shows nothing from CheevoPresence until you connect again."],
};

const FIRST_RUN: [title: string, note: string] = [
  "No game yet",
  "Your current game and its achievements fill in here once you're connected.",
];

const CURRENT: Status["kind"][] = ["shown", "discord_not_open", "discord_refused"];

function statusLine(status: Status): [title: string, tone: Tone] {
  switch (status.kind) {
    case "stopped":
      return ["Stopped", "off"];
    case "missing_credentials":
      return ["Not connected", "off"];
    case "starting":
      return ["Starting…", "off"];
    case "shown":
      return ["Shown on Discord", "live"];
    case "not_playing":
      return ["Not playing", "off"];
    case "not_active":
      return ["Not actively playing", "off"];
    case "discord_not_open":
      return ["Discord is not open", "warn"];
    case "discord_refused":
      return ["Discord connection failed", "warn"];
    case "ra_failed":
      return status.error.kind === "invalid_key"
        ? ["Invalid Web API key", "error"]
        : ["Can't reach RetroAchievements", "warn"];
  }
}

export function showNow({ status, presence, last_game: game }: Snapshot): void {
  const [statusTitle, tone] = statusLine(status);
  element("status-title").textContent = statusTitle;
  element("status").dataset.tone = tone;

  const empty = NO_GAME[status.kind] ?? (game ? undefined : FIRST_RUN);
  const [title, note] = empty ?? [presence?.game_title ?? game?.title ?? "", ""];
  element("game-title").textContent = title;
  element("now-note").textContent = note;
  element("now-note").hidden = note === "";

  if (empty || !game) {
    renderEmptyMosaic(element("mosaic"));
  } else {
    renderMosaic(element("mosaic"), game.achievements, !CURRENT.includes(status.kind));
  }
}
