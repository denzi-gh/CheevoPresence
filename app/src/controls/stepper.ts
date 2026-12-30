export interface Steps {
  min: number;
  max: number;
  step: number;
  unit: string;
}

export function bindStepper(
  stepper: HTMLElement,
  { min, max, step, unit }: Steps,
  choose: (value: number) => void,
): (value: number) => void {
  const [down, up] = stepper.querySelectorAll<HTMLElement>("[data-step]");
  const shown = stepper.querySelector(".stepper-value")!;
  let current = min;

  const choices = (): [lower: number, higher: number] => [
    Math.max(min, (Math.ceil(current / step) - 1) * step),
    Math.min(max, (Math.floor(current / step) + 1) * step),
  ];

  const bind = (button: HTMLElement, choice: () => number): void =>
    button.addEventListener("click", () => {
      if (choice() !== current) {
        choose(choice());
      }
    });
  bind(down!, () => choices()[0]);
  bind(up!, () => choices()[1]);

  return (value) => {
    current = value;
    shown.textContent = `${value}${unit}`;
    down!.setAttribute("aria-disabled", String(value <= min));
    up!.setAttribute("aria-disabled", String(value >= max));
  };
}
