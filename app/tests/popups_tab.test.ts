import { describe, expect, it } from "vitest";
import type { System } from "../src/backend";
import { STATES } from "../src/boards/states";
import { byId, click, named, openWindow, saved, useWindow } from "./window";

const { settings: SETTINGS } = STATES.Popups!;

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

  it.each([
    ["Common", "common"],
    ["Rare", "rare"],
    ["Very rare", "very_rare"],
    ["Set mastered", "complete"],
  ])("plays the %s pop-up", async (name, sample) => {
    const calls = await openWindow("Popups");
    await click(named("button", name));
    expect(calls.at(-1)).toEqual({ command: "test_popup", args: { sample } });
  });
});
