import { bindArt } from "./art";
import {
  backend,
  type Activity,
  type ClearAfter,
  type Snapshot,
  type Status,
  type System,
} from "./backend";
import { bindSegmented, pressSegment } from "./controls/segmented";
import { element, setText } from "./dom";
import type { SettingsStore } from "./settings";

const NOTHING = "Nothing is shown on Discord.";
const CLEARED = "Cleared from Discord.";

type Nothing = [title: string, text: string, tone?: "warn" | "error"];

export function previewView(store: SettingsStore, system: System): (snapshot: Snapshot) => void {
  const showLarge = bindArt(element("discord-large"));
  const showSmall = bindArt(element("discord-small"));
  let snapshot: Snapshot | undefined;
  let picked: boolean | undefined;
  let requests = 0;
  let clock: number | undefined;

  const showActivity = (activity: Activity): void => {
    setText("discord-name", activity.name);
    setText("discord-details", activity.details);
    setText("discord-state", stateLine(activity));
    showLarge(activity.large_image);
    showSmall(activity.small_image);
    element("discord-buttons").replaceChildren(
      ...activity.buttons.map(({ label }) => {
        const button = document.createElement("span");
        button.textContent = label;
        return button;
      }),
    );
    clearInterval(clock);
    const { started_at: startedAt } = activity;
    element("discord-timer").hidden = startedAt === null;
    if (startedAt !== null) {
      const tick = (): void => setText("discord-elapsed", elapsed(startedAt));
      tick();
      clock = window.setInterval(tick, 1000);
    }
  };

  const showShown = async ({ presence }: Snapshot): Promise<void> => {
    const developing = picked ?? presence?.developing ?? false;
    pressSegment(element("preview-as"), developing ? "developing" : "playing");
    const request = ++requests;
    const activity = await backend.preview(store.current, developing);
    if (request === requests && activity) {
      showActivity(activity);
      element("preview").hidden = false;
      element("no-preview").hidden = true;
    }
  };

  const showNothing = ({ status }: Snapshot): void => {
    requests += 1;
    clearInterval(clock);
    element("preview").hidden = true;
    element("no-preview").hidden = false;
    const [title, text, tone] = nothing(status, store.current.clear_after, system);
    element("no-preview").dataset.tone = tone ?? "off";
    setText("no-preview-title", title);
    setText("no-preview-text", text);
    element("change-time").hidden = status.kind !== "not_active";
  };

  const update = (): void => {
    if (snapshot?.status.kind === "shown") {
      void showShown(snapshot);
    } else if (snapshot) {
      showNothing(snapshot);
    }
  };

  bindSegmented(element("preview-as"), (value) => {
    picked = value === "developing";
    update();
  });
  store.follow(update);

  return (next) => {
    if (snapshot?.presence?.developing !== next.presence?.developing) {
      picked = undefined;
    }
    snapshot = next;
    element("preview-as").hidden = next.status.kind !== "shown" || !next.dev_mode;
    update();
  };
}

function nothing(status: Status, clearAfter: ClearAfter, system: System): Nothing {
  switch (status.kind) {
    case "starting":
      return ["Nothing is shown on Discord yet.", "CheevoPresence is looking for your game."];
    case "stopped":
      return ["Presence is off.", "Connect again to show your game on Discord."];
    case "missing_credentials":
      return [NOTHING, "Connect your account first."];
    case "not_active": {
      const time = clearAfter === 60 ? "1 hour" : `${clearAfter} minutes`;
      return [
        CLEARED,
        `After ${time} without RetroAchievements activity the presence is removed. It comes back on your next activity.`,
      ];
    }
    case "discord_not_open": {
      const computer = system === "mac" ? "Mac" : "PC";
      return [
        NOTHING,
        `The Discord desktop app isn't running on this ${computer}. Start it and CheevoPresence connects on its own. Discord in a browser can't show activity.`,
        "warn",
      ];
    }
    case "discord_refused":
      return [NOTHING, "Discord didn't accept the connection.", "warn"];
    case "ra_failed":
      return status.error.kind === "invalid_key"
        ? [CLEARED, "Your key needs a fix under Account.", "error"]
        : [CLEARED, "It comes back as soon as RetroAchievements answers again.", "warn"];
    default:
      return [NOTHING, "Start a game in an emulator that supports RetroAchievements."];
  }
}

function stateLine({ state, party }: Activity): string {
  return party ? `${state} (${party.size} of ${party.max})`.trim() : state;
}

function elapsed(startedAt: number): string {
  const seconds = Math.max(0, Math.floor(Date.now() / 1000) - startedAt);
  const two = (value: number): string => String(value).padStart(2, "0");
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor(seconds / 60) % 60;
  const rest = two(seconds % 60);
  return hours ? `${hours}:${two(minutes)}:${rest}` : `${minutes}:${rest}`;
}
