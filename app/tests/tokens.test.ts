import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import spec from "../../docs/redesign/tokens/themes.json";

type Roles = Record<string, string>;

const css = readFileSync("src/styles/themes.css", "utf8");
const themes = spec.themes as Record<string, Roles>;

function declarations(block: string): Roles {
  const roles: Roles = {};
  for (const [, name, value] of block.matchAll(/(?:--)?([\w-]+):\s*([^;]+);/g)) {
    roles[name === "color-scheme" ? "scheme" : name!] = value!.trim();
  }
  return roles;
}

function themeFromCss(name: string): Roles {
  const block = css.match(new RegExp(`^\\[data-theme="${name}"\\] \\{([^}]*)\\}`, "m"));
  return declarations(block?.[1] ?? "");
}

function systemFromCss(scheme: string): Roles {
  const block = css.match(
    new RegExp(`prefers-color-scheme: ${scheme}\\) \\{ \\[data-theme="system"\\] \\{([^}]*)\\}`),
  );
  return declarations(block?.[1] ?? "");
}

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((start) => {
    const channel = parseInt(hex.slice(start, start + 2), 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}

function contrast(a: string, b: string): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (light! + 0.05) / (dark! + 0.05);
}

const CONTRAST: [foreground: string, background: string, minimum: number][] = [
  ["text", "win", 4.5],
  ["text", "now", 4.5],
  ["text", "surf", 4.5],
  ["text", "surf2", 4.5],
  ["text2", "win", 4.5],
  ["text2", "now", 4.5],
  ["text2", "surf", 4.5],
  ["muted", "now", 4.5],
  ["goldtext", "now", 4.5],
  ["gold", "locked", 3],
  ["gold", "now", 3],
  ["stale", "locked", 3],
  ["inkt", "ink", 4.5],
  ["ink", "surf", 3],
  ["off", "surf", 3],
  ["live", "now", 4.5],
  ["warn", "now", 4.5],
  ["err", "now", 4.5],
  ["err", "surf", 4.5],
  ["err", "errbg", 4.5],
  ["text", "errbg", 4.5],
  ["line2", "surf", 1.3],
  ["role", "rolebg", 4.5],
  ["text", "roletint", 4.5],
  ["text2", "roletint", 4.5],
];

describe("theme tokens", () => {
  it("has the five themes of the spec", () => {
    expect(Object.keys(themes)).toEqual(["graphite", "paper", "moss", "coal", "ra"]);
  });

  it.each(Object.keys(themes))("%s matches the spec and fills every role", (name) => {
    expect(Object.keys(themes[name]!).sort()).toEqual(Object.keys(spec.roles).sort());
    expect(themeFromCss(name)).toEqual(themes[name]);
  });

  it("follows the OS with Paper and Graphite", () => {
    expect(systemFromCss("light")).toEqual(themes.paper);
    expect(systemFromCss("dark")).toEqual(themes.graphite);
  });

  it.each(Object.keys(themes))("%s keeps the contrast limits", (name) => {
    const theme = themes[name]!;
    const failures = CONTRAST.filter(([fg, bg, min]) => contrast(theme[fg]!, theme[bg]!) < min);
    expect(failures).toEqual([]);
  });
});
