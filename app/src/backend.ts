import { invoke } from "@tauri-apps/api/core";
import type { Theme } from "./theme";

export type Unlock = "locked" | "softcore" | "hardcore";
export type PlayMode = "softcore" | "hardcore";
export type ClearAfter = 3 | 5 | 10 | 30 | 60 | "never";
export type LogLevel = "error" | "warning" | "info" | "debug";
export type System = "windows" | "mac" | "linux";
export type PopupSample =
  | "hardcore"
  | "softcore"
  | "progress"
  | "challenge"
  | "challenge_earned"
  | "challenge_lost"
  | "challenge_failed"
  | "leaderboard_started"
  | "leaderboard_failed"
  | "leaderboard_submitted"
  | "tracker";
export type Corner = "top_left" | "top_right" | "bottom_left" | "bottom_right";
export type PopupSound = "ps5" | "xbox" | "steam";
export type Emulator = "retroarch" | "dolphin" | "ralibretro";

export interface EmulatorView {
  emulator: Emulator;
  state: "unknown" | "ready" | "log_off" | "still_open";
  is_open: boolean;
  program: string | null;
  log: string | null;
  files: SetupFile[];
}

export interface SetupFile {
  name: string;
  path: string | null;
  changes: SetupChange[];
}

export interface SetupChange {
  section: string | null;
  key: string;
  old: string | null;
  new: string;
  is_done: boolean;
  before: string | null;
  can_revert: boolean;
}

export type Link =
  | "ra_settings"
  | "ra_profile"
  | "help"
  | "source_code"
  | "issues"
  | "releases"
  | "ko_fi";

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

export interface Achievement {
  unlock: Unlock;
  badge: string | null;
}

export interface LastGame {
  title: string;
  console_name: string;
  achievements: Achievement[];
  mode: PlayMode | null;
  playtime_seconds: number | null;
  seen_at: string;
}

export interface Snapshot {
  status: Status;
  wait_seconds: number | null;
  presence: { game_title: string; developing: boolean } | null;
  rich_presence: string | null;
  last_game: LastGame | null;
  game_image: string | null;
  badges: (string | null)[];
  role: string | null;
  dev_mode: boolean;
}

export interface Settings {
  username: string;
  show_profile_button: boolean;
  show_gamepage_button: boolean;
  show_achievement_progress: boolean;
  show_total_playtime: boolean;
  show_console_name_in_title: boolean;
  strip_game_type_from_title: boolean;
  use_retroachievements_developer_titles: boolean;
  show_developer_sets_button: boolean;
  interval: number;
  clear_after: ClearAfter;
  start_on_boot: boolean;
  show_popups: boolean;
  show_popup_unlocked: boolean;
  show_popup_progress: boolean;
  show_popup_challenge: boolean;
  show_popup_challenge_failed: boolean;
  show_popup_leaderboard_started: boolean;
  show_popup_leaderboard_failed: boolean;
  show_popup_leaderboard_submitted: boolean;
  show_popup_tracker: boolean;
  popup_sound: PopupSound;
  popup_volume: number;
  popup_corner: Corner;
  theme: Theme;
  log_level: LogLevel;
  schema_version: number;
}

export interface Account {
  username: string;
  key: "saved" | "not_kept" | "missing" | "unreadable";
  key_location: "keyring" | "file";
}

export interface Activity {
  name: string;
  details: string | null;
  state: string;
  started_at: number | null;
  large_image: string | null;
  small_image: string | null;
  party: { size: number; max: number } | null;
  buttons: { label: string }[];
}

export interface LogLine {
  time: string;
  level: string;
  area: string;
  event: string;
  fields: string;
}

export interface AppInfo {
  version: string;
  system: System;
}

export type UpdateFailure = "interrupted" | "wrong_signature" | "not_installed";

export type UpdateStatus =
  | { kind: "off" | "checking" | "up_to_date" | "not_checked" }
  | { kind: "available"; version: string }
  | { kind: "downloading"; version: string; percent: number | null }
  | { kind: "failed"; version: string; reason: UpdateFailure };

export interface Updates {
  status: UpdateStatus;
  last_check: string | null;
}

export const backend = {
  snapshot: () => invoke<Snapshot>("snapshot"),
  account: () => invoke<Account>("account"),
  savedKey: () => invoke<string | null>("saved_key"),
  connect: (username: string, key: string | null) => invoke<void>("connect", { username, key }),
  disconnect: () => invoke<void>("disconnect"),
  signOut: () => invoke<void>("sign_out"),
  tryNow: () => invoke<void>("try_now"),
  settings: () => invoke<Settings>("settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  preview: (settings: Settings, developing: boolean) =>
    invoke<Activity | null>("preview", { settings, developing }),
  logLines: () => invoke<LogLine[]>("log_lines"),
  openLogs: () => invoke<boolean>("open_logs"),
  openLink: (link: Link) => invoke<void>("open_link", { link }),
  appInfo: () => invoke<AppInfo>("app_info"),
  updates: () => invoke<Updates>("updates"),
  checkForUpdates: () => invoke<void>("check_for_updates"),
  testPopup: (sample: PopupSample) => invoke<boolean>("test_popup", { sample }),
  emulators: () => invoke<EmulatorView[]>("emulators"),
  setUpEmulator: (emulator: Emulator) => invoke<void>("set_up_emulator", { emulator }),
  revertEmulator: (emulator: Emulator) => invoke<void>("revert_emulator", { emulator }),
  installUpdate: () => invoke<void>("install_update"),
};
