export function bindSegmented(group: HTMLElement, choose: (value: string) => void): void {
  group.addEventListener("click", (event) => {
    const value = (event.target as Element).closest("button")?.dataset.value;
    if (value) {
      choose(value);
    }
  });
}

export function pressSegment(group: HTMLElement, value: string): void {
  for (const button of group.querySelectorAll("button")) {
    button.setAttribute("aria-pressed", String(button.dataset.value === value));
  }
}
