import type { PlayMode, Unlock } from "./backend";

const EMPTY_CELLS = 56;
const MIN_COLUMNS = 8;

export function renderEmptyMosaic(mosaic: HTMLElement, label: string): void {
  render(mosaic, label, Array.from({ length: EMPTY_CELLS }, () => "cell-empty"));
}

export function renderMosaic(
  mosaic: HTMLElement,
  achievements: Unlock[],
  mode: PlayMode | null,
  stale: boolean,
): number {
  const unlocked = achievements.map((unlock) => counts(unlock, mode));
  const count = unlocked.filter(Boolean).length;
  render(
    mosaic,
    `${count} of ${achievements.length} achievements unlocked`,
    unlocked.map((done) => (done ? (stale ? "cell-stale" : "cell-unlocked") : "cell-locked")),
  );
  return count;
}

function counts(unlock: Unlock, mode: PlayMode | null): boolean {
  return mode === "hardcore" ? unlock === "hardcore" : unlock !== "locked";
}

function render(mosaic: HTMLElement, label: string, cells: string[]): void {
  const columns = Math.max(MIN_COLUMNS, Math.ceil(Math.sqrt(cells.length)));
  mosaic.style.setProperty("--columns", String(columns));
  mosaic.setAttribute("aria-label", label);
  mosaic.replaceChildren(
    ...cells.map((kind) => {
      const cell = document.createElement("span");
      cell.className = `cell ${kind}`;
      return cell;
    }),
  );
}
