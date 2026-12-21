import { describe, expect, it } from "vitest";
import type { Account, System } from "../src/backend";
import { byId, click, commands, named, openWindow, settle, text, useWindow } from "./window";

const ACCOUNT: Account = { username: "Denzi", key: "saved", key_location: "keyring" };

function field(id: string): HTMLInputElement {
  return byId<HTMLInputElement>(id);
}

async function submit(): Promise<void> {
  byId("account-form").dispatchEvent(new Event("submit", { cancelable: true }));
  await settle();
}

function selectedTab(): string {
  return document.querySelector('[role="tab"][aria-selected="true"]')!.id;
}

describe("the account tab", () => {
  useWindow();

  it("opens on the first run", async () => {
    await openWindow("G-FirstRun");
    expect(selectedTab()).toBe("tab-account");
    expect(byId("panel-account").dataset.view).toBe("first-run");
    expect(text("save-account")).toBe("Connect");
    expect(text("first-run-note")).toBe("Encrypted with your Windows account. Never written to logs.");
  });

  it("stays closed with a saved account", async () => {
    await openWindow("G-Presence");
    expect(selectedTab()).toBe("tab-presence");
    expect(byId("panel-account").dataset.view).toBe("signed-in");
  });

  it("connects a new account", async () => {
    const calls = await openWindow("G-FirstRun");
    field("username").value = "Denzi";
    field("api-key").value = "new-key";
    await submit();
    expect(calls.at(-2)).toEqual({ command: "connect", args: { username: "Denzi", key: "new-key" } });
    expect(byId("panel-account").dataset.view).toBe("signed-in");
    expect(field("api-key").value).toBe("");
  });

  it("keeps the saved key when only the name changes", async () => {
    const calls = await openWindow("G-Account");
    field("username").value = "Other";
    await submit();
    expect(calls.at(-2)?.args).toEqual({ username: "Other", key: null });
  });

  it("fetches the saved key only on request", async () => {
    const calls = await openWindow("G-Account");
    const key = field("api-key");
    expect([key.type, key.value]).toEqual(["password", ""]);
    expect(commands(calls)).not.toContain("saved_key");

    await click(named("button", "Show"));
    expect([key.type, key.value]).toEqual(["text", "kq3PzW8vLr0aTn5eYc2M"]);
    await click(named("button", "Hide"));
    expect([key.type, key.value]).toEqual(["password", ""]);
  });

  it("keeps a typed key when it is hidden again", async () => {
    const calls = await openWindow("G-FirstRun");
    field("api-key").value = "typed";
    await click(named("button", "Show"));
    await click(named("button", "Hide"));
    expect(field("api-key").value).toBe("typed");
    expect(commands(calls)).not.toContain("saved_key");
  });

  it("marks a rejected key", async () => {
    await openWindow("G-KeyRejected");
    expect(text("api-key-help")).toBe(
      "RetroAchievements rejected this key. Copy it again from your RA settings and save.",
    );
    expect(field("api-key").getAttribute("aria-invalid")).toBe("true");
    expect(byId("account-attention").hidden).toBe(false);
    expect(byId("account-role").hidden).toBe(true);
  });

  it("asks again for a key that can't be read", async () => {
    await openWindow("KeyUnreadable");
    expect(text("api-key-help")).toBe("Your saved API key couldn't be read. Enter it again.");
    expect(field("api-key").placeholder).toBe("");
    expect(byId("account-attention").hidden).toBe(false);
  });

  it.each([
    ["windows", "keyring", "Your key is encrypted with your Windows account and never written to logs."],
    ["mac", "keyring", "Your key is stored in your Keychain and never written to logs."],
    ["linux", "keyring", "Your key is stored in your keyring and never written to logs."],
    [
      "linux",
      "file",
      "Your key is stored in a file only your user account can read and never written to logs.",
    ],
  ] as [System, Account["key_location"], string][])("says where %s keeps the key", async (system, key_location, note) => {
    await openWindow("G-Account", {
      info: { version: "2.0.0", system },
      account: { ...ACCOUNT, key_location },
    });
    expect(text("key-note")).toBe(note);
  });

  it("warns about a key that is not kept", async () => {
    await openWindow("KeyNotKept");
    expect(text("key-note")).toBe(
      "Your key couldn't be saved. You'll need to enter it again after a restart.",
    );
  });

  it("signs out", async () => {
    const calls = await openWindow("G-Account");
    await click(named("button", "Sign out"));
    expect(commands(calls)).toContain("sign_out");
    expect(byId("panel-account").dataset.view).toBe("first-run");
    expect([field("username").value, field("api-key").placeholder]).toEqual(["", ""]);
  });

  it.each([
    ["sign_out", "key_not_removed", "Your key couldn't be removed from this computer, so you're still signed in."],
    ["connect", "missing_credentials", "Enter your username and your Web API key."],
    ["connect", "not_saved", "Your settings couldn't be saved. Check that the settings folder is writable."],
  ])("explains why %s failed: %s", async (command, error, problem) => {
    await openWindow("G-Account", { fail: { [command]: error } });
    await (command === "connect" ? submit() : click(named("button", "Sign out")));
    expect(text("problem")).toBe(problem);
    expect([byId("problem").hidden, byId("problem").getAttribute("role")]).toEqual([false, "alert"]);
    expect(field("username").value).toBe("Denzi");
  });

  it.each([
    ["Open RA settings", "ra_settings"],
    ["Your RA profile", "ra_profile"],
  ])("opens %s", async (name, link) => {
    const calls = await openWindow("G-Account");
    await click(named("link", name));
    expect(calls.at(-1)).toEqual({ command: "open_link", args: { link } });
  });
});
