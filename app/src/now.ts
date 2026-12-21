import { bindArt } from "./art";
import type { ClearAfter, LastGame, RaError, Snapshot, Status } from "./backend";
import { element, setText } from "./dom";
import { renderEmptyMosaic, renderMosaic } from "./mosaic";

type Tone = "live" | "warn" | "error" | "off";

export type Action = "connect" | "disconnect" | "try_now";

interface StatusView {
  title: string;
  tone: Tone;
  sub?: string;
  action?: Action;
}

const ACTIONS: Record<Action, string> = {
  connect: "Connect",
  disconnect: "Disconnect",
  try_now: "Try now",
};

const FIRST_GAME = "Your current game and its achievements fill in here once you're connected.";

const NO_GAME: Partial<Record<Status["kind"], [title: string, note: string]>> = {
  starting: ["Looking for your game", ""],
  not_playing: [
    "No game running",
    "Start a game in an emulator that supports RetroAchievements. It shows up here on the next check.",
  ],
  stopped: ["Presence is off", "Discord shows nothing from CheevoPresence until you connect again."],
};

const RA_PROBLEMS: Record<RaError["kind"], string> = {
  timeout: "No answer in time",
  network: "Network unavailable",
  invalid_key: "",
  status: "HTTP error",
  unexpected_response: "Unexpected answer",
  failed: "The request failed",
};

const LIVE: Status["kind"][] = ["shown", "discord_not_open", "discord_refused"];

export function bindStatusAction(run: (action: Action) => Promise<void>): void {
  const button = element("status-action");
  button.addEventListener("click", async () => {
    if (button.ariaDisabled === "true") {
      return;
    }
    button.ariaDisabled = "true";
    await run(button.dataset.action as Action).finally(() => {
      button.ariaDisabled = null;
    });
  });
}

export function nowView(): (snapshot: Snapshot, clearAfter: ClearAfter) => void {
  const showArt = bindArt(element("game-art"));

  return (snapshot, clearAfter) => {
    showStatus(statusView(snapshot, clearAfter));
    const { status, last_game: game } = snapshot;
    const noGame = NO_GAME[status.kind];
    if (noGame || !game) {
      const [title, note] = noGame ?? ["No game yet", FIRST_GAME];
      const first = !noGame && status.kind === "missing_credentials";
      showArt(null);
      setText("game-title", title);
      setText("game-console", first ? "Connect your account first" : null);
      setText("rich-presence", null);
      setText("now-note", note);
      element("count").hidden = true;
      renderEmptyMosaic(element("mosaic"), title);
    } else {
      showArt(snapshot.game_image);
      showGame(snapshot, game, LIVE.includes(status.kind));
    }
  };
}

function showGame(snapshot: Snapshot, game: LastGame, live: boolean): void {
  const total = game.achievements.length;
  setText("game-title", snapshot.presence?.game_title ?? game.title);
  setText("game-console", game.console_name);
  setText("rich-presence", live ? snapshot.rich_presence : lastSeen(game.seen_at));
  setText("now-note", total === 0 ? "This game has no achievements yet." : null);
  element("count").hidden = total === 0;
  if (total === 0) {
    renderEmptyMosaic(element("mosaic"), "No achievements");
    return;
  }
  const count = renderMosaic(
    element("mosaic"),
    game.achievements,
    snapshot.badges,
    game.mode,
    !live,
  );
  element("count").dataset.stale = String(!live);
  setText("count-value", String(count));
  setText("count-rest", `of ${total} ${game.mode ? `in ${game.mode}` : "unlocked"}`);
  setText("playtime", playtime(game.playtime_seconds));
}

function showStatus({ title, tone, sub, action }: StatusView): void {
  element("status").dataset.tone = tone;
  setText("status-title", title);
  setText("status-sub", sub);
  const button = element("status-action");
  setText("status-action", action && ACTIONS[action]);
  button.dataset.action = action ?? "";
  button.classList.toggle("button-primary", action === "connect");
}

function statusView({ status, wait_seconds: wait }: Snapshot, clearAfter: ClearAfter): StatusView {
  const every = (what: string): string => (wait === null ? "" : `${what} every ${wait} s`);
  switch (status.kind) {
    case "stopped":
      return { title: "Stopped", tone: "off", action: "connect" };
    case "missing_credentials":
      return { title: "Not connected", tone: "off" };
    case "starting":
      return {
        title: "Starting…",
        tone: "off",
        sub: "Connecting to RetroAchievements and Discord",
        action: "disconnect",
      };
    case "shown":
      return {
        title: "Shown on Discord",
        tone: "live",
        sub: every("Updates"),
        action: "disconnect",
      };
    case "not_playing":
      return { title: "Not playing", tone: "off", sub: every("Checks"), action: "disconnect" };
    case "not_active":
      return {
        title: "Not actively playing",
        tone: "off",
        sub: `No RetroAchievements activity for ${clearAfter === 60 ? "1 h" : `${clearAfter} min`}`,
      };
    case "discord_not_open":
      return {
        title: "Discord is not open",
        tone: "warn",
        sub: every("Retrying"),
        action: "try_now",
      };
    case "discord_refused":
      return {
        title: "Discord connection failed",
        tone: "warn",
        sub: every("Retrying"),
        action: "try_now",
      };
    case "ra_failed": {
      const { kind, code } = status.error;
      if (kind === "invalid_key") {
        return { title: "Invalid Web API key", tone: "error", sub: "Fix it under Account" };
      }
      const problem = code === undefined ? RA_PROBLEMS[kind] : `HTTP ${code}`;
      return {
        title: "Can't reach RetroAchievements",
        tone: "warn",
        sub: [problem, every("Retrying")].filter(Boolean).join(". "),
        action: "try_now",
      };
    }
  }
}

function lastSeen(seenAt: string): string {
  const seen = new Date(seenAt);
  const time = seen.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  if (seen.toDateString() === new Date().toDateString()) {
    return `Last seen ${time}`;
  }
  return `Last seen ${seen.toLocaleDateString("en", { day: "numeric", month: "short" })}, ${time}`;
}

function playtime(seconds: number | null): string | null {
  if (!seconds) {
    return null;
  }
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  return `${hours ? `${hours} h ` : ""}${minutes % 60} min played`;
}
