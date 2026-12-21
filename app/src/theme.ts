export const THEMES = ["system", "graphite", "paper", "moss", "coal", "ra"] as const;

export type Theme = (typeof THEMES)[number];

export const DEFAULT_THEME: Theme = "graphite";

export function isTheme(value: string): value is Theme {
  return (THEMES as readonly string[]).includes(value);
}

export function applyTheme(theme: Theme, root: HTMLElement = document.documentElement): void {
  root.dataset.theme = theme;
}

export function bindThemeSelect(select: HTMLSelectElement, initial: Theme = DEFAULT_THEME): void {
  select.value = initial;
  applyTheme(initial);
  select.addEventListener("change", () => {
    if (isTheme(select.value)) {
      applyTheme(select.value);
    }
  });
}
