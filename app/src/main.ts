import "@fontsource/atkinson-hyperlegible-next/400.css";
import "@fontsource/atkinson-hyperlegible-next/500.css";
import "@fontsource/atkinson-hyperlegible-next/600.css";
import "@fontsource/atkinson-hyperlegible-next/700.css";
import "@fontsource/atkinson-hyperlegible-mono/400.css";
import "./styles/themes.css";
import "./styles/base.css";
import "./styles/layout.css";

import { element } from "./dom";
import { showNow } from "./now";
import { followSnapshots } from "./state";
import { bindTabs } from "./tabs";
import { bindThemeSelect } from "./theme";

bindTabs(element("tabs"));
bindThemeSelect(element<HTMLSelectElement>("theme"));
void followSnapshots(showNow);
