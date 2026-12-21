const EMPTY_CELLS = 56;

export function renderEmptyMosaic(mosaic: HTMLElement): void {
  mosaic.replaceChildren(
    ...Array.from({ length: EMPTY_CELLS }, () => {
      const cell = document.createElement("span");
      cell.className = "cell cell-empty";
      return cell;
    }),
  );
}
