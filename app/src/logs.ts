import { backend, type LogLevel, type LogLine } from "./backend";
import { bindSegmented, pressSegment } from "./controls/segmented";
import { element } from "./dom";
import type { SettingsStore } from "./settings";

const REFRESH_MS = 2000;
const COPIED_MS = 2000;
const LEVELS: LogLevel[] = ["error", "warning", "info", "debug"];

export function bindLogs(store: SettingsStore): () => Promise<void> {
  const log = element("log");
  const areas = element<HTMLSelectElement>("log-area");
  const levels = element("log-level");
  let lines: LogLine[] = [];
  let level: LogLevel = store.current.log_level;

  const visible = (): LogLine[] =>
    lines.filter(
      (line) => shows(level, line.level) && (areas.value === "" || areas.value === line.area),
    );

  const render = (): void => {
    const atEnd = log.scrollHeight - log.scrollTop - log.clientHeight < 8;
    log.replaceChildren(...visible().map(row));
    if (atEnd) {
      log.scrollTop = log.scrollHeight;
    }
  };

  const showAreas = (): void => {
    const known = Array.from(areas.options, (option) => option.value);
    const found = new Set(lines.map((line) => line.area));
    areas.append(...[...found].filter((area) => !known.includes(area)).map((area) => new Option(area)));
  };

  const refresh = async (): Promise<void> => {
    const next = await backend.logLines();
    if (JSON.stringify(next) !== JSON.stringify(lines)) {
      lines = next;
      showAreas();
      render();
    }
  };

  bindSegmented(levels, (value) => {
    level = value as LogLevel;
    pressSegment(levels, level);
    render();
    const written = level === "debug" ? "debug" : "info";
    if (store.current.log_level !== written) {
      store.change({ log_level: written });
    }
  });
  areas.addEventListener("change", render);
  bindCopy(() => visible().map(text).join("\n"));
  element("open-logs").addEventListener("click", () => void backend.openLogs());

  pressSegment(levels, level);
  window.setInterval(() => {
    if (!element("panel-logs").hidden && !document.hidden) {
      void refresh();
    }
  }, REFRESH_MS);
  return refresh;
}

function bindCopy(content: () => string): void {
  const button = element("copy-log");
  button.addEventListener("click", async () => {
    const copied = await copy(content());
    button.textContent = copied ? "Copied" : "Couldn't copy";
    window.setTimeout(() => {
      button.textContent = "Copy";
    }, COPIED_MS);
  });
}

async function copy(content: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(content);
    return true;
  } catch {
    const field = document.createElement("textarea");
    field.value = content;
    document.body.append(field);
    field.select();
    const copied = document.execCommand("copy");
    field.remove();
    return copied;
  }
}

function shows(minimum: LogLevel, level: string): boolean {
  const rank = LEVELS.indexOf(level.toLowerCase() as LogLevel);
  return rank <= LEVELS.indexOf(minimum);
}

function row(line: LogLine): HTMLElement {
  const row = document.createElement("div");
  row.className = "log-line";
  row.dataset.level = line.level.toLowerCase();
  const event = cell("log-event", line.event);
  if (line.fields) {
    event.append(" ", cell("log-fields", line.fields));
  }
  row.append(
    cell("log-time", clock(line.time)),
    cell("log-level", line.level),
    cell("log-area", line.area),
    event,
  );
  return row;
}

function cell(name: string, content: string): HTMLElement {
  const cell = document.createElement("span");
  cell.className = name;
  cell.textContent = content;
  return cell;
}

function clock(time: string): string {
  return time.slice(11, 19);
}

function text({ time, level, area, event, fields }: LogLine): string {
  return [time, level, `[${area}]`, event, fields].filter(Boolean).join(" ");
}
