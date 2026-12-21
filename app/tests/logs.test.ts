import { describe, expect, it, vi } from "vitest";
import type { Call } from "../src/boards/mock";
import { STATES } from "../src/boards/states";
import { byId, click, commands, named, openWindow, saved, settle, text, useWindow } from "./window";

const { settings: SETTINGS } = STATES["G-Logs"]!;

function levels(): string[] {
  return Array.from(document.querySelectorAll("#log .log-level"), (cell) => cell.textContent!);
}

async function openLogs(): Promise<Call[]> {
  const calls = await openWindow("G-Logs");
  await click(named("tab", "Logs"));
  return calls;
}

describe("the logs tab", () => {
  useWindow();

  it("reads the log only while it is open", async () => {
    const calls = await openWindow("G-Logs");
    vi.advanceTimersByTime(10_000);
    await settle();
    expect(commands(calls)).not.toContain("log_lines");
    await click(named("tab", "Logs"));
    vi.advanceTimersByTime(2000);
    await settle();
    expect(commands(calls).filter((command) => command === "log_lines")).toHaveLength(2);
  });

  it("splits a line into columns", async () => {
    await openLogs();
    const line = Array.from(document.querySelectorAll("#log .log-line")[2]!.children);
    expect(line.map((cell) => cell.textContent)).toEqual([
      "13:01:59",
      "INFO",
      "DISCORD",
      "ipc_connected pipe=0 elapsed_ms=38",
    ]);
  });

  it.each([
    ["Errors", ["ERROR"]],
    ["Warnings", ["WARNING", "ERROR"]],
    ["Info", ["INFO", "WARNING", "ERROR"]],
    ["Debug", ["INFO", "DEBUG", "WARNING", "ERROR"]],
  ])("shows %s and everything above", async (name, expected) => {
    await openLogs();
    await click(named("button", name));
    expect([...new Set(levels())]).toEqual(expected);
    expect(named("button", name).getAttribute("aria-pressed")).toBe("true");
  });

  it("writes debug lines only while debug is picked", async () => {
    const calls = await openLogs();
    await click(named("button", "Errors"));
    expect(saved(calls)).toEqual([]);
    await click(named("button", "Debug"));
    await click(named("button", "Warnings"));
    expect(saved(calls)).toEqual([{ ...SETTINGS, log_level: "debug" }, SETTINGS]);
  });

  it("filters by the areas in the log", async () => {
    await openLogs();
    const areas = byId<HTMLSelectElement>("log-area");
    expect(Array.from(areas.options, (option) => option.text)).toEqual(["All areas", "WORKER", "RA", "DISCORD"]);
    areas.value = "DISCORD";
    areas.dispatchEvent(new Event("change"));
    expect(document.querySelectorAll("#log .log-line")).toHaveLength(2);
  });

  it("copies what is shown", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    await openLogs();
    await click(named("button", "Errors"));
    await click(named("button", "Copy"));
    expect(writeText).toHaveBeenCalledWith(
      '2026-12-21 13:06:00,120 ERROR [RA] request_failed error_type=network detail="API error: network unavailable" consecutive_errors=2',
    );
    expect(text("copy-log")).toBe("Copied");
    vi.advanceTimersByTime(2000);
    expect(text("copy-log")).toBe("Copy");
    vi.unstubAllGlobals();
  });

  it("opens the log folder", async () => {
    const calls = await openLogs();
    await click(named("button", "Open folder"));
    expect(calls.at(-1)?.command).toBe("open_logs");
  });
});
