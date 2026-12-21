import { emit } from "@tauri-apps/api/event";
import { describe, expect, it } from "vitest";
import type { Achievement, Snapshot, Unlock } from "../src/backend";
import { STATES } from "../src/boards/states";
import { byId, click, commands, named, openWindow, settle, text, useWindow } from "./window";

const GAME = STATES["G-Presence"]!.snapshot;

async function show(changes: Partial<Snapshot>): Promise<void> {
  await openWindow("G-Presence", { snapshot: { ...GAME, ...changes } });
}

function set(...unlocks: Unlock[]): Achievement[] {
  return unlocks.map((unlock) => ({ unlock, badge: null }));
}

function pictures(): HTMLImageElement[] {
  return Array.from(document.querySelectorAll<HTMLImageElement>("#mosaic img"));
}

function cells(kind: string): number {
  return document.querySelectorAll(`#mosaic .cell-${kind}`).length;
}

function hidden(id: string): boolean {
  return byId(id).hidden === true;
}

describe("the left pane", () => {
  useWindow();

  it("shows the running game", async () => {
    await openWindow("G-Presence");
    expect(text("game-title")).toBe("Metroid Fusion");
    expect(text("game-console")).toBe("Game Boy Advance");
    expect(text("rich-presence")).toBe("Exploring Sector 2 (TRO), 47 Missiles");
    expect([cells("unlocked"), cells("locked"), cells("stale")]).toEqual([31, 28, 0]);
    expect(byId("mosaic").getAttribute("aria-label")).toBe("31 of 59 achievements unlocked");
    expect(text("count").replace(/\s+/g, " ").trim()).toBe("31 of 59 in hardcore 6 h 12 min played");
    expect(hidden("now-note")).toBe(true);
  });

  it.each([
    ["G-Presence", "Shown on Discord", "live", "Updates every 60 s", "Disconnect"],
    ["Starting", "Starting…", "off", "Connecting to RetroAchievements and Discord", "Disconnect"],
    ["NotPlaying", "Not playing", "off", "Checks every 60 s", "Disconnect"],
    ["Stopped", "Stopped", "off", "", "Connect"],
    ["G-NotActive", "Not actively playing", "off", "No RetroAchievements activity for 10 min", ""],
    ["G-FirstRun", "Not connected", "off", "", ""],
    ["G-DiscordClosed", "Discord is not open", "warn", "Retrying every 60 s", "Try now"],
    ["DiscordRefused", "Discord connection failed", "warn", "Retrying every 60 s", "Try now"],
    ["ServerError", "Can't reach RetroAchievements", "warn", "HTTP 503. Retrying every 60 s", "Try now"],
    ["G-Logs", "Can't reach RetroAchievements", "warn", "Network unavailable. Retrying every 60 s", "Try now"],
    ["G-KeyRejected", "Invalid Web API key", "error", "Fix it under Account", ""],
  ])("describes %s", async (state, title, tone, sub, action) => {
    await openWindow(state);
    expect([text("status-title"), text("status-sub"), text("status-action")]).toEqual([title, sub, action]);
    expect(byId("status").dataset.tone).toBe(tone);
    expect(hidden("status-action")).toBe(action === "");
  });

  it("counts only hardcore unlocks in hardcore mode", async () => {
    const achievements = set("hardcore", "softcore", "locked");
    await show({ last_game: { ...GAME.last_game!, achievements } });
    expect([cells("unlocked"), cells("locked")]).toEqual([1, 2]);
    expect(text("count-rest")).toBe("of 3 in hardcore");
  });

  it.each([
    ["softcore", "of 3 in softcore"],
    [null, "of 3 unlocked"],
  ] as const)("counts every unlock in %s mode", async (mode, rest) => {
    const achievements = set("hardcore", "softcore", "locked");
    await show({ last_game: { ...GAME.last_game!, achievements, mode } });
    expect(cells("unlocked")).toBe(2);
    expect(text("count-rest")).toBe(rest);
  });

  it("puts the badges on the tiles, grey while they are locked", async () => {
    const achievements = set("hardcore", "locked", "locked");
    const badges = ["https://media.test/1", "https://media.test/2", null];
    await show({ last_game: { ...GAME.last_game!, achievements }, badges });
    expect(pictures().map((picture) => [picture.src, picture.hidden])).toEqual([
      ["https://media.test/1.png", true],
      ["https://media.test/2_lock.png", true],
    ]);
    pictures().forEach((picture) => picture.dispatchEvent(new Event("load")));
    expect(pictures().map((picture) => picture.hidden)).toEqual([false, false]);
  });

  it("keeps loaded badges and swaps the one that was just unlocked", async () => {
    const badges = ["https://media.test/1", "https://media.test/2"];
    const game = (...unlocks: Unlock[]): Snapshot => ({
      ...GAME,
      last_game: { ...GAME.last_game!, achievements: set(...unlocks) },
      badges,
    });
    await openWindow("G-Presence", { snapshot: game("hardcore", "locked") });
    const [first, second] = pictures();
    await emit("snapshot", game("hardcore", "hardcore"));
    expect(pictures()[0]).toBe(first);
    expect(pictures()[1]).not.toBe(second);
    expect(pictures()[1]!.src).toBe("https://media.test/2.png");
  });

  it("falls back to the plain tile and tries a missing badge again", async () => {
    await openWindow("G-Presence");
    pictures()[0]!.dispatchEvent(new Event("error"));
    expect(document.querySelector("#mosaic .cell")!.children).toHaveLength(0);
    await emit("snapshot", { ...GAME, wait_seconds: 90 });
    expect(document.querySelector("#mosaic .cell")!.children).toHaveLength(1);
  });

  it("keeps the last game in stale gold", async () => {
    await openWindow("G-NotActive");
    expect(text("game-title")).toBe("Metroid Fusion");
    expect([cells("unlocked"), cells("stale")]).toEqual([0, 31]);
    expect(byId("count").dataset.stale).toBe("true");
    expect(text("rich-presence")).toMatch(/^Last seen (13:04|1:04\sPM)$/);
  });

  it("names the day of an older game", async () => {
    const last_game = { ...GAME.last_game!, seen_at: "2026-03-05T12:00:00Z" };
    await show({ status: { kind: "not_active" }, last_game });
    expect(text("rich-presence")).toMatch(/^Last seen Mar 5, /);
  });

  it("keeps the tiles gold while Discord is closed", async () => {
    await openWindow("G-DiscordClosed");
    expect(cells("unlocked")).toBe(31);
    expect(text("rich-presence")).toBe("Exploring Sector 2 (TRO), 47 Missiles");
  });

  it.each([
    ["Stopped", "Presence is off"],
    ["Starting", "Looking for your game"],
    ["NotPlaying", "No game running"],
    ["G-FirstRun", "No game yet"],
  ])("shows no game in %s", async (state, title) => {
    await openWindow(state);
    expect(text("game-title")).toBe(title);
    expect(cells("empty")).toBe(56);
    expect([hidden("count"), hidden("rich-presence")]).toEqual([true, true]);
  });

  it("explains a game without achievements", async () => {
    await openWindow("NoAchievements");
    expect(text("now-note")).toBe("This game has no achievements yet.");
    expect([hidden("count"), cells("empty")]).toEqual([true, 56]);
  });

  it.each([
    [null, ""],
    [0, ""],
    [1500, "25 min played"],
    [3600, "1 h 0 min played"],
  ])("shows %s seconds of playtime as %j", async (playtime_seconds, played) => {
    await show({ last_game: { ...GAME.last_game!, playtime_seconds } });
    expect(text("playtime")).toBe(played);
  });

  it.each([
    [59, "8"],
    [64, "8"],
    [65, "9"],
    [213, "15"],
  ])("fits %i tiles into the square", async (count, columns) => {
    const achievements = set(...Array<Unlock>(count).fill("locked"));
    await show({ last_game: { ...GAME.last_game!, achievements } });
    expect(byId("mosaic").style.getPropertyValue("--columns")).toBe(columns);
  });

  it.each([
    ["G-Presence", "Disconnect", "disconnect"],
    ["Stopped", "Connect", "connect"],
    ["ServerError", "Try now", "try_now"],
  ])("runs the action of %s", async (state, action, command) => {
    const calls = await openWindow(state);
    await click(named("button", action));
    expect(calls.at(-1)?.command).toBe(command);
  });

  it("connects with the saved account", async () => {
    const calls = await openWindow("Stopped");
    await click(named("button", "Connect"));
    expect(calls.at(-1)).toEqual({ command: "connect", args: { username: "Denzi", key: null } });
  });

  it("tries again only once at a time", async () => {
    const calls = await openWindow("ServerError");
    const button = named("button", "Try now");
    await click(button);
    await click(button);
    await settle();
    expect(button.getAttribute("aria-disabled")).toBe("true");
    expect(commands(calls).filter((command) => command === "try_now")).toHaveLength(1);
  });
});
