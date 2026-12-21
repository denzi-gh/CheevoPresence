import type { AppInfo, ClearAfter, System } from "./backend";
import { bindStepper } from "./controls/stepper";
import { element, setText } from "./dom";
import type { SettingsStore } from "./settings";
import { applyTheme, type Theme } from "./theme";

const INTERVAL = { min: 45, max: 120, step: 15 };

const TEXTS: Record<System, { autostart: string; tray: string; system: string }> = {
  windows: { autostart: "Start with Windows", tray: "tray", system: "Windows" },
  mac: { autostart: "Open at login", tray: "menu bar", system: "macOS" },
  linux: { autostart: "Start at login", tray: "tray", system: "your system" },
};

export function showAppInfo({ version, system }: AppInfo): void {
  const { autostart, tray, system: name } = TEXTS[system];
  setText("start-on-boot-title", autostart);
  setText("start-on-boot-sub", `Opens in the ${tray} and reconnects with your saved account`);
  setText("theme-sub", `System uses Paper or Graphite, following ${name}`);
  setText("version", `CheevoPresence ${version}`);
}

export function bindAppTab(store: SettingsStore): void {
  const theme = element<HTMLSelectElement>("theme");
  theme.addEventListener("change", () => store.change({ theme: theme.value as Theme }));

  const clearAfter = element<HTMLSelectElement>("clear-after");
  clearAfter.addEventListener("change", () => {
    const { value } = clearAfter;
    store.change({ clear_after: value === "never" ? value : (Number(value) as ClearAfter) });
  });

  const showInterval = bindStepper(element("interval"), INTERVAL, (interval) =>
    store.change({ interval }),
  );

  store.follow((settings) => {
    applyTheme(settings.theme);
    theme.value = settings.theme;
    clearAfter.value = String(settings.clear_after);
    showInterval(settings.interval);
  });
}
