---
name: CheevoPresence
description: Warm graphite settings window where gold means an unlocked achievement and nothing else.
colors:
  graphite-deep: "#111010"
  graphite-ground: "#161514"
  graphite-panel: "#1d1c1a"
  graphite-raised: "#262422"
  graphite-hover: "#2f2c29"
  hairline: "#2d2b28"
  hairline-strong: "#3a3733"
  bone: "#eeebe6"
  ash: "#b1aba2"
  smoke: "#948e85"
  cheevo-gold: "#e8b54a"
  stale-gold: "#856c3a"
  locked-tile: "#24221f"
  locked-edge: "#322f2b"
  live-green: "#6fcf8a"
  retry-amber: "#f0a75a"
  error-coral: "#ff8f7f"
  error-ground: "#2c1916"
  error-edge: "#5e2b25"
  role-violet: "#c4a3f0"
  role-fill: "#2e2933"
  role-tint: "#292529"
  role-edge: "#68597a"
  role-line: "#423a49"
typography:
  headline:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "20px"
    fontWeight: 700
  title:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 700
    lineHeight: 1.2
  numeral:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 700
    fontFeature: '"tnum"'
  label:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13.5px"
    fontWeight: 600
  input:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13.5px"
    fontWeight: 400
  section:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 700
  button:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 600
  body:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
  support:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12.5px"
    fontWeight: 400
    lineHeight: 1.4
  caption:
    fontFamily: "Atkinson Hyperlegible Next, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
  log:
    fontFamily: "Atkinson Hyperlegible Mono, Consolas, ui-monospace, monospace"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.55
rounded:
  tile: "4px"
  control: "6px"
  panel: "8px"
  pill: "999px"
spacing:
  cell-gap: "4px"
  label-gap: "6px"
  inline-gap: "8px"
  row-y: "11px"
  control-gap: "12px"
  row-x: "14px"
  section-gap: "16px"
  pane: "20px"
  gutter: "24px"
components:
  button-primary:
    backgroundColor: "{colors.bone}"
    textColor: "{colors.graphite-ground}"
    typography: "{typography.button}"
    rounded: "{rounded.control}"
    padding: "0 14px"
    height: "32px"
  button-primary-hover:
    backgroundColor: "#ffffff"
  button-secondary:
    backgroundColor: "{colors.graphite-raised}"
    textColor: "{colors.bone}"
    typography: "{typography.button}"
    rounded: "{rounded.control}"
    padding: "0 14px"
    height: "32px"
  button-secondary-hover:
    backgroundColor: "{colors.graphite-hover}"
  button-danger:
    backgroundColor: "transparent"
    textColor: "{colors.error-coral}"
    typography: "{typography.button}"
    rounded: "{rounded.control}"
    padding: "0 14px"
    height: "32px"
  button-danger-hover:
    backgroundColor: "{colors.graphite-hover}"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.bone}"
    rounded: "{rounded.tile}"
    padding: "0 10px"
    height: "28px"
  button-ghost-hover:
    backgroundColor: "{colors.graphite-hover}"
  switch-on:
    backgroundColor: "{colors.bone}"
    rounded: "{rounded.pill}"
    width: "36px"
    height: "20px"
  switch-off:
    backgroundColor: "transparent"
    rounded: "{rounded.pill}"
    width: "36px"
    height: "20px"
  text-field:
    backgroundColor: "{colors.graphite-deep}"
    textColor: "{colors.bone}"
    typography: "{typography.input}"
    rounded: "{rounded.control}"
    padding: "0 4px 0 10px"
    height: "36px"
  select:
    backgroundColor: "{colors.graphite-raised}"
    textColor: "{colors.bone}"
    typography: "{typography.input}"
    rounded: "{rounded.control}"
    padding: "0 8px"
    height: "32px"
  panel:
    backgroundColor: "{colors.graphite-panel}"
    rounded: "{rounded.panel}"
  settings-row:
    textColor: "{colors.bone}"
    typography: "{typography.label}"
    padding: "11px 14px"
  tab:
    textColor: "{colors.ash}"
    padding: "0 2px"
    height: "44px"
  tab-active:
    textColor: "{colors.bone}"
  segment:
    backgroundColor: "transparent"
    textColor: "{colors.ash}"
    rounded: "{rounded.tile}"
    padding: "0 10px"
    height: "24px"
  segment-active:
    backgroundColor: "{colors.bone}"
    textColor: "{colors.graphite-ground}"
  mosaic-cell-unlocked:
    backgroundColor: "{colors.cheevo-gold}"
    rounded: "{rounded.tile}"
  mosaic-cell-locked:
    backgroundColor: "{colors.locked-tile}"
    rounded: "{rounded.tile}"
  mosaic-cell-stale:
    backgroundColor: "{colors.stale-gold}"
    rounded: "{rounded.tile}"
  now-pane:
    backgroundColor: "{colors.graphite-deep}"
    padding: "20px"
    width: "300px"
  alert-error:
    backgroundColor: "{colors.error-ground}"
    textColor: "{colors.bone}"
    typography: "{typography.body}"
    rounded: "{rounded.panel}"
    padding: "12px 14px"
  log-viewer:
    backgroundColor: "{colors.graphite-deep}"
    textColor: "{colors.bone}"
    typography: "{typography.log}"
    rounded: "{rounded.panel}"
    padding: "12px 14px"
---

# Design System: CheevoPresence

## Overview

**Creative North Star: "The Lit Mosaic"**

The window is built around one object: the set the player is in, drawn as a grid of square tiles where every unlocked achievement is lit gold and every locked one stays a graphite tile. That mosaic sits in the same place on every tab, in a fixed left pane, beside the game, the count, the playtime and the one live status line. Everything else (settings rows, the account form, the updater, the log) is quiet warm graphite, so the only warm light in the window is progress the player actually earned.

The ground is warm graphite, never blue: near-blacks that lean toward brown, separated by hairlines instead of shadows. Interaction is drawn in light, not colour: primary buttons, switches, the active tab and focus are bone on graphite. Colour is spent on meaning only: gold for unlocked achievements; green, amber and coral for real state; violet for the user's RA role. One family, Atkinson Hyperlegible Next, carries the whole interface at small, tightly stepped sizes; its mono sibling appears only where the content is a log.

Rejected on the owner's word: navy or blue tints anywhere in the shell ("a nice dark theme, not this blue"), looking like every other app, and a retro or gaming costume that outweighs the function. Rejected by the chosen direction: a sidebar of settings pages with a status line nobody reads.

**Key Characteristics:**
- A fixed 300 px "now" pane on the left and four tabs with icons on the right, in a fixed 920 × 600 window.
- The achievement mosaic is the signature: 8 columns of square tiles, gold only when unlocked.
- Warm graphite neutrals in five tonal steps, 1 px hairlines, no shadows, no gradients.
- Ink-light controls: bone fills carrying graphite text.
- Status colour only when bound to real state, worded with the worker's own strings.
- Atkinson Hyperlegible Next throughout; Atkinson Hyperlegible Mono only in the log viewer.

## Colors

Warm graphite neutrals carrying a single earned gold, with three status hues held back for real state.

### Primary
- **Bone** (#eeebe6): primary text and the ink of every control: primary button fill, switch track when on, active tab underline, pressed segment, focus outline, download bar fill. 15.3:1 on the ground.
- **Ash** (#b1aba2): secondary text: row sub lines, helper text, section headings, inactive tabs, platform and playtime. At least 7.4:1 on Graphite Deep, Ground and Panel.
- **Smoke** (#948e85): the quietest readable ink: placeholders, the off switch's border and knob, log timestamps. At least 5.2:1 on Graphite Deep, Ground and Panel; it never sits on Raised or Hover.

### Secondary
- **Cheevo Gold** (#e8b54a): an unlocked achievement. Fills unlocked mosaic tiles and the unlocked count numeral.
- **Stale Gold** (#856c3a): an unlocked achievement in data that is no longer live. Replaces Cheevo Gold in the mosaic while the status is stale. Stale tiles measure 3.2:1 against locked tiles, above the 3:1 floor for non-text contrast; the count in text and the mosaic's accessible label carry the number as well.
- **Locked Tile** (#24221f) with **Locked Edge** (#322f2b): a locked achievement, a graphite tile with a 1 px edge.

### Tertiary
- **Live Green** (#6fcf8a): the "Shown on Discord" status only.
- **Retry Amber** (#f0a75a): conditions the app retries on its own: "Discord is not open", "Can't reach RetroAchievements", WARNING log lines, and the preview message while Discord is closed.
- **Error Coral** (#ff8f7f): conditions the user must fix: the invalid key (status, field border, helper text, tab attention dot), the failed update, ERROR log lines. Also the text of the one destructive button, Sign out.
- **Error Ground** (#2c1916) and **Error Edge** (#5e2b25): fill and border of the update-failed alert.

### Role
- **Role Violet** (#c4a3f0): the user's RetroAchievements role, read from the account (Developer, Junior Developer, Code Reviewer, Moderator and the other RA roles). Text and icon of the role badge.
- **Role Fill** (#2e2933) and **Role Edge** (#68597a): fill and 1 px border of the role badge. Role Edge is also the border of the developer box.
- **Role Tint** (#292529) and **Role Line** (#423a49): fill and row divider of the developer box.

### Neutral
- **Graphite Deep** (#111010): the now pane, input wells, the log viewer.
- **Graphite Ground** (#161514): the window ground, and the text colour on bone controls.
- **Graphite Panel** (#1d1c1a): panels holding settings rows and forms.
- **Graphite Raised** (#262422): secondary buttons and selects.
- **Graphite Hover** (#2f2c29): hover fill for secondary, danger, ghost and stepper buttons.
- **Hairline** (#2d2b28): panel borders, row dividers, the now pane's right edge, the tab bar baseline, the rule above the status block.
- **Hairline Strong** (#3a3733): control borders (buttons, selects, stepper, segmented groups) and the dashed outlines of absence.

### Foreign surfaces (not system colours)
- The Discord preview card keeps Discord's own colours and type (card #2b2d31, text #f2f3f5 and #dbdee1, buttons #4e5058, timer green #2fb565, gg sans) and the exact strings presence_builder.py sends, emoji included. It shows what Discord shows; its values never enter the shell.
- Tray and menu-bar menus and the window caption bar are drawn by the OS in the OS's colours, the macOS blue menu highlight included. The boards draw them for context only.
- The pixel trophy app icon is a raster brand asset with its own state colours (gold, green, grey, red; a white template with a dot on macOS). Its gold is not Cheevo Gold.
- Game art on the boards is a placeholder for the RetroAchievements game icon.

### Named Rules
**The Gold Means Unlocked Rule.** Cheevo Gold (#e8b54a) marks an unlocked achievement and nothing else: mosaic tiles and the unlocked count. Never a button, link, tab, focus ring, selection, highlight or ornament. Audit test: every gold pixel in the shell counts an achievement.

**The Ink-Light Rule.** Controls are lit, not coloured: a primary or "on" control is Bone (#eeebe6) carrying Graphite Ground (#161514); a secondary control is Graphite Raised (#262422) with a Hairline Strong (#3a3733) edge.

**The Status Is State Rule.** Green, amber and coral appear only when bound to real state, worded with the worker's own status strings. The single exception is the coral text of the destructive Sign out button, which never gets a coral fill.

**The No Navy Rule.** No shell neutral leans blue. In Graphite, Paper and Coal red is at least green and green at least blue in each hex; in Moss green leads and blue never exceeds red. OS-drawn menus and the Discord card sit outside the shell. RA style is the one exception the owner asked for: its neutrals are pure greys, and blue is only text and control colour, never a surface.

**The Role Violet Rule.** Violet marks the user's RetroAchievements role and nothing else: the role badge beside Your RA profile in Account, and the Developer section in Presence (its heading is the role badge, its panel takes Role Tint, Role Edge and Role Line). Never a button, link, status or ornament. It is the one hue no other meaning uses, so a role never reads as "live", "unlocked" or "needs attention".

**The Stale Gold Rule.** When the game shown is last-known rather than live (RetroAchievements unreachable, not actively playing, key rejected), unlocked tiles drop to Stale Gold (#856c3a), the count numeral drops to Ash, and the rich-presence line becomes "Last seen HH:MM". Nothing that is not live looks live.

### Themes
Five themes fill the same roles; layout, type, copy and every rule above stay the same. A theme swaps colours only. The picker sits in App > General > Theme with System, Graphite, Paper, Moss, Coal and RA style; System follows the OS: Paper when it is light, Graphite when it is dark. Each theme sets `color-scheme` so native selects and scrollbars match.

| Theme | Scheme | Ground / Now / Panel | Hairlines | Text / Ash | Gold | Stale on locked | Live / Amber / Coral |
|---|---|---|---|---|---|---|---|
| Graphite | dark | #161514 / #111010 / #1d1c1a | #2d2b28 / #3a3733 | #eeebe6 / #b1aba2 | #e8b54a | #856c3a on #24221f | #6fcf8a / #f0a75a / #ff8f7f |
| Paper | light | #f8f6f1 / #efebe3 / #ffffff | #e2ddd3 / #cdc6b9 | #1d1b17 / #57524a | #a87300 tiles, #8a5c00 count | #857a66 on #e4dfd5 | #1e7a3d / #9a5200 / #b42318 |
| Moss | dark | #121811 / #0c110b / #182218 | #263225 / #344333 | #ebf0e6 / #aab7a2 | #e8b54a | #857038 on #1c271b | #86d69a / #f0a75a / #ff8f7f |
| Coal | dark | #0b0b0b / #000000 / #131313 | #232323 / #333333 | #f5f5f5 / #ababab | #f2bb44 | #836a36 on #1a1a1a | #74d68f / #f5ac5e / #ff8f7f |
| RA style | dark | #1a1a1a / #161616 / #232323 | #303030 / #5a5a5a | #2c97fa / #9a9a9a | #cc9900 | #977400 on #2a2a2a | #4ade80 / #fb923c / #f87171 |

Every theme passes the same checks: text and status text at least 4.5:1 on the ground, the now pane and panels; lit tiles, stale tiles and switches at least 3:1 against their neighbours. Paper is the one theme that splits gold: a darker ochre for tiles (3.1:1 on locked tiles) and a deeper one for the count (4.5:1 or more), because light gold disappears on a light ground. Its stale tiles are a desaturated taupe, since a lighter gold would sink into the locked tiles. Primary controls flip with the scheme: dark ink on light in Paper, light ink on dark elsewhere, RA blue in RA style. The Discord preview, game art, the pixel trophy and native menus are the same in every theme.

RA style takes RetroAchievements' classic dark scheme from the RAWeb source (`resources/css/theme.css`, `progress.css`): grey boxes #1a1a1a, #232323 and #2a2a2a, divider #5a5a5a, text and headings #2c97fa, gold #cc9900, which RA uses for hardcore. It is the only theme with a `head` role: h2 headings take the text blue instead of Ash. On retroachievements.org links and buttons are gold too; here they stay blue, so gold still means only "unlocked". The type stays Atkinson Hyperlegible Next, not RA's Verdana. Status colours are Tailwind's green-400, orange-400 and red-400, the palette RAWeb builds on.

Role Violet per theme: Graphite #c4a3f0, Paper #6b44c0, Moss #c4a3f0, Coal #c9a8f4, RA #d08ad0. RA style takes the hue of RA's mastered purple (#660066), lifted for contrast. Fill, tint, edge and line are mixed from the theme's ground and panel, so the role badge passes 4.5:1 and text in the developer box passes 4.5:1 in every theme.

## Typography

**UI Font:** Atkinson Hyperlegible Next (fallback Segoe UI Variable Text, Segoe UI, system-ui, sans-serif) in weights 400, 500, 600 and 700. A legibility face with distinct letterforms that holds up at 12 to 13.5 px, where nearly all of this interface lives.

**Mono Font:** Atkinson Hyperlegible Mono (fallback Consolas, ui-monospace, monospace) in weight 400, for log lines only.

Both families are OFL. The canvas preview loads them from the Google Fonts CDN; the app bundles both locally and loads nothing from the network for type.

The scale is compressed (12 to 20 px) because the window is small and dense; hierarchy comes from weight (400, 500, 600, 700) and from Bone against Ash more than from size. No letter-spacing, no uppercase, sentence case everywhere. Counts, playtime, timers and the interval value use tabular numerals.

### Hierarchy
- **Headline** (700, 20px): the first-run heading, "Connect your RetroAchievements account".
- **Title** (700, 18px, line-height 1.2): the game title in the now pane (the window's h1) and the empty-state titles there.
- **Numeral** (700, 16px, tabular): the unlocked count under the mosaic, gold when live, Ash when stale.
- **Label** (600, 13.5px): settings-row titles. The same size carries tabs (500 inactive, 700 active), status titles (700, in the status colour) and the download line.
- **Input** (400, 13.5px): values in text fields and selects; the stepper value is 700 and tabular.
- **Section** (700, 13px): group headings ("Activity", "General", "Updates") in Ash; field labels in Bone.
- **Button** (600, 13px): every button label.
- **Body** (400, 13px, line-height 1.5): sentences: preview messages and alert text; the rich-presence line at line-height 1.45; the first-run intro at 13.5px.
- **Support** (400, 12.5px, line-height 1.4): row sub lines, helper text, platform, playtime, status sub lines; links at 600.
- **Caption** (400, 12px): footnotes under the preview and the log; segmented labels at 700.
- **Log** (Mono 400, 12px, line-height 1.55): log lines.

### Named Rules
**The One Family Rule.** One family carries the whole window. Atkinson Hyperlegible Mono is reserved for the log viewer, where the content is log data; it is never a "technical" costume for numbers or labels.

## Layout

A fixed 920 × 600 px window in a system webview, under the OS caption bar (32 px on the boards). There are no breakpoints; every tab is composed for this one size.

- **Now pane:** 300 px fixed, 20px padding, 14px between blocks, Graphite Deep with a Hairline right edge. Order: game header (56 px art, 12px gap, title and platform), rich-presence line, mosaic, count and playtime row, then the status block pinned to the bottom (pushed down with auto margin, 14px above a Hairline rule).
- **Right column:** a 44 px tab bar (tabs 24px apart, 24px side padding, Hairline baseline), then the tab panel with 20px top and bottom and 24px side padding, 16px between groups.
- **Presence:** two columns, a flexible settings column and a 260 px preview column, 18px apart.
- **Account:** fields in a two-column grid (14px gap) inside a panel with 16px padding, and a footer row (12px 16px padding, Hairline top) holding the profile link and the actions. First run stacks the same fields in one column under the headline.
- **App:** single column of groups, then a wrapping line of footer links.
- **Logs:** a toolbar, the log viewer taking the remaining height, a one-line footnote.
- **Groups and rows:** a 30 px section heading row 6px above its panel; rows padded 11px by 14px with 14px between text and control.

Spacing rhythm: 4, 6, 8, 11, 12, 14, 16, 20, 24 px (the spacing tokens). Tight inside a group, 16px between groups.

**The Fixed Now Rule.** The left pane is the same on every tab: game, mosaic, count and playtime, and one status with at most one action. Tabs change the right side only.

## Elevation & Depth

Flat. No shadows and no gradients anywhere in the shell; depth is tonal, plus 1 px hairlines. Five steps from deep to raised: Graphite Deep (#111010) for wells and the now pane, Graphite Ground (#161514) for the window, Graphite Panel (#1d1c1a) for panels, Graphite Raised (#262422) for secondary controls, Graphite Hover (#2f2c29) under the pointer.

**Shadow Vocabulary:** none. The only shadows on the boards belong to the OS-drawn tray and menu-bar menus.

**The Sink and Rise Rule.** What you read sinks and what you press rises: text fields, the log viewer and the now pane sit darker than the ground; buttons and selects sit one step lighter than the panel.

**The Flat Graphite Rule.** No box-shadow, no gradient, no blur in the shell. A new layer is a tonal step and a hairline, never a shadow.

## Shapes

Small radii by role: Tile (4px) for mosaic cells, segment pills and the ghost Show button; Control (6px) for buttons, text fields, selects, the stepper and segmented groups; Panel (8px) for panels, alerts, the log viewer, preview boxes, game art and the Discord card; Pill (999px) for switch tracks, with circular knobs and status dots. The download bar is 4 px tall with 2 px rounded ends.

Borders are 1 px: Hairline for structure, Hairline Strong for controls, Error Coral for an invalid field. The active tab is the one 2 px line, a Bone underline.

Icons are inline SVG line icons on a 24 px grid, 1.8 stroke, round caps and joins, drawn at 12 to 14 px inside content (external link, minus, plus) and at 16 px in the tab bar. They take the colour of the text next to them (currentColor) and are hidden from assistive tech, because the label always carries the name. The app icon is the pixel trophy raster, rendered pixelated.

**The Dashed Absence Rule.** A 1 px dashed Hairline Strong (#3a3733) outline means "nothing here yet": the empty mosaic, the empty game-art well, and the preview box while Discord shows nothing. Never ornament, never around something that has content.

## Components

### Buttons
Quiet and compact; lit when primary. 32 px tall, 0 14px padding, Control radius, Button type, never wrapping.
- **Primary:** Bone fill and border, Graphite Ground text; hover goes to pure white (#ffffff). Reserved for the action that commits: Save and reconnect, Install update, Connect.
- **Secondary:** Graphite Raised fill, Hairline Strong border, Bone text; hover Graphite Hover. Disconnect, Try now, Try again, Copy, Open folder.
- **Danger:** transparent with a Hairline Strong border and Error Coral text; hover Graphite Hover. Sign out only.
- **Ghost:** 28 px, 0 10px, Tile radius, transparent, Bone at 12.5px/600; hover Graphite Hover. The Show toggle inside the key field.
- **Stepper:** a 32 px Control-radius group with a Hairline Strong edge: two 32 × 30 transparent icon buttons (minus, plus at 14 px) around a 44 px tabular value.
- **Focus:** a 2px solid Bone outline at 2px offset on every button, link, text field and select (:focus-visible). The build defines no separate pressed or disabled style.

### Switch
A 36 × 20 Pill with 3 px inner padding and a 12 px knob. On: Bone track, Graphite Ground knob at the right. Off: transparent track, 1 px Smoke border, Smoke knob at the left. Each is role="switch" with aria-checked, named by its row title. On Presence, flipping one updates the Discord preview at once.

### Panels, section headings and settings rows
Settings live in Graphite Panel panels with a Hairline border and Panel radius, under a Section heading in Ash (a 30 px row, with optional Support text, links or a segmented control at the right; the Updates heading carries the project links Source code, Report a problem, Support on Ko-fi and GPL-3.0). Rows: a Label title in Bone, an optional Support sub line in Ash 2px below, the control at the right; a Hairline divider between rows, none above the first.

### Role badge and developer box
The role badge is a Pill 24 px high: a 14 px code icon and the RA role label (12.5px/700) in Role Violet on Role Fill with a Role Edge border. It appears in Account, beside Your RA profile, once the key is accepted (no badge while the key is rejected), and as the heading of the Developer section in Presence, with "From your RA account" in Ash at the right. The Developer section exists only when the role unlocks developer settings (Junior Developer, Developer, Code Reviewer, Moderator); its panel is a Settings Panel with Role Tint fill, Role Edge border and Role Line dividers. There is no separate "This computer" section: the key storage fact is one Support line under the Account panel, "Your key is encrypted with your Windows account and never written to logs."

### Text fields
A Section label in Bone, 6px above a 36 px well: Graphite Deep fill, Hairline Strong border, Control radius, 0 4px 0 10px padding, Input type in Bone, Smoke placeholder, an optional trailing ghost button. Helper text in Support and Ash with an inline link. Error: border and helper turn Error Coral, the input carries aria-invalid, the helper is linked with aria-describedby, and the tab shows the attention dot.

### Select
Native select, 32 px tall, at least 132 px wide, Graphite Raised fill, Hairline Strong border, Control radius, 0 8px padding, Input type. Used for Clear the presence after and for Theme (App > General).

### Tabs
Tabs Presence, Account, App, Logs, each with a 16 px line icon 8px before the label: cast (a screen with signal waves) for Presence, user for Account, sliders for App, terminal for Logs. 13.5px, Ash at 500; the active tab Bone at 700 with a 2 px Bone underline and its icon at a 2.0 stroke; hover turns text and icon Bone. Every tab keeps its text label; icons never stand alone. A 7 px Error Coral dot after the label, labelled "needs attention", marks a tab whose content needs the user. A 7 px Bone dot (the theme's ink) on App, labelled "update available", stays while a newer version is not installed, also after a failed install; it is not coral because nothing is broken.

### Segmented control
A group with 2px padding, Hairline Strong border and Control radius around 24 px pills (0 10px, Tile radius, 12px at 700). Pressed: Bone fill, Graphite Ground text. Unpressed: transparent, Ash. Uses aria-pressed. Serves the Playing / Developing preview switch and the log level filter.

### Links
Bone, 12.5px at 600, with a 12 px external icon 4px after the label when the link leaves the app; underline on hover at 2px offset.

### Achievement Mosaic (signature)
One tile per achievement in the set: 8 columns, 4px gaps, square cells, Tile radius. Each tile shows the achievement's RetroAchievements badge. Unlocked: the badge in color inside a 2 px Cheevo Gold edge that gets thinner in large sets. Locked: the grey locked badge, dimmed, on a Locked Tile with a 1 px Locked Edge. Stale: unlocked badges desaturated and dimmed inside a Stale Gold edge. Until a badge has loaded, or if it is missing, the tile stays plain gold, Stale Gold or graphite. No game: 56 dashed Hairline Strong cells. The grid is a single role="img" labelled like "31 of 59 achievements unlocked". Under it, the count row: the Numeral, then "of 59 in hardcore" in Support and Ash, and the playtime at the right, all tabular. No hover, no animation. Which tiles are lit depends on per-achievement data, still an open decision; the boards use synthetic data.

### Now pane and status block
The status block is role="status": an 8 px dot and a 13.5px/700 title in the status colour, a Support sub line, and at most one action (secondary; primary only for Connect after a Disconnect). Titles reuse the worker's strings: Shown on Discord (Live Green, Disconnect); Starting… and Not playing (Ash, Disconnect); Stopped (Ash, Connect); Discord is not open and Can't reach RetroAchievements (Retry Amber, Try now); Not actively playing and Not connected (Ash, no action); Invalid Web API key (Error Coral, no action). With no game known, the header becomes a 56 px dashed well holding the trophy icon, a Title line ("No game yet", "Looking for your game", "No game running", "Presence is off") and one Support paragraph.

### Discord preview (foreign surface)
Discord's activity card in Discord's own colours and type: 12px padding, Panel radius, 64 px art, title, details, timer and state lines, up to two 32 px buttons, bound live to the switches and to the Playing / Developing segment. A Caption line under it: "Discord updates on the next check." While Discord shows nothing, a 230 px dashed preview box takes its place: a 14px/700 line in the status colour, a Body message in Ash, an optional link.

### Update box
Up to date: one settings row, "CheevoPresence 1.5.0 is up to date", Support line "Last checked 13:04. Checks again every 6 hours.", and a secondary Check now. Available: one settings row, "Version 1.6.0 is available" with a release-notes link and a primary Install update. Downloading: a panel with a Label line, a 4 px bar (Locked Tile track, Bone fill) that fills with the updater's download progress (it sweeps indeterminately only while the size is unknown), and a Support line about the signature check and restart. Failed: a role="alert" box with Error Ground fill, Error Edge border, Panel radius and 12px 14px padding; an Error Coral lead at 700 ("Update failed."), Body text in Bone, a secondary Try again, and a fallback link.

### Log viewer
A role="log" well: Graphite Deep, Hairline border, Panel radius, 12px 14px padding, Log type. Four columns (64, 64 and 68 px, then the rest; 8px gaps): time in Smoke; level in Ash (INFO), Retry Amber (WARNING) or Error Coral (ERROR); area in Ash; event in Bone with its fields in Ash. Above it a toolbar: level segmented control, area select, Copy and Open folder. Below it a Caption footnote in Ash.

### Tray and menu bar (native)
Native OS menus (Windows notification area, macOS menu bar, Linux AppIndicator), never restyled. The tray icon is the pixel trophy in its state colours; it gets no update badge, because its colours already mean connection state.

Update notice: the app checks at start and then every 6 hours. A new version triggers one system notification per version (tauri-plugin-notification: Windows toast, macOS UNUserNotificationCenter, Linux libnotify), titled "CheevoPresence 1.6.0 is available" with "You have 1.5.0. Click to update." Clicking it opens the App tab; nothing installs from the notification. Until the update is installed the menu shows "Update to 1.6.0…" right below the version line, and App carries the update dot. No window pops up on start, and a dismissed notification does not come back for that version. Users silence it in the OS notification settings.

## Do's and Don'ts

### Do:
- **Do** keep Cheevo Gold (#e8b54a) for unlocked achievement tiles and the unlocked count only.
- **Do** draw primary and "on" controls in Bone (#eeebe6) carrying Graphite Ground (#161514), and secondary controls in Graphite Raised (#262422) with a Hairline Strong (#3a3733) edge.
- **Do** colour a status only when it is bound to real state, use the worker's own status string, and put at most one action under it.
- **Do** switch to Stale Gold (#856c3a), an Ash count and "Last seen HH:MM" whenever the game shown is last-known rather than live.
- **Do** keep the Discord preview in Discord's own colours and the exact text presence_builder.py sends.
- **Do** bundle Atkinson Hyperlegible Next (400, 500, 600, 700) and Atkinson Hyperlegible Mono (400) with the app; the Google Fonts link is for the canvas preview only.
- **Do** mark absence with a 1 px dashed Hairline Strong (#3a3733) outline.
- **Do** give every button, link, text field and select a 2px solid Bone (#eeebe6) focus outline at 2px offset.
- **Do** gate motion on prefers-reduced-motion; the indeterminate download bar falls back to a still, full-width bar at 40% opacity.

### Don't:
- **Don't** tint any shell surface or text toward navy or blue ("a nice dark theme, not this blue"). RA style's blue text is the one exception, at the owner's request.
- **Don't** use gold for buttons, links, tabs, focus, selection or highlights.
- **Don't** add shadows, gradients or blur to the shell.
- **Don't** use Atkinson Hyperlegible Mono outside the log viewer.
- **Don't** dress the window in a retro or gaming costume; the pixel trophy is the app icon, not a theme.
- **Don't** show progress, numbers or live signals the app does not actually have.
- **Don't** restyle the native tray or menu-bar menus.
- **Don't** let a theme change layout, type, copy or what gold means; a theme swaps colours only.
- **Don't** fill a button with a status colour; the coral text of Sign out is the only status hue on a button.
