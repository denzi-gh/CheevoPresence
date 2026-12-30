import {
  backend,
  type AppInfo,
  type Corner,
  type Emulator,
  type EmulatorView,
  type PopupSample,
  type PopupSound,
} from "./backend";
import { bindStepper } from "./controls/stepper";
import { element, setText } from "./dom";
import { NAMES, setupDialog, stateText } from "./emulator_setup";
import type { SettingsStore } from "./settings";

const VOLUME = { min: 0, max: 100, step: 10, unit: "%" };
const REFRESH_MS = 2000;

export function bindPopupsTab(
  store: SettingsStore,
  { system }: AppInfo,
): () => Promise<void> {
  element("tab-popups").hidden = system !== "windows";

  const corner = element<HTMLSelectElement>("popup-corner");
  corner.addEventListener("change", () => store.change({ popup_corner: corner.value as Corner }));

  const sound = element<HTMLSelectElement>("popup-sound");
  sound.addEventListener("change", () => store.change({ popup_sound: sound.value as PopupSound }));

  const showVolume = bindStepper(element("popup-volume"), VOLUME, (popup_volume) =>
    store.change({ popup_volume }),
  );
  store.follow(({ popup_corner, popup_sound, popup_volume }) => {
    corner.value = popup_corner;
    sound.value = popup_sound;
    showVolume(popup_volume);
  });

  const toggle = element("popup-settings-toggle");
  toggle.addEventListener("click", () => {
    const settings = element("popup-settings");
    settings.hidden = !settings.hidden;
    toggle.setAttribute("aria-expanded", String(!settings.hidden));
  });

  element("popup-rows").addEventListener("click", async (event) => {
    const button = (event.target as Element).closest<HTMLElement>("[data-sample]");
    if (!button) {
      return;
    }
    const stays = await backend.testPopup(button.dataset.sample as PopupSample);
    if (button.hasAttribute("aria-pressed")) {
      button.setAttribute("aria-pressed", String(stays));
      button.textContent = stays ? "Hide" : "Test";
    }
    if (button.closest("#challenge-row")) {
      swapButtons(element("challenge-row"));
    }
  });

  let views: EmulatorView[] = [];
  const refresh = async (): Promise<void> => {
    views = await backend.emulators();
    views.forEach(showEmulator);
    setup.update(views);
  };
  const setup = setupDialog(refresh);
  for (const emulator of Object.keys(NAMES) as Emulator[]) {
    for (const [button, act] of [
      ["set-up", setup.setUp],
      ["settings", setup.open],
    ] as const) {
      element(`${emulator}-${button}`).addEventListener("click", () => {
        const view = views.find((one) => one.emulator === emulator);
        if (view) {
          act(view);
        }
      });
    }
  }
  setInterval(() => {
    if (!element("panel-popups").hidden && !document.hidden) {
      void refresh();
    }
  }, REFRESH_MS);
  return refresh;
}

function swapButtons(row: HTMLElement): void {
  for (const button of row.querySelectorAll<HTMLElement>("[data-sample]")) {
    button.hidden = !button.hidden;
  }
  row.querySelector<HTMLElement>("[data-sample]:not([hidden])")!.focus();
}

function showEmulator(view: EmulatorView): void {
  setText(`${view.emulator}-state`, stateText(view));
  element(`${view.emulator}-set-up`).hidden = view.state !== "log_off";
}
