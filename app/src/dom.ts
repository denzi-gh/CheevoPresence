export function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`#${id} is missing from index.html`);
  }
  return found as T;
}

export function setText(id: string, text: string | null | undefined): void {
  const target = element(id);
  if (target.textContent !== (text ?? "")) {
    target.textContent = text ?? "";
  }
  target.hidden = !text;
}
