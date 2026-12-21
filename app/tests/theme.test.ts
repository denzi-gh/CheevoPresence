import { beforeEach, describe, expect, it } from "vitest";
import { bindThemeSelect, isTheme, THEMES } from "../src/theme";

describe("theme select", () => {
  let select: HTMLSelectElement;

  beforeEach(() => {
    document.documentElement.removeAttribute("data-theme");
    select = document.createElement("select");
    select.append(...THEMES.map((theme) => new Option(theme, theme)));
  });

  it("starts in Graphite", () => {
    bindThemeSelect(select);
    expect(select.value).toBe("graphite");
    expect(document.documentElement.dataset.theme).toBe("graphite");
  });

  it.each(THEMES)("applies %s at once", (theme) => {
    bindThemeSelect(select);
    select.value = theme;
    select.dispatchEvent(new Event("change"));
    expect(document.documentElement.dataset.theme).toBe(theme);
  });

  it("knows its own names only", () => {
    expect(isTheme("moss")).toBe(true);
    expect(isTheme("navy")).toBe(false);
  });
});
