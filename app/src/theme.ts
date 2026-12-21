export const THEMES = ["system", "graphite", "paper", "moss", "coal", "ra"] as const;

export type Theme = (typeof THEMES)[number];

export function applyTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme;
}
