import { emit } from "@tauri-apps/api/event";
import { describe, expect, it, vi } from "vitest";
import type { Snapshot } from "../src/backend";
import { STATES } from "../src/boards/states";
import { byId, click, named, openWindow, saved, settle, text, useWindow } from "./window";

const GAME = STATES["G-Presence"]!.snapshot;

const SWITCHES = [
  ["Achievement progress", "show_achievement_progress"],
  ["Total playtime as timer", "show_total_playtime"],
  ["Console in game title", "show_console_name_in_title"],
  ["Hide game type tags", "strip_game_type_from_title"],
  ["Game page", "show_gamepage_button"],
  ["Profile", "show_profile_button"],
  ["Developer activity as title", "use_retroachievements_developer_titles"],
  ["Created sets button", "show_developer_sets_button"],
  ["Start with Windows", "start_on_boot"],
] as const;

describe("the presence tab", () => {
  useWindow();

  it.each(SWITCHES)("saves %s at once", async (name, setting) => {
    const calls = await openWindow("G-Presence");
    const before = STATES["G-Presence"]!.settings[setting];
    const control = named("switch", name);
    expect(control.getAttribute("aria-checked")).toBe(String(before));
    await click(control);
    expect(control.getAttribute("aria-checked")).toBe(String(!before));
    expect(saved(calls)).toEqual([{ ...STATES["G-Presence"]!.settings, [setting]: !before }]);
  });

  it("updates the preview with every switch", async () => {
    const calls = await openWindow("G-Presence");
    await click(named("switch", "Console in game title"));
    const preview = calls.filter(({ command }) => command === "preview").at(-1)!;
    expect(preview.args).toMatchObject({
      settings: { show_console_name_in_title: true },
      developing: false,
    });
  });

  it("shows what Discord shows", async () => {
    await openWindow("G-Presence");
    expect(byId("preview").hidden).toBe(false);
    expect(byId("no-preview").hidden).toBe(true);
    expect(text("discord-name")).toBe("Metroid Fusion");
    expect(text("discord-details")).toBe("Exploring Sector 2 (TRO), 47 Missiles");
    expect(text("discord-state")).toBe("🏆 Hardcore (31 of 59)");
    const buttons = Array.from(byId("discord-buttons").children, (button) => button.textContent);
    expect(buttons).toEqual(["View on RetroAchievements", "Denzi's RA Page"]);
  });

  it.each([
    [0, "0:00"],
    [75, "1:15"],
    [22_360, "6:12:40"],
  ])("counts %i seconds as %s and keeps going", async (seconds, elapsed) => {
    vi.setSystemTime(new Date("2026-12-21T12:00:00Z"));
    const started_at = Date.now() / 1000 - seconds;
    const { activity } = STATES["G-Presence"]!;
    await openWindow("G-Presence", {
      activity: { ...activity, playing: { ...activity.playing, started_at } },
    });
    expect(text("discord-elapsed")).toBe(elapsed);
    vi.advanceTimersByTime(1000);
    expect(text("discord-elapsed")).not.toBe(elapsed);
  });

  it("switches the preview to developing", async () => {
    await openWindow("G-Presence");
    await click(named("button", "Developing"));
    expect(named("button", "Developing").getAttribute("aria-pressed")).toBe("true");
    expect(text("discord-name")).toBe("Developing RetroAchievements");
    expect(byId("discord-state").hidden).toBe(true);
  });

  it("starts with developing while a developer works on a set", async () => {
    await openWindow("Developing");
    expect(text("discord-name")).toBe("Developing RetroAchievements");
  });

  it("follows the real activity again after it changes", async () => {
    await openWindow("G-Presence");
    await click(named("button", "Developing"));
    await emit("snapshot", GAME);
    await settle();
    expect(text("discord-name")).toBe("Developing RetroAchievements");
    await emit("snapshot", { ...GAME, status: { kind: "not_playing" }, presence: null });
    await emit("snapshot", GAME);
    await settle();
    expect(text("discord-name")).toBe("Metroid Fusion");
  });

  it("hides the developer box from everyone else", async () => {
    await openWindow("NoRole");
    expect(byId("developer").hidden).toBe(true);
    expect(byId("preview-as").hidden).toBe(true);
    expect(byId("account-role").hidden).toBe(true);
  });

  it.each([
    ["developer", "Developer"],
    ["junior_developer", "Junior Developer"],
    ["code_reviewer", "Code Reviewer"],
    ["artist", "Developer"],
    [null, "Developer"],
  ])("labels the role %s", async (role, label) => {
    await openWindow("G-Presence", { snapshot: { ...GAME, role } });
    expect(text("developer-role")).toBe(label);
    expect(text("account-role")).toBe(label);
  });

  it.each([
    ["Starting", "Nothing is shown on Discord yet.", "CheevoPresence is looking for your game.", "off"],
    [
      "NotPlaying",
      "Nothing is shown on Discord.",
      "Start a game in an emulator that supports RetroAchievements.",
      "off",
    ],
    ["Stopped", "Presence is off.", "Connect again to show your game on Discord.", "off"],
    ["G-FirstRun", "Nothing is shown on Discord.", "Connect your account first.", "off"],
    ["DiscordRefused", "Nothing is shown on Discord.", "Discord didn't accept the connection.", "warn"],
    [
      "ServerError",
      "Cleared from Discord.",
      "It comes back as soon as RetroAchievements answers again.",
      "warn",
    ],
    ["G-KeyRejected", "Cleared from Discord.", "Your key needs a fix under Account.", "error"],
    [
      "G-DiscordClosed",
      "Nothing is shown on Discord.",
      "The Discord desktop app isn't running on this PC. Start it and CheevoPresence connects on its own. Discord in a browser can't show activity.",
      "warn",
    ],
    [
      "G-NotActive",
      "Cleared from Discord.",
      "After 10 minutes without RetroAchievements activity the presence is removed. It comes back on your next activity.",
      "off",
    ],
  ])("explains why nothing is shown in %s", async (state, title, reason, tone) => {
    await openWindow(state);
    expect([byId("preview").hidden, byId("no-preview").hidden]).toEqual([true, false]);
    expect([text("no-preview-title"), text("no-preview-text")]).toEqual([title, reason]);
    expect(byId("no-preview").dataset.tone).toBe(tone);
  });

  it("leads to the setting that cleared the presence", async () => {
    await openWindow("G-NotActive");
    await click(named("link", "Change the time"));
    expect(byId("panel-app").hidden).toBe(false);
    expect(document.activeElement).toBe(byId("clear-after"));
  });

  it("shows a card again when the game is back", async () => {
    const calls = await openWindow("G-NotActive");
    const back: Snapshot = { ...GAME, status: { kind: "starting" } };
    await emit("snapshot", back);
    expect(text("no-preview-title")).toBe("Nothing is shown on Discord yet.");
    expect(calls.map(({ command }) => command)).not.toContain("preview");
  });
});
