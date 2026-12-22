import { backend, type AppInfo, type PopupSample } from "./backend";
import { bindStepper } from "./controls/stepper";
import { element } from "./dom";
import type { SettingsStore } from "./settings";

const VOLUME = { min: 0, max: 100, step: 10, unit: "%" };

export function bindPopupsTab(store: SettingsStore, { system }: AppInfo): void {
  element("tab-popups").hidden = system !== "windows";

  const showVolume = bindStepper(element("popup-volume"), VOLUME, (popup_volume) =>
    store.change({ popup_volume }),
  );
  store.follow(({ popup_volume }) => showVolume(popup_volume));

  element("try-popups").addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLElement>("[data-sample]");
    if (button) {
      void backend.testPopup(button.dataset.sample as PopupSample);
    }
  });
}
