import type { System } from "../backend";
import { THEMES, type Theme } from "../theme";
import { mockBackend } from "./mock";
import { STATES } from "./states";

const query = new URLSearchParams(location.search);
const name = query.get("state");

if (name === null) {
  showList();
} else {
  await showState(name);
}

function showList(): void {
  document.body.style.cssText = "display: block; overflow: auto; padding: 24px";
  for (const state of Object.keys(STATES)) {
    const row = document.createElement("p");
    row.append(state);
    for (const theme of THEMES) {
      const link = document.createElement("a");
      link.href = `?state=${state}&theme=${theme}`;
      link.textContent = theme;
      row.append(" ", link);
    }
    document.body.append(row);
  }
}

async function showState(name: string): Promise<void> {
  const state = STATES[name];
  if (!state) {
    throw new Error(`There is no state "${name}"`);
  }
  const page = await (await fetch("/index.html")).text();
  document.body.innerHTML = new DOMParser().parseFromString(page, "text/html").body.innerHTML;
  const theme = (query.get("theme") ?? "graphite") as Theme;
  const system = (query.get("system") ?? "windows") as System;
  mockBackend({ ...state, settings: { ...state.settings, theme } }, { version: "2.0.0", system });
  await import("../main");
  document.getElementById(`tab-${state.tab}`)?.click();
}
