import type {
  Account,
  Achievement,
  Activity,
  Emulator,
  EmulatorView,
  LogLine,
  Settings,
  Snapshot,
  Status,
  UpdateStatus,
  Updates,
} from "../backend";

export interface BoardState {
  snapshot: Snapshot;
  account: Account;
  settings: Settings;
  activity: { playing: Activity; developing: Activity };
  updates: Updates;
  emulators: EmulatorView[];
  tab: "presence" | "account" | "popups" | "app" | "logs";
}

type Wish = [section: string | null, key: string, old: string | null, wanted: string];

const PROGRAMS: Record<Emulator, { program: string; log: string; folder: string }> = {
  retroarch: {
    program: "C:\\RetroArch-Win64\\retroarch.exe",
    log: "C:\\RetroArch-Win64\\logs\\retroarch.log",
    folder: "C:\\RetroArch-Win64",
  },
  dolphin: {
    program: "C:\\Dolphin-x64\\Dolphin.exe",
    log: "C:\\Dolphin-x64\\User\\Logs\\dolphin.log",
    folder: "C:\\Dolphin-x64\\User\\Config",
  },
  ralibretro: {
    program: "C:\\RALibretro\\RALibretro.exe",
    log: "C:\\RALibretro\\RACache\\RALog.txt",
    folder: "C:\\RALibretro",
  },
};

const WISHES: Record<Emulator, Record<string, Wish[]>> = {
  retroarch: {
    "retroarch.cfg": [
      [null, "log_verbosity", "false", "true"],
      [null, "log_to_file", "false", "true"],
      [null, "frontend_log_level", "1", "1"],
    ],
  },
  dolphin: {
    "Logger.ini": [
      ["Options", "WriteToFile", "False", "True"],
      ["Options", "Verbosity", "1", "4"],
      ["Logs", "RetroAchievements", null, "True"],
    ],
    "GFX.ini": [["Settings", "LogRenderTimeToFile", null, "True"]],
  },
  ralibretro: {},
};

export function emulator(
  emulator: Emulator,
  state: EmulatorView["state"] = "ready",
): EmulatorView {
  const { program, log, folder } = PROGRAMS[emulator];
  const isKnown = state !== "unknown";
  const files = Object.entries(WISHES[emulator]).map(([name, wishes]) => ({
    name,
    path: isKnown ? `${folder}\\${name}` : null,
    changes: wishes.map(([section, key, old, wanted]) => ({
      section,
      key,
      old: state === "ready" ? wanted : isKnown ? old : null,
      new: wanted,
      is_done: state === "ready" || (isKnown && old === wanted),
      before: state === "ready" ? old : null,
      can_revert: state === "ready" && old !== wanted,
    })),
  }));
  return {
    emulator,
    state,
    is_open: state === "still_open",
    program: isKnown ? program : null,
    log: isKnown ? log : null,
    files,
  };
}

export const SETTINGS: Settings = {
  username: "Denzi",
  show_profile_button: true,
  show_gamepage_button: true,
  show_achievement_progress: true,
  show_total_playtime: true,
  show_console_name_in_title: false,
  strip_game_type_from_title: true,
  use_retroachievements_developer_titles: true,
  show_developer_sets_button: true,
  interval: 60,
  clear_after: 10,
  start_on_boot: true,
  show_popups: true,
  show_popup_unlocked: true,
  show_popup_progress: false,
  show_popup_challenge: false,
  show_popup_challenge_failed: false,
  show_popup_leaderboard_started: true,
  show_popup_leaderboard_failed: true,
  show_popup_leaderboard_submitted: true,
  show_popup_tracker: false,
  popup_sound: "steam",
  popup_volume: 70,
  popup_corner: "bottom_right",
  theme: "graphite",
  log_level: "info",
  schema_version: 3,
};

const ACCOUNT: Account = { username: "Denzi", key: "saved", key_location: "keyring" };
const NO_ACCOUNT: Account = { username: "", key: "missing", key_location: "keyring" };

const TILES = "xx......x.xxx...xxxx.xx.x...xxxx.x..x.xxx...xxx..xxx...x.xx";
const LONG_TILES = Array.from({ length: 213 }, (_, index) => (index % 3 === 0 ? "x" : ".")).join("");

function achievements(tiles: string): Achievement[] {
  return Array.from(tiles, (tile, index) => ({
    unlock: tile === "x" ? "hardcore" : "locked",
    badge: String(index % 4),
  }));
}

function badges(count: number): string[] {
  return Array.from({ length: count }, (_, index) => `/src/boards/badges/${index % 4}`);
}

function at(time: string): string {
  return new Date(`${new Date().toDateString()} ${time}`).toISOString();
}

export function playedFor(hours: number, minutes: number, seconds: number): number {
  return Math.floor(Date.now() / 1000) - hours * 3600 - minutes * 60 - seconds;
}

const GAME: Snapshot = {
  status: { kind: "shown" },
  wait_seconds: 60,
  presence: { game_title: "Metroid Fusion", developing: false },
  rich_presence: "Exploring Sector 2 (TRO), 47 Missiles",
  last_game: {
    title: "Metroid Fusion",
    console_name: "Game Boy Advance",
    achievements: achievements(TILES),
    mode: "hardcore",
    playtime_seconds: 22_330,
    seen_at: at("13:04"),
  },
  game_image: "/src/boards/game.svg",
  badges: badges(TILES.length),
  role: "developer",
  dev_mode: true,
};

const NO_GAME: Snapshot = { ...GAME, presence: null, rich_presence: null };

const PLAYING: Activity = {
  name: "Metroid Fusion",
  details: "Exploring Sector 2 (TRO), 47 Missiles",
  state: "🏆 Hardcore",
  started_at: playedFor(6, 12, 40),
  large_image: "/src/boards/game.svg",
  small_image: "/src/boards/console.svg",
  party: { size: 31, max: 59 },
  buttons: [{ label: "View on RetroAchievements" }, { label: "Denzi's RA Page" }],
};

const DEVELOPING: Activity = {
  ...PLAYING,
  name: "Developing RetroAchievements",
  details: "Metroid Fusion",
  state: "",
  party: null,
  buttons: [{ label: "View on RetroAchievements" }, { label: "Denzi's Created Sets" }],
};

function state(changes: Partial<BoardState> = {}): BoardState {
  return {
    snapshot: GAME,
    account: ACCOUNT,
    settings: SETTINGS,
    activity: { playing: PLAYING, developing: DEVELOPING },
    updates: updates({ kind: "up_to_date" }),
    emulators: [emulator("retroarch"), emulator("dolphin", "log_off"), emulator("ralibretro")],
    tab: "presence",
    ...changes,
  };
}

function updates(status: UpdateStatus): Updates {
  return { status, last_check: at("13:04") };
}

const AVAILABLE = updates({ kind: "available", version: "2.1.0" });

function gone(status: Status, wait_seconds: number | null = 60): Snapshot {
  return { ...NO_GAME, status, wait_seconds };
}

const LONG_GAME: Snapshot = {
  ...GAME,
  rich_presence:
    "Link is wandering through Hyrule Field at night with 20 hearts, the Biggoron's Sword, all medallions and 487 Rupees",
  last_game: {
    ...GAME.last_game!,
    title: "The Legend of Zelda: Ocarina of Time - Master Quest (GameCube Edition)",
    console_name: "GameCube",
    achievements: achievements(LONG_TILES),
    mode: "softcore",
    playtime_seconds: 412_000,
  },
  presence: {
    game_title: "The Legend of Zelda: Ocarina of Time - Master Quest (GameCube Edition)",
    developing: false,
  },
  game_image: null,
  badges: badges(LONG_TILES.length),
};

export const STATES: Record<string, BoardState> = {
  "G-Presence": state(),
  "G-Account": state({ tab: "account" }),
  Popups: state({ tab: "popups" }),
  PopupsNotSetUp: state({
    tab: "popups",
    settings: { ...SETTINGS, show_popups: false },
    emulators: [
      emulator("retroarch", "still_open"),
      emulator("dolphin", "unknown"),
      emulator("ralibretro", "unknown"),
    ],
  }),
  "G-App": state({ tab: "app", updates: AVAILABLE }),
  "G-Updating": state({
    tab: "app",
    updates: updates({ kind: "downloading", version: "2.1.0", percent: 17 }),
  }),
  "G-UpdateFailed": state({
    tab: "app",
    updates: updates({ kind: "failed", version: "2.1.0", reason: "wrong_signature" }),
  }),
  "N-PresenceDot": state({ updates: AVAILABLE }),
  "N-UpToDate": state({ tab: "app" }),
  "G-Logs": state({
    tab: "logs",
    snapshot: gone({ kind: "ra_failed", error: { kind: "network" } }),
  }),
  "G-DiscordClosed": state({
    snapshot: { ...GAME, presence: null, status: { kind: "discord_not_open" } },
  }),
  "G-NotActive": state({ snapshot: gone({ kind: "not_active" }) }),
  "G-KeyRejected": state({
    tab: "account",
    snapshot: gone({ kind: "ra_failed", error: { kind: "invalid_key" } }),
  }),
  "G-FirstRun": state({
    tab: "account",
    account: NO_ACCOUNT,
    settings: { ...SETTINGS, username: "" },
    snapshot: {
      ...gone({ kind: "missing_credentials" }, null),
      last_game: null,
      game_image: null,
      badges: [],
      role: null,
      dev_mode: false,
    },
  }),
  Starting: state({ snapshot: gone({ kind: "starting" }, null) }),
  NotPlaying: state({ snapshot: gone({ kind: "not_playing" }) }),
  Stopped: state({ snapshot: gone({ kind: "stopped" }, null) }),
  DiscordRefused: state({
    snapshot: { ...GAME, presence: null, status: { kind: "discord_refused" } },
  }),
  ServerError: state({
    snapshot: gone({ kind: "ra_failed", error: { kind: "status", code: 503 } }),
  }),
  CheckingForUpdates: state({ tab: "app", updates: updates({ kind: "checking" }) }),
  UpdatesNotChecked: state({ tab: "app", updates: updates({ kind: "not_checked" }) }),
  UpdatesOff: state({ tab: "app", updates: { status: { kind: "off" }, last_check: null } }),
  NoRole: state({ snapshot: { ...GAME, role: null, dev_mode: false } }),
  Developing: state({
    snapshot: { ...GAME, presence: { game_title: "Metroid Fusion", developing: true } },
  }),
  LongGame: state({
    snapshot: LONG_GAME,
    activity: {
      playing: {
        ...PLAYING,
        name: LONG_GAME.presence!.game_title,
        details: LONG_GAME.rich_presence,
        large_image: null,
        small_image: null,
        state: "🏆 Softcore",
        party: { size: 71, max: 213 },
      },
      developing: DEVELOPING,
    },
  }),
  NoAchievements: state({
    snapshot: {
      ...GAME,
      last_game: { ...GAME.last_game!, achievements: [], playtime_seconds: 0 },
      badges: [],
    },
  }),
  NoPictures: state({ snapshot: { ...GAME, badges: Array<null>(TILES.length).fill(null) } }),
  KeyUnreadable: state({
    tab: "account",
    account: { ...ACCOUNT, key: "unreadable" },
    snapshot: gone({ kind: "missing_credentials" }, null),
  }),
  KeyNotKept: state({ tab: "account", account: { ...ACCOUNT, key: "not_kept" } }),
};

export const LOG_LINES: LogLine[] = [
  ["13:01:58", "INFO", "WORKER", "loop_started", ""],
  ["13:01:59", "INFO", "RA", "connection_succeeded", ""],
  ["13:01:59", "INFO", "DISCORD", "ipc_connected", "pipe=0 elapsed_ms=38"],
  ["13:02:00", "INFO", "RA", "playtime_seeded", "playtime_sec=22330"],
  ["13:02:00", "INFO", "RA", "play_mode_changed", "mode=hardcore"],
  [
    "13:02:00",
    "INFO",
    "RA",
    "session_active",
    'game_id=1588 console="Game Boy Advance" rich_presence_present=true',
  ],
  [
    "13:02:00",
    "INFO",
    "DISCORD",
    "presence_update_succeeded",
    "game_id=1588 pipe=0 achievements=31/59 buttons=2",
  ],
  ["13:02:01", "DEBUG", "WORKER", "sleeping", "wait_sec=60"],
  [
    "13:05:00",
    "WARNING",
    "RA",
    "request_failed",
    'error_type=network detail="API error: network unavailable" consecutive_errors=1',
  ],
  ["13:05:00", "INFO", "WORKER", "backing_off", "wait_sec=60"],
  [
    "13:06:00",
    "ERROR",
    "RA",
    "request_failed",
    'error_type=network detail="API error: network unavailable" consecutive_errors=2',
  ],
  ["13:06:00", "INFO", "WORKER", "backing_off", "wait_sec=60"],
].map(([time, level, area, event, fields]) => ({
  time: `2026-12-21 ${time},120`,
  level: level!,
  area: area!,
  event: event!,
  fields: fields!,
}));
