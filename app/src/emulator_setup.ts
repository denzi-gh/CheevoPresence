import {
  backend,
  type Emulator,
  type EmulatorView,
  type SetupChange,
  type SetupFile,
} from "./backend";
import { element, setText } from "./dom";
import { problemText } from "./problem";

export const NAMES: Record<Emulator, string> = {
  retroarch: "RetroArch",
  dolphin: "Dolphin",
  ralibretro: "RALibretro",
};

const REASONS: Record<string, string> = {
  log_verbosity: "Turns the log on",
  log_to_file: "Saves the log to a file",
  frontend_log_level: "Logs unlocks and leaderboards",
  WriteToFile: "Saves the log to a file",
  Verbosity: "Logs unlocks and leaderboards",
  RetroAchievements: "Turns the RetroAchievements log on",
  LogRenderTimeToFile: "Logs frames for the leaderboard tracker",
};

const OWN_CLOCK = "The leaderboard tracker is wrong while you fast-forward.";

const NOTES: Record<Emulator, string[]> = {
  retroarch: [OWN_CLOCK],
  dolphin: [],
  ralibretro: [
    "To hide RALibretro's own pop-ups, set them to None in RetroAchievements > Overlay Settings.",
    OWN_CLOCK,
  ],
};

export function setupDialog(refresh: () => Promise<void>): {
  open: (view: EmulatorView) => void;
  setUp: (view: EmulatorView) => void;
  update: (views: EmulatorView[]) => void;
} {
  const dialog = element<HTMLDialogElement>("emulator-setup");
  const setUp = element("emulator-setup-run");
  const revert = element("emulator-setup-revert");
  const close = element("emulator-setup-close");
  const confirm = confirmDialog();
  let shown: EmulatorView | undefined;

  const show = (view: EmulatorView): void => {
    if (JSON.stringify(view) === JSON.stringify(shown)) {
      return;
    }
    shown = view;
    const name = NAMES[view.emulator];
    setText("emulator-setup-title", `${name} setup`);
    setText("emulator-setup-state", stateText(view));
    setText("emulator-setup-program", view.program);
    setUp.hidden = view.state !== "log_off";
    revert.hidden = view.is_open || !reverts(view).length;
    element("emulator-setup-files").replaceChildren(
      ...(view.files.length ? view.files.map(fileSection) : [nothingToChange()]),
    );
    element("emulator-setup-notes").replaceChildren(
      ...notes(view, name).map((note) => withText("li", "", note)),
    );
    element("emulator-setup-log-row").hidden = !view.log;
    setText("emulator-setup-log", view.log);
  };

  const run = async (change: Promise<void>): Promise<void> => {
    const problem = dialog.open ? "emulator-setup-problem" : "problem";
    try {
      await change;
      setText(problem, null);
    } catch (error) {
      setText(problem, problemText(error));
    }
    await refresh();
  };

  const askToSetUp = (view: EmulatorView): void => {
    const changes = allChanges(view).filter(({ is_done }) => !is_done);
    confirm({
      title: `This changes settings in ${NAMES[view.emulator]}`,
      rows: changes.map((change) => changeRow(change, setUpValue(change))),
      action: "Change settings",
      run: async () => {
        await run(backend.setUpEmulator(view.emulator));
        (dialog.open ? close : element(`${view.emulator}-settings`)).focus();
      },
    });
  };

  close.addEventListener("click", () => dialog.close());
  setUp.addEventListener("click", () => askToSetUp(shown!));
  revert.addEventListener("click", () => {
    confirm({
      title: `This puts back settings in ${NAMES[shown!.emulator]}`,
      rows: reverts(shown!).map((change) => changeRow(change, revertValue(change))),
      action: "Revert settings",
      run: async () => {
        await run(backend.revertEmulator(shown!.emulator));
        close.focus();
      },
    });
  });

  return {
    open: (view) => {
      setText("emulator-setup-problem", null);
      show(view);
      dialog.showModal();
      element("emulator-setup-body").scrollTop = 0;
    },
    setUp: askToSetUp,
    update: (views) => {
      const view = views.find(({ emulator }) => emulator === shown?.emulator);
      if (dialog.open && view) {
        show(view);
      }
    },
  };
}

export function closeSetupDialog(): void {
  element<HTMLDialogElement>("setup-confirm").close();
  element<HTMLDialogElement>("emulator-setup").close();
}

export function stateText(view: EmulatorView): string {
  const name = NAMES[view.emulator];
  return {
    unknown: `Open ${name} once so it can be found`,
    ready: view.is_open && reverts(view).length ? `Ready. Close ${name} to revert.` : "Ready",
    log_off: "Not set up",
    still_open: `Not set up. Close ${name} first.`,
  }[view.state];
}

interface Question {
  title: string;
  rows: HTMLElement[];
  action: string;
  run: () => Promise<void>;
}

function confirmDialog(): (question: Question) => void {
  const dialog = element<HTMLDialogElement>("setup-confirm");
  const button = element("setup-confirm-run");
  let run: (() => Promise<void>) | undefined;
  element("setup-confirm-cancel").addEventListener("click", () => dialog.close());
  button.addEventListener("click", async () => {
    dialog.close();
    await run?.();
  });
  return (question) => {
    run = question.run;
    setText("setup-confirm-title", question.title);
    element("setup-confirm-changes").replaceChildren(...question.rows);
    button.textContent = question.action;
    dialog.showModal();
  };
}

function allChanges({ files }: EmulatorView): SetupChange[] {
  return files.flatMap(({ changes }) => changes);
}

function reverts(view: EmulatorView): SetupChange[] {
  return allChanges(view).filter(({ can_revert }) => can_revert);
}

function notes({ emulator, files }: EmulatorView, name: string): string[] {
  return [
    ...(files.length ? [`Nothing else in ${name} changes.`] : []),
    ...NOTES[emulator],
  ];
}

function nothingToChange(): HTMLElement {
  const group = withText("div", "group group-padded", "");
  group.append(withText("div", "row-title", "Nothing to change"));
  return group;
}

function fileSection({ name, path, changes }: SetupFile): HTMLElement {
  const section = withText("div", "", "");
  const group = withText("div", "group", "");
  group.append(
    ...changes.map((change) =>
      changeRow(change, change.is_done ? "Already set" : setUpValue(change)),
    ),
  );
  section.append(withText("div", "setup-path", path ?? name), group);
  return section;
}

function setUpValue({ old, new: wanted }: SetupChange): string {
  return `${old ?? "Not set"} → ${wanted}`;
}

function revertValue({ old, before }: SetupChange): string {
  return `${old ?? "Not set"} → ${before ?? "Not set"}`;
}

function changeRow({ section, key }: SetupChange, value: string): HTMLElement {
  const row = withText("div", "row", "");
  const text = withText("div", "row-text", "");
  text.append(
    withText("div", "row-title", REASONS[key] ?? key),
    withText("div", "row-sub setup-code", section ? `[${section}] ${key}` : key),
  );
  row.append(text, withText("div", value.includes("→") ? "setup-code" : "setup-done", value));
  return row;
}

function withText(tag: string, className: string, text: string): HTMLElement {
  const made = document.createElement(tag);
  made.className = className;
  made.textContent = text;
  return made;
}
