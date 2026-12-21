import { listen } from "@tauri-apps/api/event";
import { backend, type AppInfo, type UpdateFailure, type Updates } from "./backend";
import { element, setText } from "./dom";
import { clock } from "./time";

const REASONS: Record<UpdateFailure, string> = {
  interrupted: "The download stopped, so nothing was installed.",
  wrong_signature: "The download's signature didn't match, so nothing was installed.",
  not_installed: "The new version couldn't be installed.",
};

const CONTROLS = ["update-action", "update-bar", "update-retry"];

export async function bindUpdates({ version }: AppInfo): Promise<void> {
  const action = element<HTMLButtonElement>("update-action");
  action.addEventListener("click", () => {
    if (action.getAttribute("aria-disabled") === "true") {
      return;
    }
    void (action.dataset.action === "install" ? backend.installUpdate() : backend.checkForUpdates());
  });
  element("update-retry").addEventListener("click", () => void backend.installUpdate());

  let updated = false;
  await listen<Updates>("updates", ({ payload }) => {
    updated = true;
    show(payload, version);
  });
  const current = await backend.updates();
  if (!updated) {
    show(current, version);
  }
}

export function focusUpdates(): void {
  CONTROLS.map((id) => element(id))
    .find((control) => !control.closest("[hidden]"))
    ?.focus();
}

function show(updates: Updates, current: string): void {
  const { status } = updates;
  const focused = document.activeElement?.closest("#updates") ? document.activeElement : null;

  element("update-info").hidden = status.kind === "downloading" || status.kind === "failed";
  element("update-progress").hidden = status.kind !== "downloading";
  element("update-failed").hidden = status.kind !== "failed";
  element("update-dot").hidden = status.kind !== "available" && status.kind !== "failed";

  if (status.kind === "downloading") {
    showProgress(status.version, status.percent);
  } else if (status.kind === "failed") {
    setText("update-reason", `${REASONS[status.reason]} You still have ${current}.`);
    setText("update-download", `Download ${status.version} from GitHub`);
  } else {
    showInfo(updates, current);
  }

  if (focused?.closest("[hidden]")) {
    focusUpdates();
  }
}

function showInfo({ status, last_check }: Updates, current: string): void {
  const action = element("update-action");
  const available = status.kind === "available";
  action.hidden = status.kind === "off";
  action.textContent = available ? "Install update" : "Check now";
  action.dataset.action = available ? "install" : "check";
  action.classList.toggle("button-primary", available);
  action.setAttribute("aria-disabled", String(status.kind === "checking"));
  element("update-notes").hidden = !available;

  switch (status.kind) {
    case "off":
      setText("update-title", `CheevoPresence ${current}`);
      setText("update-sub", "Development build. It doesn't look for updates.");
      break;
    case "checking":
      setText("update-title", `CheevoPresence ${current}`);
      setText("update-sub", "Checking for updates…");
      break;
    case "up_to_date":
      setText("update-title", `CheevoPresence ${current} is up to date`);
      setText("update-sub", `${lastChecked(last_check)}Checks again every 6 hours.`);
      break;
    case "not_checked":
      setText("update-title", "Couldn't check for updates");
      setText("update-sub", `You have ${current}. ${lastChecked(last_check)}Tries again on its own.`);
      break;
    case "available":
      setText("update-title", `Version ${status.version} is available`);
      setText("update-sub", `You have ${current}.`);
  }
}

function showProgress(version: string, percent: number | null): void {
  const progress = element("update-bar");
  setText("update-progress-title", `Downloading ${version}…`);
  progress.style.setProperty("--done", `${percent ?? 0}%`);
  if (percent === null) {
    progress.removeAttribute("aria-valuenow");
  } else {
    progress.setAttribute("aria-valuenow", String(percent));
  }
}

function lastChecked(checkedAt: string | null): string {
  return checkedAt ? `Last checked ${clock(checkedAt)}. ` : "";
}
