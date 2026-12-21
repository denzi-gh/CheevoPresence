import { backend, type Settings } from "./backend";
import { clearProblem, showProblem } from "./problem";

type Listener = (settings: Settings) => void;

export class SettingsStore {
  #settings: Settings;
  #listeners: Listener[] = [];
  #changed = false;
  #saving = false;

  constructor(settings: Settings) {
    this.#settings = settings;
  }

  get current(): Settings {
    return this.#settings;
  }

  follow(listener: Listener): void {
    this.#listeners.push(listener);
    listener(this.#settings);
  }

  change(change: Partial<Settings>): void {
    this.#changed = true;
    this.#show({ ...this.#settings, ...change });
    void this.#save();
  }

  #show(settings: Settings): void {
    this.#settings = settings;
    for (const listener of this.#listeners) {
      listener(settings);
    }
  }

  async #save(): Promise<void> {
    if (this.#saving) {
      return;
    }
    this.#saving = true;
    while (this.#changed) {
      this.#changed = false;
      try {
        await backend.saveSettings(this.#settings);
        clearProblem();
      } catch (error) {
        showProblem(error);
        const saved = await backend.settings();
        if (!this.#changed) {
          this.#show(saved);
        }
      }
    }
    this.#saving = false;
  }
}
