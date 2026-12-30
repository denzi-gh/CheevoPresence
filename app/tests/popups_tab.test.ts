import { describe, expect, it } from "vitest";
import type { EmulatorView, System } from "../src/backend";
import { emulator, STATES } from "../src/boards/states";
import { byId, click, commands, named, openWindow, saved, settle, text, useWindow } from "./window";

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
    ["unknown", "Open Dolphin once so it can be found", true],
    ["still_open", "Not set up. Close Dolphin first.", true],
    ["log_off", "Not set up", false],
    ["ready", "Ready", true],
  ] as [EmulatorView["state"], string, boolean][])("shows %s", async (state, words, hidden) => {
    await openWindow("Popups", { emulators: [emulator("dolphin", state)] });
    await openTab();
    expect(text("dolphin-state")).toBe(words);
    expect(byId("dolphin-set-up").hidden).toBe(hidden);
  });

  async function openSetup(name: string): Promise<HTMLDialogElement> {
    await openTab();
    await click(named("button", `${name} setup`));
    const dialog = byId<HTMLDialogElement>("emulator-setup");
    expect(dialog.open).toBe(true);
    expect(text("emulator-setup-title")).toBe(`${name} setup`);
    return dialog;
  }

  function rows(list = "emulator-setup-files"): string[] {
    return Array.from(
      document.querySelectorAll(`#${list} .row`),
      (row) => `${row.querySelector(".row-sub")!.textContent}: ${row.lastElementChild!.textContent}`,
    );
  }

  it("lists every setting that the setup changes, and where", async () => {
    await openWindow("Popups");
    await openSetup("Dolphin");
    expect(rows()).toEqual([
      "[Options] WriteToFile: False → True",
      "[Options] Verbosity: 1 → 4",
      "[Logs] RetroAchievements: Not set → True",
      "[Settings] LogRenderTimeToFile: Not set → True",
    ]);
    const paths = document.querySelectorAll(".setup-path");
    expect(Array.from(paths, (path) => path.textContent)).toEqual([
      "C:\\Dolphin-x64\\User\\Config\\Logger.ini",
      "C:\\Dolphin-x64\\User\\Config\\GFX.ini",
    ]);
  });

  it.each(["retroarch", "dolphin"] as const)("explains each setting of %s", async (name) => {
    const view = emulator(name, "log_off");
    await openWindow("Popups", { emulators: [view] });
    await openTab();
    await click(byId(`${name}-settings`));
    const titles = document.querySelectorAll("#emulator-setup-files .row-title");
    const keys = view.files.flatMap(({ changes }) => changes.map(({ key }) => key));
    expect(titles).toHaveLength(keys.length);
    titles.forEach((title, at) => expect(title.textContent).not.toBe(keys[at]));
  });

  it("marks what is set already", async () => {
    await openWindow("Popups");
    await openSetup("RetroArch");
    expect(rows()).toHaveLength(3);
    expect(rows().every((row) => row.endsWith(": Already set"))).toBe(true);
    expect(byId("emulator-setup-run").hidden).toBe(true);
  });

  it("changes nothing in RALibretro", async () => {
    await openWindow("Popups");
    await openSetup("RALibretro");
    expect(rows()).toEqual([]);
    expect(text("emulator-setup-files")).toContain("Nothing to change");
    expect(text("emulator-setup-log")).toBe("C:\\RALibretro\\RACache\\RALog.txt");
    expect(text("emulator-setup-notes")).toContain("Overlay Settings");
    expect(byId("emulator-setup-run").hidden).toBe(true);
  });

  it.each([
    ["unknown", "Open Dolphin once", true],
    ["still_open", "Close Dolphin first", true],
    ["log_off", "Not set up", false],
  ] as const)("offers the setup only when it can run: %s", async (state, words, hidden) => {
    await openWindow("Popups", { emulators: [emulator("dolphin", state)] });
    await openSetup("Dolphin");
    expect(text("emulator-setup-state")).toContain(words);
    expect(rows()).toHaveLength(4);
    expect(byId("emulator-setup-run").hidden).toBe(hidden);
  });

  it("asks before it sets an emulator up, and names each change", async () => {
    const emulators = [emulator("dolphin", "log_off")];
    const calls = await openWindow("Popups", { emulators });
    await openSetup("Dolphin");
    await click(byId("emulator-setup-run"));
    expect(byId<HTMLDialogElement>("setup-confirm").open).toBe(true);
    expect(text("setup-confirm-title")).toBe("This changes settings in Dolphin");
    expect(rows("setup-confirm-changes")).toEqual(rows());
    expect(commands(calls)).not.toContain("set_up_emulator");
    emulators[0] = emulator("dolphin");
    await click(byId("setup-confirm-run"));
    expect(byId<HTMLDialogElement>("setup-confirm").open).toBe(false);
    expect(commands(calls).slice(-2)).toEqual(["set_up_emulator", "emulators"]);
    expect(calls.at(-2)!.args).toEqual({ emulator: "dolphin" });
    expect(text("emulator-setup-state")).toBe("Ready");
    expect(text("dolphin-state")).toBe("Ready");
    expect(document.activeElement).toBe(byId("emulator-setup-close"));
  });

  it("sets an emulator up right from the list, after it asked", async () => {
    const emulators = [emulator("dolphin", "log_off")];
    const calls = await openWindow("Popups", { emulators });
    await openTab();
    await click(named("button", "Set up Dolphin"));
    expect(byId<HTMLDialogElement>("emulator-setup").open).toBe(false);
    expect(text("setup-confirm-title")).toBe("This changes settings in Dolphin");
    expect(rows("setup-confirm-changes")).toHaveLength(4);
    emulators[0] = emulator("dolphin");
    await click(byId("setup-confirm-run"));
    expect(commands(calls).slice(-2)).toEqual(["set_up_emulator", "emulators"]);
    expect(text("dolphin-state")).toBe("Ready");
    expect(document.activeElement).toBe(byId("dolphin-settings"));
  });

  it("says in the tab why the setup from the list failed", async () => {
    await openWindow("Popups", { fail: { set_up_emulator: "emulator_open" } });
    await openTab();
    await click(named("button", "Set up Dolphin"));
    await click(byId("setup-confirm-run"));
    expect(text("problem")).toBe("Close the emulator first.");
  });

  it("leaves out of the question what is set already", async () => {
    await openWindow("Popups", { emulators: [emulator("retroarch", "log_off")] });
    await openSetup("RetroArch");
    await click(byId("emulator-setup-run"));
    expect(rows("setup-confirm-changes")).toEqual([
      "log_verbosity: false → true",
      "log_to_file: false → true",
    ]);
  });

  it("changes nothing when you cancel", async () => {
    const calls = await openWindow("Popups");
    const dialog = await openSetup("Dolphin");
    await click(byId("emulator-setup-run"));
    await click(byId("setup-confirm-cancel"));
    expect(byId<HTMLDialogElement>("setup-confirm").open).toBe(false);
    expect(dialog.open).toBe(true);
    expect(commands(calls)).not.toContain("set_up_emulator");
  });

  it("puts the old values back after you agree", async () => {
    const emulators = [emulator("dolphin")];
    const calls = await openWindow("Popups", { emulators });
    await openSetup("Dolphin");
    await click(byId("emulator-setup-revert"));
    expect(text("setup-confirm-title")).toBe("This puts back settings in Dolphin");
    expect(rows("setup-confirm-changes")).toEqual([
      "[Options] WriteToFile: True → False",
      "[Options] Verbosity: 4 → 1",
      "[Logs] RetroAchievements: True → Not set",
      "[Settings] LogRenderTimeToFile: True → Not set",
    ]);
    emulators[0] = emulator("dolphin", "log_off");
    await click(byId("setup-confirm-run"));
    expect(commands(calls).slice(-2)).toEqual(["revert_emulator", "emulators"]);
    expect(text("emulator-setup-state")).toBe("Not set up");
    expect(byId("emulator-setup-revert").hidden).toBe(true);
  });

  it("reverts only while the emulator is closed", async () => {
    const open = { ...emulator("dolphin"), is_open: true };
    await openWindow("Popups", { emulators: [open] });
    await openSetup("Dolphin");
    expect(byId("emulator-setup-revert").hidden).toBe(true);
    expect(text("emulator-setup-state")).toBe("Ready. Close Dolphin to revert.");
  });

  it("offers no revert when nothing was changed", async () => {
    await openWindow("Popups");
    await openSetup("RALibretro");
    expect(byId("emulator-setup-revert").hidden).toBe(true);
  });

  it("says why an emulator can't be set up", async () => {
    await openWindow("Popups", { fail: { set_up_emulator: "emulator_open" } });
    const dialog = await openSetup("Dolphin");
    await click(byId("emulator-setup-run"));
    await click(byId("setup-confirm-run"));
    expect(text("emulator-setup-problem")).toContain("Close the emulator first");
    await click(byId("emulator-setup-close"));
    expect(dialog.open).toBe(false);
    await openSetup("RetroArch");
    expect(byId("emulator-setup-problem").hidden).toBe(true);
  });
});
