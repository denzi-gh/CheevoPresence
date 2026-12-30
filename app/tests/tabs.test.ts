import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it } from "vitest";
import { bindTabs } from "../src/tabs";

const html = readFileSync("index.html", "utf8");

function tab(name: string): HTMLElement {
  return document.getElementById(`tab-${name}`)!;
}

function press(key: string): void {
  document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
}

function visiblePanels(): string[] {
  return Array.from(document.querySelectorAll<HTMLElement>('[role="tabpanel"]'))
    .filter((panel) => !panel.hidden)
    .map((panel) => panel.id);
}

function expectSelected(name: string): void {
  expect(visiblePanels()).toEqual([`panel-${name}`]);
  const selected = document.querySelectorAll('[role="tab"][aria-selected="true"]');
  expect(Array.from(selected)).toEqual([tab(name)]);
  expect(Array.from(document.querySelectorAll('[role="tab"][tabindex="0"]'))).toEqual([tab(name)]);
}

describe("tabs", () => {
  beforeEach(() => {
    document.body.innerHTML = new DOMParser().parseFromString(html, "text/html").body.innerHTML;
    bindTabs(document.getElementById("tabs")!);
  });

  it("opens on Presence and lists the tabs in the board's order", () => {
    expectSelected("presence");
    const labels = Array.from(document.querySelectorAll('[role="tab"]'), (t) => t.textContent!.trim());
    expect(labels).toEqual(["Presence", "Account", "Pop-ups", "App", "Logs"]);
  });

  it("switches on click, also on the icon inside a tab", () => {
    tab("app").querySelector("svg")!.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    expectSelected("app");
  });

  it("moves with the arrow keys and wraps around", () => {
    tab("presence").focus();
    press("ArrowRight");
    expectSelected("account");
    expect(document.activeElement).toBe(tab("account"));
    press("ArrowLeft");
    press("ArrowLeft");
    expectSelected("logs");
    press("ArrowRight");
    expectSelected("presence");
  });

  it("jumps with Home and End and ignores other keys", () => {
    tab("presence").focus();
    press("End");
    expectSelected("logs");
    press("a");
    expectSelected("logs");
    press("Home");
    expectSelected("presence");
  });
});
