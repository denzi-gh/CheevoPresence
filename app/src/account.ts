import { backend, type Account, type Snapshot, type System } from "./backend";
import { element, setText } from "./dom";
import { clearProblem, showProblem } from "./problem";

const HELP = "On retroachievements.org under Settings, then Keys.";
const REJECTED = "RetroAchievements rejected this key. Copy it again from your RA settings and save.";
const UNREADABLE = "Your saved API key couldn't be read. Enter it again.";
const NOT_KEPT = "Your key couldn't be saved. You'll need to enter it again after a restart.";

const PLACES: Record<System, [stored: string, short: string]> = {
  windows: ["encrypted with your Windows account", "Encrypted with your Windows account"],
  mac: ["stored in your Keychain", "Stored in your Keychain"],
  linux: ["stored in your keyring", "Stored in your keyring"],
};
const FILE: [stored: string, short: string] = [
  "stored in a file only your user account can read",
  "Stored in a file only you can read",
];

const MASK = "•".repeat(20);

export interface AccountView {
  signedIn: boolean;
  update(snapshot: Snapshot): void;
}

export function accountView(system: System, initial: Account): AccountView {
  const username = element<HTMLInputElement>("username");
  const key = element<HTMLInputElement>("api-key");
  const showKey = element("show-key");
  const save = element("save-account");
  let account = initial;
  let rejected = false;
  let busy = false;
  let revealed: string | null = null;

  const signedIn = (): boolean => account.username !== "" && account.key !== "missing";

  const hideKey = (): void => {
    if (key.value === revealed) {
      key.value = "";
    }
    revealed = null;
    key.type = "password";
    showKey.textContent = "Show";
  };

  const showHelp = (): void => {
    const unreadable = account.key === "unreadable";
    const broken = rejected || unreadable;
    setText("api-key-help", rejected ? REJECTED : unreadable ? UNREADABLE : HELP);
    element("panel-account").dataset.key = broken ? "broken" : "ok";
    key.ariaInvalid = broken ? "true" : null;
    element("account-attention").hidden = !broken;
  };

  const showAccount = (next: Account): void => {
    account = next;
    const [stored, short] = account.key_location === "file" ? FILE : PLACES[system];
    const saved = account.key === "saved" || account.key === "not_kept";
    element("panel-account").dataset.view = signedIn() ? "signed-in" : "first-run";
    username.value = account.username;
    key.value = "";
    key.placeholder = saved ? MASK : "";
    hideKey();
    save.textContent = signedIn() ? "Save and reconnect" : "Connect";
    setText("first-run-note", `${short}. Never written to logs.`);
    setText(
      "key-note",
      account.key === "not_kept" ? NOT_KEPT : `Your key is ${stored} and never written to logs.`,
    );
    element("key-note").dataset.tone = account.key === "not_kept" ? "warn" : "";
    showHelp();
  };

  const change = async (action: () => Promise<void>): Promise<void> => {
    if (busy) {
      return;
    }
    busy = true;
    save.ariaDisabled = "true";
    try {
      await action();
      clearProblem();
      showAccount(await backend.account());
    } catch (error) {
      showProblem(error);
    }
    busy = false;
    save.ariaDisabled = null;
  };

  const signOut = async (): Promise<void> => {
    try {
      await backend.signOut();
    } catch (error) {
      showAccount(await backend.account());
      throw error;
    }
  };

  element("account-form").addEventListener("submit", (event) => {
    event.preventDefault();
    void change(() => backend.connect(username.value, key.value || null));
  });
  element("sign-out").addEventListener("click", () => void change(signOut));
  showKey.addEventListener("click", async () => {
    if (key.type === "text") {
      hideKey();
      return;
    }
    if (key.value === "" && key.placeholder !== "") {
      revealed = await backend.savedKey();
      key.value = revealed ?? "";
    }
    key.type = "text";
    showKey.textContent = "Hide";
  });

  showAccount(initial);
  return {
    get signedIn() {
      return signedIn();
    },
    update: ({ status }) => {
      rejected = status.kind === "ra_failed" && status.error.kind === "invalid_key";
      showHelp();
    },
  };
}
