import { mockIPC, mockWindows, clearMocks } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { afterEach, expect, it } from "vitest";
import { followSnapshots, type Snapshot } from "../src/state";

const STARTING: Snapshot = { status: { kind: "starting" }, presence: null, last_game: null };
const STOPPED: Snapshot = { status: { kind: "stopped" }, presence: null, last_game: null };

afterEach(clearMocks);

function backend(snapshot: () => Snapshot | Promise<Snapshot>): void {
  mockWindows("main");
  mockIPC((command) => (command === "snapshot" ? snapshot() : undefined), { shouldMockEvents: true });
}

it("shows the current state and then every change", async () => {
  backend(() => STARTING);
  const shown: string[] = [];
  await followSnapshots(({ status }) => shown.push(status.kind));
  await emit("snapshot", STOPPED);
  expect(shown).toEqual(["starting", "stopped"]);
});

it("ignores an answer that is older than a change", async () => {
  backend(async () => {
    await emit("snapshot", STOPPED);
    return STARTING;
  });
  const shown: string[] = [];
  await followSnapshots(({ status }) => shown.push(status.kind));
  expect(shown).toEqual(["stopped"]);
});
