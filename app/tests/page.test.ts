import { describe, expect, it } from "vitest";
import { STATES } from "../src/boards/states";
import { THEMES } from "../src/theme";
import { accessibleName, byId, openWindow, useWindow } from "./window";

describe("the page", () => {
  useWindow();

  it.each(Object.keys(STATES))("names every control in %s", async (state) => {
    await openWindow(state);
    for (const control of document.querySelectorAll("button, [role]")) {
      const hidden = control.closest("[hidden]") || control.getAttribute("role") === "alert";
      expect(hidden || accessibleName(control), control.outerHTML).toBeTruthy();
    }
    for (const field of document.querySelectorAll<HTMLInputElement>("input, select")) {
      expect(field.labels!.length || field.getAttribute("aria-label"), field.id).toBeTruthy();
    }
  });

  it("points only at ids that exist, and uses each once", async () => {
    await openWindow("G-Presence");
    const ids = Array.from(document.querySelectorAll("[id]"), (one) => one.id);
    expect(ids).toEqual([...new Set(ids)]);
    for (const name of ["aria-labelledby", "aria-describedby", "aria-controls", "for"]) {
      for (const one of document.querySelectorAll(`[${name}]`)) {
        expect(ids).toContain(one.getAttribute(name));
      }
    }
  });

  it("offers every theme", async () => {
    await openWindow("G-App");
    const themes = Array.from(byId<HTMLSelectElement>("theme").options, (option) => option.value);
    expect(themes).toEqual([...THEMES]);
  });

  it("waits for the settings before it takes changes", async () => {
    await openWindow("G-Presence");
    expect(document.querySelectorAll("[inert]")).toHaveLength(0);
  });
});
