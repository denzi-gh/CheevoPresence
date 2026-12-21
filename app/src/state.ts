import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Unlock = "locked" | "softcore" | "hardcore";

export interface RaError {
  kind: "timeout" | "network" | "invalid_key" | "status" | "unexpected_response" | "failed";
  code?: number;
}

export type Status =
  | {
      kind:
        | "stopped"
        | "missing_credentials"
        | "starting"
        | "shown"
        | "not_playing"
        | "not_active"
        | "discord_not_open"
        | "discord_refused";
    }
  | { kind: "ra_failed"; error: RaError };

export interface Snapshot {
  status: Status;
  presence: { game_title: string } | null;
  last_game: { title: string; achievements: Unlock[] } | null;
}

export async function followSnapshots(show: (snapshot: Snapshot) => void): Promise<void> {
  let updated = false;
  await listen<Snapshot>("snapshot", ({ payload }) => {
    updated = true;
    show(payload);
  });
  const current = await invoke<Snapshot>("snapshot");
  if (!updated) {
    show(current);
  }
}
