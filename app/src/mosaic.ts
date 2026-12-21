import type { Unlock } from "./state";

const EMPTY_CELLS = 56;
const MIN_COLUMNS = 8;

export function renderEmptyMosaic(mosaic: HTMLElement): void {
  render(mosaic, "No game yet", Array.from({ length: EMPTY_CELLS }, () => "cell-empty"));
}

export function renderMosaic(mosaic: HTMLElement, achievements: Unlock[], stale: boolean): void {
  const unlocked = achievements.filter((unlock) => unlock !== "locked").length;
  render(
    mosaic,
    `${unlocked} of ${achievements.length} achievements unlocked`,
    achievements.map((unlock) => {
      if (unlock === "locked") {
        return "cell-locked";
      }
      return stale ? "cell-stale" : "cell-unlocked";
    }),
  );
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
