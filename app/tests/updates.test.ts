import { emit } from "@tauri-apps/api/event";
import { describe, expect, it } from "vitest";
import type { UpdateStatus, Updates } from "../src/backend";
import { byId, click, commands, named, openWindow, settle, text, useWindow } from "./window";

const CHECKED = "2026-12-21T12:00:00Z";
const AVAILABLE: UpdateStatus = { kind: "available", version: "2.1.0" };

async function show(status: UpdateStatus, last_check: string | null = CHECKED): Promise<void> {
  await emit("updates", { status, last_check } satisfies Updates);
  await settle();
}

function shown(): string[] {
  return ["update-info", "update-progress", "update-failed"].filter((id) => !byId(id).hidden);
}

function failed(reason: "interrupted" | "wrong_signature" | "not_installed"): UpdateStatus {
  return { kind: "failed", version: "2.1.0", reason };
}

describe("the update box", () => {
  useWindow();

  it("offers a new version", async () => {
    const calls = await openWindow("G-App");
    expect(shown()).toEqual(["update-info"]);
    expect(text("update-title")).toBe("Version 2.1.0 is available");
    expect(text("update-sub")).toBe("You have 2.0.0.");
    expect(byId("update-notes").hidden).toBe(false);
    await click(named("button", "Install update"));
    expect(commands(calls).at(-1)).toBe("install_update");
  });

  it("looks for a new version on request", async () => {
    const calls = await openWindow("N-UpToDate");
    expect(text("update-title")).toBe("CheevoPresence 2.0.0 is up to date");
    expect(text("update-sub")).toMatch(/^Last checked \d.*\. Checks again every 6 hours\.$/);
    expect(byId("update-notes").hidden).toBe(true);
    await click(named("button", "Check now"));
    expect(commands(calls).at(-1)).toBe("check_for_updates");
  });

  it("asks only once at a time", async () => {
    const calls = await openWindow("CheckingForUpdates");
    expect(text("update-sub")).toBe("Checking for updates…");
    const before = calls.length;
    await click(named("button", "Check now"));
    expect(calls).toHaveLength(before);
  });

  it("names the day of an older check", async () => {
    await openWindow("N-UpToDate");
    await show({ kind: "not_checked" }, "2025-02-03T12:00:00Z");
    expect(text("update-title")).toBe("Couldn't check for updates");
    expect(text("update-sub")).toMatch(
      /^You have 2\.0\.0\. Last checked .*3.*, \d.*\. Tries again on its own\.$/,
    );
    await show({ kind: "not_checked" }, null);
    expect(text("update-sub")).toBe("You have 2.0.0. Tries again on its own.");
  });

  it("says that a development build stays as it is", async () => {
    await openWindow("UpdatesOff");
    expect(text("update-title")).toBe("CheevoPresence 2.0.0");
    expect(byId("update-action").hidden).toBe(true);
  });

  it("shows the progress of the download", async () => {
    await openWindow("G-Updating");
    expect(shown()).toEqual(["update-progress"]);
    const bar = named("progressbar", "Downloading 2.1.0…");
    expect(bar.getAttribute("aria-valuenow")).toBe("17");
    expect(bar.style.getPropertyValue("--done")).toBe("17%");
    await show({ kind: "downloading", version: "2.1.0", percent: null });
    expect(bar.hasAttribute("aria-valuenow")).toBe(false);
  });

  it.each([
    ["interrupted", "The download stopped, so nothing was installed."],
    ["wrong_signature", "The download's signature didn't match, so nothing was installed."],
    ["not_installed", "The new version couldn't be installed."],
  ] as const)("explains the failure %s", async (reason, sentence) => {
    const calls = await openWindow("G-App");
    await show(failed(reason));
    expect(shown()).toEqual(["update-failed"]);
    expect(text("update-reason")).toBe(`${sentence} You still have 2.0.0.`);
    await click(named("link", "Download 2.1.0 from GitHub"));
    expect(calls.at(-1)).toEqual({ command: "open_link", args: { link: "releases" } });
    await click(named("button", "Try again"));
    expect(commands(calls).at(-1)).toBe("install_update");
  });

  it("keeps the keyboard focus in the box", async () => {
    await openWindow("G-App");
    await emit("show-updates");
    await show({ kind: "downloading", version: "2.1.0", percent: 0 });
    expect(document.activeElement).toBe(byId("update-bar"));
    await show(failed("interrupted"));
    expect(document.activeElement).toBe(byId("update-retry"));
  });

  it.each([
    [AVAILABLE, true],
    [failed("interrupted"), true],
    [{ kind: "downloading", version: "2.1.0", percent: 0 }, false],
    [{ kind: "up_to_date" }, false],
  ] as [UpdateStatus, boolean][])("marks the tab while an update waits: %o", async (status, marked) => {
    await openWindow("G-Presence");
    await show(status);
    expect(byId("update-dot").hidden).toBe(!marked);
  });

  it("opens from the notification and the tray", async () => {
    await openWindow("N-PresenceDot");
    expect(byId("panel-app").hidden).toBe(true);
    await emit("show-updates");
    expect(byId("panel-app").hidden).toBe(false);
    expect(document.activeElement).toBe(byId("update-action"));
  });
});
