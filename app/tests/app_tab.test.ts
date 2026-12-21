import { describe, expect, it } from "vitest";
import type { System } from "../src/backend";
import { STATES } from "../src/boards/states";
import { THEMES } from "../src/theme";
import { byId, click, named, openWindow, saved, settle, text, useWindow } from "./window";

const { settings: SETTINGS } = STATES["G-App"]!;

async function choose(id: string, value: string): Promise<void> {
  const select = byId<HTMLSelectElement>(id);
  select.value = value;
  select.dispatchEvent(new Event("change"));
  await settle();
}

describe("the app tab", () => {
  useWindow();

  it("shows the saved settings", async () => {
    await openWindow("G-App", { settings: { ...SETTINGS, theme: "moss", clear_after: "never" } });
    expect(document.documentElement.dataset.theme).toBe("moss");
    expect(byId<HTMLSelectElement>("theme").value).toBe("moss");
    expect(byId<HTMLSelectElement>("clear-after").value).toBe("never");
    expect(text("version")).toBe("CheevoPresence 2.0.0");
  });

  it.each(THEMES)("applies and saves the theme %s", async (theme) => {
    const calls = await openWindow("G-App");
    await choose("theme", theme);
    expect(document.documentElement.dataset.theme).toBe(theme);
    expect(saved(calls)).toEqual([{ ...SETTINGS, theme }]);
  });

  it.each([
    ["never", "never"],
    ["3", 3],
    ["60", 60],
  ])("saves %s as the time to clear", async (value, clear_after) => {
    const calls = await openWindow("G-App");
    await choose("clear-after", value);
    expect(saved(calls)).toEqual([{ ...SETTINGS, clear_after }]);
  });

  it.each([
    [60, "Longer", 75],
    [60, "Shorter", 45],
    [50, "Longer", 60],
    [50, "Shorter", 45],
    [110, "Longer", 120],
  ])("steps from %i s with %s", async (interval, button, expected) => {
    const calls = await openWindow("G-App", { settings: { ...SETTINGS, interval } });
    await click(named("button", button));
    expect(byId("interval").textContent!.trim()).toBe(`${expected} s`);
    expect(saved(calls)).toEqual([{ ...SETTINGS, interval: expected }]);
  });

  it.each([
    [120, "Longer"],
    [45, "Shorter"],
  ])("stops at %i s", async (interval, button) => {
    const calls = await openWindow("G-App", { settings: { ...SETTINGS, interval } });
    expect(named("button", button).getAttribute("aria-disabled")).toBe("true");
    await click(named("button", button));
    expect(saved(calls)).toEqual([]);
  });

  it.each([
    ["windows", "Start with Windows", "Opens in the tray", "following Windows"],
    ["mac", "Open at login", "Opens in the menu bar", "following macOS"],
    ["linux", "Start at login", "Opens in the tray", "following your system"],
  ] as [System, string, string, string][])("speaks the language of %s", async (system, title, sub, theme) => {
    await openWindow("G-App", { info: { version: "2.0.0", system } });
    expect(named("switch", title).dataset.setting).toBe("start_on_boot");
    expect(text("start-on-boot-sub")).toContain(sub);
    expect(text("theme-sub")).toContain(theme);
  });

  it.each([
    ["not_saved", "Your settings couldn't be saved. Check that the settings folder is writable."],
    ["autostart_failed", "The autostart entry couldn't be changed. Your other settings are saved."],
  ])("goes back to the saved settings after %s", async (error, problem) => {
    await openWindow("G-App", { fail: { save_settings: error } });
    const autostart = named("switch", "Start with Windows");
    await click(autostart);
    expect(text("problem")).toBe(problem);
    expect(byId("problem").hidden).toBe(false);
    expect(autostart.getAttribute("aria-checked")).toBe("true");
  });

  it("forgets the problem once saving works again", async () => {
    const fail: Record<string, string> = { save_settings: "not_saved" };
    await openWindow("G-App", { fail });
    await choose("theme", "coal");
    expect(byId("problem").hidden).toBe(false);
    delete fail.save_settings;
    await choose("theme", "paper");
    expect(byId("problem").hidden).toBe(true);
  });

  it("saves the last of many quick changes", async () => {
    const calls = await openWindow("G-App");
    named("button", "Longer").click();
    named("button", "Longer").click();
    named("button", "Longer").click();
    await settle();
    expect(saved(calls).map(({ interval }) => interval)).toEqual([75, 105]);
  });

  it.each([
    ["Source code", "source_code"],
    ["Report a problem", "issues"],
    ["Support on Ko-fi", "ko_fi"],
    ["Release notes", "releases"],
  ])("opens %s", async (name, link) => {
    const calls = await openWindow("G-App");
    await click(named("link", name));
    expect(calls.at(-1)).toEqual({ command: "open_link", args: { link } });
  });
});
