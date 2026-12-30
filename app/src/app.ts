import { listen } from "@tauri-apps/api/event";
import { accountView, type AccountView } from "./account";
import { bindAppTab, showAppInfo } from "./app_tab";
import { backend, type ClearAfter, type Snapshot } from "./backend";
import { bindSwitches } from "./controls/switch";
import { element } from "./dom";
import { closeSetupDialog } from "./emulator_setup";
import { bindLinks } from "./links";
import { bindLogs } from "./logs";
import { bindStatusAction, nowView, type Action } from "./now";
import { bindPopupsTab } from "./popups_tab";
import { previewView } from "./preview";
import { clearProblem, showProblem } from "./problem";
import { showRole } from "./role";
import { SettingsStore } from "./settings";
import { followSnapshots } from "./state";
import { bindTabs } from "./tabs";
import { bindUpdates, focusUpdates } from "./updates";

const TRY_NOW_MS = 1000;

export async function startApp(): Promise<void> {
  let snapshot: Snapshot | undefined;
  let clearAfter: ClearAfter = 3;
  let account: AccountView | undefined;
  let showPreview: ((snapshot: Snapshot) => void) | undefined;
  let refreshLogs: (() => Promise<void>) | undefined;
  let refreshEmulators: (() => Promise<void>) | undefined;

  const showNow = nowView();
  const show = (): void => {
    if (snapshot) {
      showNow(snapshot, clearAfter);
      showRole(snapshot);
      account?.update(snapshot);
      showPreview?.(snapshot);
    }
  };

  const selectTab = bindTabs(element("tabs"), (tab) => {
    closeSetupDialog();
    if (tab === "tab-logs") {
      void refreshLogs?.();
    } else if (tab === "tab-popups") {
      void refreshEmulators?.();
    }
  });
  bindLinks(document.body);
  bindStatusAction(runAction);
  const following = followSnapshots((next) => {
    snapshot = next;
    show();
  });

  const panels = Array.from(document.querySelectorAll<HTMLElement>('[role="tabpanel"]'));
  panels.forEach((panel) => panel.toggleAttribute("inert", true));
  const [info, settings, saved] = await Promise.all([
    backend.appInfo(),
    backend.settings(),
    backend.account(),
  ]);
  showAppInfo(info);
  await bindUpdates(info);
  const store = new SettingsStore(settings);
  bindSwitches(document, store);
  bindAppTab(store);
  refreshEmulators = bindPopupsTab(store, info);
  account = accountView(info.system, saved);
  showPreview = previewView(store, info.system);
  refreshLogs = bindLogs(store);
  element("change-time").addEventListener("click", () => {
    selectTab("tab-app");
    element("clear-after").focus();
  });
  if (!account.signedIn) {
    selectTab("tab-account");
  }
  await listen("show-updates", () => {
    selectTab("tab-app");
    focusUpdates();
  });
  panels.forEach((panel) => panel.toggleAttribute("inert", false));
  store.follow((settings) => {
    clearAfter = settings.clear_after;
    if (snapshot) {
      showNow(snapshot, clearAfter);
    }
  });
  await following;
  show();
}

async function runAction(action: Action): Promise<void> {
  try {
    if (action === "connect") {
      const { username } = await backend.account();
      await backend.connect(username, null);
    } else if (action === "disconnect") {
      await backend.disconnect();
    } else {
      await backend.tryNow();
      await new Promise((resolve) => setTimeout(resolve, TRY_NOW_MS));
    }
    clearProblem();
  } catch (error) {
    showProblem(error);
  }
}
