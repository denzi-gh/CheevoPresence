export type SelectTab = (id: string) => void;

export function bindTabs(tablist: HTMLElement, onSelect: SelectTab = () => {}): SelectTab {
  const tabs = Array.from(tablist.querySelectorAll<HTMLElement>('[role="tab"]'));

  const select = (selected: HTMLElement): void => {
    for (const tab of tabs) {
      const active = tab === selected;
      tab.setAttribute("aria-selected", String(active));
      tab.tabIndex = active ? 0 : -1;
      panelOf(tab).hidden = !active;
    }
    onSelect(selected.id);
  };

  tablist.addEventListener("click", (event) => {
    const tab = (event.target as Element).closest<HTMLElement>('[role="tab"]');
    if (tab) {
      select(tab);
    }
  });

  tablist.addEventListener("keydown", (event) => {
    const shown = tabs.filter((tab) => !tab.hidden);
    const current = shown.indexOf(document.activeElement as HTMLElement);
    const target = shown[nextIndex(event.key, current, shown.length)];
    if (current < 0 || !target) {
      return;
    }
    event.preventDefault();
    select(target);
    target.focus();
  });

  const initial = tabs.find((tab) => tab.getAttribute("aria-selected") === "true") ?? tabs[0];
  if (initial) {
    select(initial);
  }

  return (id) => {
    const tab = tabs.find((tab) => tab.id === id);
    if (tab) {
      select(tab);
    }
  };
}

function panelOf(tab: HTMLElement): HTMLElement {
  const id = tab.getAttribute("aria-controls");
  const panel = id ? document.getElementById(id) : null;
  if (!panel) {
    throw new Error(`Tab "${tab.id}" has no panel`);
  }
  return panel;
}

function nextIndex(key: string, current: number, count: number): number {
  switch (key) {
    case "ArrowRight":
      return (current + 1) % count;
    case "ArrowLeft":
      return (current - 1 + count) % count;
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return -1;
  }
}
