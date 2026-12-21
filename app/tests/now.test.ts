import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it } from "vitest";
import { showNow } from "../src/now";
import type { Snapshot, Unlock } from "../src/state";

const html = readFileSync("index.html", "utf8");

const LAST_GAME: Snapshot["last_game"] = {
  title: "Metroid Fusion",
  achievements: ["hardcore", "softcore", "locked"],
};

function show(status: Snapshot["status"], rest: Partial<Snapshot> = {}): void {
  showNow({ status, presence: null, last_game: null, ...rest });
}

function text(id: string): string {
  return document.getElementById(id)!.textContent!;
}

function cells(kind: string): number {
  return document.querySelectorAll(`#mosaic .cell-${kind}`).length;
}

describe("the left pane", () => {
  beforeEach(() => {
    document.body.innerHTML = new DOMParser().parseFromString(html, "text/html").body.innerHTML;
  });

  it("shows the game with gold tiles while Discord shows it", () => {
    show({ kind: "shown" }, { presence: { game_title: "Metroid Fusion" }, last_game: LAST_GAME });
    expect(text("game-title")).toBe("Metroid Fusion");
    expect(document.getElementById("now-note")!.hidden).toBe(true);
    expect([cells("unlocked"), cells("locked"), cells("stale")]).toEqual([2, 1, 0]);
    expect(document.getElementById("mosaic")!.getAttribute("aria-label")).toBe("2 of 3 achievements unlocked");
    expect(text("status-title")).toBe("Shown on Discord");
    expect(document.getElementById("status")!.dataset.tone).toBe("live");
  });

  it.each([
    [{ kind: "not_active" }, "Not actively playing", "off"],
    [{ kind: "missing_credentials" }, "Not connected", "off"],
    [{ kind: "ra_failed", error: { kind: "network" } }, "Can't reach RetroAchievements", "warn"],
    [{ kind: "ra_failed", error: { kind: "invalid_key" } }, "Invalid Web API key", "error"],
  ] as [Snapshot["status"], string, string][])("keeps the last game in stale gold: %j", (status, title, tone) => {
    show(status, { last_game: LAST_GAME });
    expect(text("game-title")).toBe("Metroid Fusion");
    expect([cells("unlocked"), cells("stale")]).toEqual([0, 2]);
    expect(text("status-title")).toBe(title);
    expect(document.getElementById("status")!.dataset.tone).toBe(tone);
  });

  it("keeps the tiles gold while Discord is closed", () => {
    show({ kind: "discord_not_open" }, { last_game: LAST_GAME });
    expect(cells("unlocked")).toBe(2);
    expect(text("status-title")).toBe("Discord is not open");
  });

  it.each([
    ["stopped", "Presence is off"],
    ["starting", "Looking for your game"],
    ["not_playing", "No game running"],
  ] as const)("shows no game while %s", (kind, title) => {
    show({ kind }, { last_game: LAST_GAME });
    expect(text("game-title")).toBe(title);
    expect(cells("empty")).toBe(56);
  });

  it("explains itself before the first game", () => {
    show({ kind: "missing_credentials" });
    expect(text("game-title")).toBe("No game yet");
    expect(document.getElementById("now-note")!.hidden).toBe(false);
    expect(cells("empty")).toBe(56);
  });

  it.each([
    [59, "8"],
    [64, "8"],
    [65, "9"],
    [213, "15"],
  ])("fits %i tiles into the square", (count, columns) => {
    const achievements = Array<Unlock>(count).fill("locked");
    show({ kind: "discord_not_open" }, { last_game: { title: "Big set", achievements } });
    expect(document.getElementById("mosaic")!.style.getPropertyValue("--columns")).toBe(columns);
  });
});
