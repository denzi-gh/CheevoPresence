import { listen } from "@tauri-apps/api/event";
import { backend, type Snapshot } from "./backend";

export async function followSnapshots(show: (snapshot: Snapshot) => void): Promise<void> {
  let updated = false;
  await listen<Snapshot>("snapshot", ({ payload }) => {
    updated = true;
    show(payload);
  });
  const current = await backend.snapshot();
  if (!updated) {
    show(current);
  }
}
