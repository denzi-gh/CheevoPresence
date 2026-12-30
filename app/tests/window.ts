import { readFileSync } from "node:fs";
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, expect, vi } from "vitest";
import { startApp } from "../src/app";
import type { AppInfo } from "../src/backend";
import { mockBackend, type Call, type Fail } from "../src/boards/mock";
import { STATES, type BoardState } from "../src/boards/states";

const html = readFileSync("index.html", "utf8");

// jsdom has no showModal and close.
HTMLDialogElement.prototype.showModal = function () {
  this.open = true;
};
HTMLDialogElement.prototype.close = function () {
  this.open = false;
};

export function useWindow(): void {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "setTimeout", "Date"] });
    loadPage();
  });
  afterEach(() => {
    vi.useRealTimers();
    clearMocks();
  });
}

export function loadPage(): void {
  document.body.innerHTML = new DOMParser().parseFromString(html, "text/html").body.innerHTML;
  document.documentElement.dataset.theme = "graphite";
}

export async function openWindow(
  name: string,
  { info, fail, ...changes }: Partial<BoardState> & { info?: AppInfo; fail?: Fail } = {},
): Promise<Call[]> {
  const calls = mockBackend({ ...STATES[name]!, ...changes }, info, fail);
  await startApp();
  await settle();
  return calls;
}

export async function settle(): Promise<void> {
  for (let turn = 0; turn < 20; turn += 1) {
    await Promise.resolve();
  }
}

export function byId<T extends HTMLElement>(id: string): T {
  return document.getElementById(id) as T;
}

export function text(id: string): string {
  return byId(id).textContent!;
}

export function named(role: string, name: string): HTMLElement {
  const found = Array.from(document.querySelectorAll<HTMLElement>("button, [role]")).filter(
    (candidate) =>
      (candidate.getAttribute("role") ?? "button") === role && accessibleName(candidate) === name,
  );
  expect(found.map((one) => one.id || one.className)).toHaveLength(1);
  return found[0]!;
}

export async function click(target: HTMLElement): Promise<void> {
  target.click();
  await settle();
}

export function saved(calls: Call[]): Record<string, unknown>[] {
  return calls
    .filter(({ command }) => command === "save_settings")
    .map(({ args }) => args.settings as Record<string, unknown>);
}

export function commands(calls: Call[]): string[] {
  return calls.map(({ command }) => command).filter((command) => !command.startsWith("plugin:"));
}

export function accessibleName(target: Element): string {
  const labels = target.getAttribute("aria-labelledby");
  const name = labels
    ? labels.split(" ").map((id) => document.getElementById(id)!.textContent)
    : [target.getAttribute("aria-label") ?? target.textContent];
  return name.join(" ").replace(/\s+/g, " ").trim();
}
