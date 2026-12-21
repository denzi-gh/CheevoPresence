---
version: 1
slug: "settings-window"
primary_target: "settings-window"
related_targets: []
---

# Settings window (CheevoPresence)

Scope: the settings window of the desktop app (all tabs and states), plus the native tray menu as a fixed constraint. Mode: operate. Audience and job: PRODUCT.md. Proof: the window shows the real current game and progress at a glance; every status is bound to real state.

Constraints: plain HTML/CSS/TypeScript in the Tauri 2 system webview, fixed window 920 x 600, standard controls only, English UI. Owner picked direction 2 (Mosaic) and asked for "a nice dark theme, not this blue": no navy or blue tint anywhere in the shell (the RA style theme is the one exception, because retroachievements.org is blue).

Decided since: five themes (Graphite default, Paper, Moss, Coal, RA style) plus System; the mosaic uses per-achievement data from API_GetGameInfoAndUserProgress (one call per game change).

## Direction contract

THESIS: The window owns one idea: the set you are playing, drawn as a mosaic of its achievements, always in the same place. It refuses the category default of a sidebar of settings pages with a status line nobody reads.

OWN-WORLD: Warm graphite, never blue: ground #161514, a deeper left pane #111010, panels #1d1c1a with #2d2b28 hairlines, text #eeebe6 and #b1aba2. Gold #e8b54a means an unlocked achievement and nothing else; locked cells are graphite tiles. Interaction is ink-light: primary buttons and switches in #eeebe6 on dark. Green, amber and red only for live state. Atkinson Hyperlegible Next for UI, Atkinson Hyperlegible Mono only inside the log viewer. Radii 6 to 8 px, no shadows, no gradients.

STORY: The player opens the window, sees the game, progress and whether Discord shows it, without reading a sentence. They flip a switch and watch the Discord preview change, fix a rejected key in place, or install an update, then close the window.

FIRST VIEWPORT: Left pane 300 px: game art, title, rich presence line, the 59-cell mosaic, count and playtime, and at the bottom the Discord status with its one action (Disconnect, Try now). Right: tabs Presence, Account, App, Logs; Presence opens with the switches beside a live Discord preview.

FORM: Badge mosaic, candidate 1 of the ordered list (impeccable's pick; the owner chose it over the assigned 5). seed:0d2973d65786978e

FINISH: "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
