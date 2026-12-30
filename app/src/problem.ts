import { setText } from "./dom";

export const NOT_SAVED = "Your settings couldn't be saved. Check that the settings folder is writable.";

const PROBLEMS: Record<string, string> = {
  missing_credentials: "Enter your username and your Web API key.",
  not_saved: NOT_SAVED,
  autostart_failed: "The autostart entry couldn't be changed. Your other settings are saved.",
  emulator_open: "Close the emulator first.",
  emulator_not_set_up: "The settings couldn't be changed. The Logs tab has the details.",
  key_not_removed: "Your key couldn't be removed from this computer, so you're still signed in.",
};

export function problemText(error: unknown): string {
  return PROBLEMS[String(error)] ?? "Something went wrong. The Logs tab has the details.";
}

export function showProblem(error: unknown): void {
  setText("problem", problemText(error));
}

export function clearProblem(): void {
  setText("problem", null);
}
