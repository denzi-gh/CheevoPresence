import trophy from "./assets/trophy.png";

export function bindArt(art: HTMLElement): (url: string | null) => void {
  const image = art.querySelector("img")!;
  let wanted: string | null = null;

  const show = (url: string | null): void => {
    image.src = url ?? trophy;
    art.dataset.empty = String(url === null);
  };

  return (url) => {
    if (url === wanted) {
      return;
    }
    wanted = url;
    show(null);
    if (url === null) {
      return;
    }
    const loading = new Image();
    loading.addEventListener("load", () => {
      if (wanted === url) {
        show(url);
      }
    });
    loading.addEventListener("error", () => {
      if (wanted === url) {
        wanted = null;
      }
    });
    loading.src = url;
  };
}
