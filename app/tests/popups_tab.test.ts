import { describe, expect, it } from "vitest";
import type { EmulatorView, System } from "../src/backend";
import { STATES } from "../src/boards/states";
import { byId, click, named, openWindow, saved, settle, text, useWindow } from "./window";

const { settings: SETTINGS } = STATES.Popups!;

async function openTab(): Promise<void> {
  await click(byId("tab-popups"));
}

async function openSettings(): Promise<void> {
  await openTab();
  await click(named("button", "Pop-Up Settings"));
}

describe("the pop-ups tab", () => {
  useWindow();

  it.each([
    ["windows", false],
    ["mac", true],
    ["linux", true],
  ] as [System, boolean][])("on %s is hidden: %s", async (system, hidden) => {
    await openWindow("Popups", { info: { version: "2.1.0", system } });
    expect(byId("tab-popups").hidden).toBe(hidden);
  });

  it("turns the pop-ups off", async () => {
    const calls = await openWindow("Popups");
    await click(named("switch", "Show pop-ups over the game"));
    expect(saved(calls)).toEqual([{ ...SETTINGS, show_popups: false }]);
  });

  it("changes the volume", async () => {
    const calls = await openWindow("Popups");
    await click(named("button", "Louder"));
    expect(byId("popup-volume").textContent!.trim()).toBe("80%");
    expect(saved(calls)).toEqual([{ ...SETTINGS, popup_volume: 80 }]);
  });

  it("changes the sound", async () => {
    const calls = await openWindow("Popups");
    const sound = byId<HTMLSelectElement>("popup-sound");
    expect(Array.from(sound.options, ({ text }) => text)).toEqual([
      "PS5 Style",
      "XBOX Style",
      "Steam Style",
    ]);
    sound.value = "xbox";
    sound.dispatchEvent(new Event("change"));
    await settle();
    expect(saved(calls)).toEqual([{ ...SETTINGS, popup_sound: "xbox" }]);
  });

  it.each([
    ["Hardcore", "hardcore"],
    ["Softcore", "softcore"],
    ["Test progress counter", "progress"],
    ["Test challenge indicator", "challenge"],
    ["Test challenge failed", "challenge_failed"],
    ["Test leaderboard started", "leaderboard_started"],
    ["Test leaderboard failed", "leaderboard_failed"],
    ["Test leaderboard submitted", "leaderboard_submitted"],
    ["Test leaderboard tracker", "tracker"],
  ])("plays the %s pop-up", async (name, sample) => {
    const calls = await openWindow("Popups");
    await openSettings();
    await click(named("button", name));
    expect(calls.at(-1)).toEqual({ command: "test_popup", args: { sample } });
  });

  it("keeps the settings of each pop-up folded until you open them", async () => {
    await openWindow("Popups");
    const toggle = named("button", "Pop-Up Settings");
    const test = byId("popup-settings");
    const state = () => [test.hidden, toggle.getAttribute("aria-expanded")];
    expect(state()).toEqual([true, "false"]);
    expect(document.querySelectorAll("[data-sample]")).toHaveLength(
      test.querySelectorAll("[data-sample]").length,
    );
    await click(toggle);
    expect(state()).toEqual([false, "true"]);
    await click(toggle);
    expect(state()).toEqual([true, "false"]);
  });

  it.each([
    ["Achievement unlock", "show_popup_unlocked", "true"],
    ["Leaderboard started", "show_popup_leaderboard_started", "true"],
    ["Leaderboard failed", "show_popup_leaderboard_failed", "true"],
    ["Leaderboard submitted", "show_popup_leaderboard_submitted", "true"],
    ["Leaderboard tracker Experimental", "show_popup_tracker", "false"],
  ] as const)("switches only %s", async (name, setting, checked) => {
    const calls = await openWindow("Popups");
    await openSettings();
    const toggle = named("switch", name);
    expect(toggle.closest("[hidden]")).toBeNull();
    expect(toggle.getAttribute("aria-checked")).toBe(checked);
    await click(toggle);
    expect(saved(calls)).toEqual([{ ...SETTINGS, [setting]: !SETTINGS[setting] }]);
  });

  it.each(["Progress counter", "Challenge indicator", "Challenge failed"])(
    "hides %s and keeps it off",
    async (name) => {
      await openWindow("Popups");
      await openSettings();
      const toggle = named("switch", name);
      expect(toggle.closest<HTMLElement>(".row")!.hidden).toBe(true);
      expect(toggle.getAttribute("aria-checked")).toBe("false");
    },
  );

  it("plays a test although its pop-up is off", async () => {
    const calls = await openWindow("Popups", {
      settings: { ...SETTINGS, show_popup_leaderboard_failed: false },
    });
    await openSettings();
    await click(named("button", "Test leaderboard failed"));
    expect(calls.at(-1)!.args).toEqual({ sample: "leaderboard_failed" });
  });

  it("leaves a shown tracker alone when the settings fold", async () => {
    const calls = await openWindow("Popups");
    await openSettings();
    const tracker = named("button", "Test leaderboard tracker");
    await click(tracker);
    const sent = calls.filter(({ command }) => command === "test_popup").length;
    await click(named("button", "Pop-Up Settings"));
    expect(calls.filter(({ command }) => command === "test_popup")).toHaveLength(sent);
    expect(tracker.getAttribute("aria-pressed")).toBe("true");
  });

  it("says that the leaderboard tracker is experimental", async () => {
    await openWindow("Popups");
    expect(byId("popup-settings").querySelector(".tag")!.textContent).toBe("Experimental");
  });

  it("offers to hide what stays on screen", async () => {
    await openWindow("Popups");
    await openSettings();
    const tracker = named("button", "Test leaderboard tracker");
    await click(tracker);
    expect(tracker.textContent).toBe("Hide");
    expect(tracker.getAttribute("aria-pressed")).toBe("true");
    const failed = named("button", "Test leaderboard failed");
    await click(failed);
    expect(failed.textContent).toBe("Test");
  });

  it.each([
    ["Fail the challenge", "challenge_lost"],
    ["Earn the challenge", "challenge_earned"],
  ])("ends a shown challenge: %s", async (name, sample) => {
    const calls = await openWindow("Popups");
    await openSettings();
    const show = named("button", "Test challenge indicator");
    await click(show);
    expect(show.hidden).toBe(true);
    await click(named("button", name));
    expect(calls.at(-1)).toEqual({ command: "test_popup", args: { sample } });
    expect(show.hidden).toBe(false);
    expect(named("button", name).hidden).toBe(true);
  });

  it("moves the pop-up to another corner", async () => {
    const calls = await openWindow("Popups");
    const corner = byId<HTMLSelectElement>("popup-corner");
    corner.value = "top_left";
    corner.dispatchEvent(new Event("change"));
    await settle();
    expect(saved(calls)).toEqual([{ ...SETTINGS, popup_corner: "top_left" }]);
  });

  it.each([
    ["unknown", "Open Dolphin once so CheevoPresence can find it", true],
    ["still_open", "Doesn't write down everything yet. Close Dolphin to set it up.", true],
    ["log_off", "Doesn't write down everything yet", false],
    ["ready", "Ready", true],
  ] as [EmulatorView["state"], string, boolean][])("shows %s", async (state, words, hidden) => {
    await openWindow("Popups", { emulators: [{ emulator: "dolphin", state }] });
    await openTab();
    expect(text("dolphin-state")).toBe(words);
    expect(byId("dolphin-set-up").hidden).toBe(hidden);
  });

  it("says that RALibretro is ready", async () => {
    await openWindow("Popups");
    await openTab();
    expect(text("ralibretro-state")).toBe("Ready");
    expect(byId("ralibretro-set-up").hidden).toBe(true);
  });

  it("sets an emulator up and looks again", async () => {
    const calls = await openWindow("Popups");
    await openTab();
    await click(named("button", "Set up Dolphin"));
    expect(calls.slice(-2).map(({ command }) => command)).toEqual(["set_up_emulator", "emulators"]);
    expect(calls.at(-2)!.args).toEqual({ emulator: "dolphin" });
    expect(byId("problem").hidden).toBe(true);
  });

  it("says why an emulator can't be set up", async () => {
    await openWindow("Popups", { fail: { set_up_emulator: "emulator_open" } });
    await openTab();
    await click(named("button", "Set up Dolphin"));
    expect(text("problem")).toContain("Close the emulator first");
  });
});
