import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type { AppInfo, Settings } from "../backend";
import { LOG_LINES, type BoardState } from "./states";

export type Fail = Partial<Record<string, string>>;

export interface Call {
  command: string;
  args: Record<string, unknown>;
}

export function mockBackend(
  state: BoardState,
  info: AppInfo = { version: "2.0.0", system: "windows" },
  fail: Fail = {},
): Call[] {
  const calls: Call[] = [];
  let { account, settings } = state;

  mockWindows("main");
  mockIPC(
    (command, payload) => {
      const args = (payload ?? {}) as Record<string, unknown>;
      calls.push({ command, args });
      const failure = fail[command];
      if (failure) {
        throw failure;
      }
      switch (command) {
        case "snapshot":
          return state.snapshot;
        case "account":
          return account;
        case "saved_key":
          return account.key === "saved" ? "kq3PzW8vLr0aTn5eYc2M" : null;
        case "connect":
          account = { ...account, username: String(args.username), key: "saved" };
          return;
        case "sign_out":
          account = { ...account, username: "", key: "missing" };
          return;
        case "settings":
          return settings;
        case "save_settings":
          settings = args.settings as Settings;
          return;
        case "preview":
          return state.snapshot.status.kind === "shown"
            ? state.activity[args.developing ? "developing" : "playing"]
            : null;
        case "log_lines":
          return LOG_LINES;
        case "open_logs":
        case "test_popup":
          return true;
        case "app_info":
          return info;
        case "emulators":
          return state.emulators;
        case "updates":
          return state.updates;
        default:
          return;
      }
    },
    { shouldMockEvents: true },
  );
  return calls;
}
