import { backend, type Link } from "./backend";

export function bindLinks(root: HTMLElement): void {
  root.addEventListener("click", (event) => {
    const link = (event.target as Element).closest<HTMLElement>("[data-link]")?.dataset.link;
    if (link) {
      void backend.openLink(link as Link);
    }
  });
}
