import type { Achievement, PlayMode } from "./backend";

const EMPTY_CELLS = 56;
const MIN_COLUMNS = 8;

interface Cell {
  kind: "empty" | "locked" | "unlocked" | "stale";
  image: string | null;
}

export function renderEmptyMosaic(mosaic: HTMLElement, label: string): void {
  render(mosaic, label, Array<Cell>(EMPTY_CELLS).fill({ kind: "empty", image: null }));
}

export function renderMosaic(
  mosaic: HTMLElement,
  achievements: Achievement[],
  badges: (string | null)[],
  mode: PlayMode | null,
  stale: boolean,
): number {
  const unlocked = achievements.map(({ unlock }) =>
    mode === "hardcore" ? unlock === "hardcore" : unlock !== "locked",
  );
  const count = unlocked.filter(Boolean).length;
  render(
    mosaic,
    `${count} of ${achievements.length} achievements unlocked`,
    unlocked.map((done, index) => {
      const badge = badges[index];
      return {
        kind: done ? (stale ? "stale" : "unlocked") : "locked",
        image: badge ? `${badge}${done ? "" : "_lock"}.png` : null,
      };
    }),
  );
  return count;
}

function render(mosaic: HTMLElement, label: string, cells: Cell[]): void {
  const columns = Math.max(MIN_COLUMNS, Math.ceil(Math.sqrt(cells.length)));
  mosaic.style.setProperty("--columns", String(columns));
  mosaic.setAttribute("aria-label", label);
  while (mosaic.children.length > cells.length) {
    mosaic.lastElementChild!.remove();
  }
  while (mosaic.children.length < cells.length) {
    mosaic.append(document.createElement("span"));
  }
  cells.forEach(({ kind, image }, index) => {
    const cell = mosaic.children[index]!;
    cell.className = `cell cell-${kind}`;
    if (cell.firstElementChild?.getAttribute("src") !== (image ?? undefined)) {
      cell.replaceChildren(...(image ? [picture(image)] : []));
    }
  });
}

function picture(source: string): HTMLElement {
  const picture = document.createElement("img");
  picture.alt = "";
  picture.hidden = true;
  picture.addEventListener("load", () => {
    picture.hidden = false;
  });
  picture.addEventListener("error", () => picture.remove());
  picture.src = source;
  return picture;
}
