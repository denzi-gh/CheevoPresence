import type { Settings } from "../backend";
import type { SettingsStore } from "../settings";

type Flag = { [K in keyof Settings]: Settings[K] extends boolean ? K : never }[keyof Settings];

export function bindSwitches(root: ParentNode, store: SettingsStore): void {
  for (const button of root.querySelectorAll<HTMLElement>('[role="switch"][data-setting]')) {
    const setting = button.dataset.setting as Flag;
    button.addEventListener("click", () => store.change({ [setting]: !store.current[setting] }));
    store.follow((settings) => button.setAttribute("aria-checked", String(settings[setting])));
  }
}
