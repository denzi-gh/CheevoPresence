import "@fontsource/atkinson-hyperlegible-next/400.css";
import "@fontsource/atkinson-hyperlegible-next/500.css";
import "@fontsource/atkinson-hyperlegible-next/600.css";
import "@fontsource/atkinson-hyperlegible-next/700.css";
import "@fontsource/atkinson-hyperlegible-mono/400.css";
import "./styles/themes.css";
import "./styles/base.css";
import "./styles/layout.css";

import { renderEmptyMosaic } from "./mosaic";
import { bindTabs } from "./tabs";
import { bindThemeSelect } from "./theme";

function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`#${id} is missing from index.html`);
  }
  return found as T;
}

renderEmptyMosaic(element("mosaic"));
bindTabs(element("tabs"));
bindThemeSelect(element<HTMLSelectElement>("theme"));
