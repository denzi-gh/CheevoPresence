# CheevoPresence redesign: "Mosaik"

Hand-off bundle for the 2.0 rewrite (Tauri 2, Rust core, Mosaik UI, Discord Social SDK). Everything here is a spec to build from. None of it is shipped code.

## What is in this folder

| Path | What it is |
|---|---|
| `DESIGN.md` | The design system: colours, type, layout, components, named rules, do's and don'ts. Start here. |
| `PRODUCT.md` | Who uses the app, what it does, product principles, what the owner rejects. |
| `design.json` | Machine-readable version of DESIGN.md (tokens, components, rules). |
| `surfaces/settings-window.md` | The brief for the settings window, the one surface this design covers. |
| `tokens/themes.json` | All five themes with the same 34 roles, plus a description of each role. Source of truth for colours. |
| `tokens/themes.css` | The same tokens as CSS custom properties: `[data-theme="graphite"]` and so on, plus `system`. |
| `tokens/themes_check.py` | Contrast check for every theme (`python3 themes_check.py`). Run it after changing a colour. |
| `boards/png/*.png` | Every board at 2x. These are the visual targets. |
| `boards/html/*.html` | The same boards as static HTML. Read them for exact sizes, spacing and copy. They are mockups: inline styles, no logic. Don't copy them into the app as they are. |
| `settings-review.md` | The 14 problems found in the 1.5 settings and how the redesign resolves each. |
| `update-notice.md` | How the app tells people about a new version (issue #80). |
| `discord-presence.md` | How 2.0 sends presence: Social SDK first, own IPC as fallback, and what has to be cleared with Discord first. |
| `implementation-notes.md` | What the boards assume that 1.5 doesn't do yet, copy changes for the Tauri updater, and the Python-to-Rust module map. |

The design canvas these boards come from is the claude.ai artifact "CheevoPresence Redesign, Runde 2" (private to the owner). Its first page, "Runde 2", holds discarded explorations (Spine, the first Mosaik in navy, a Windows-standard baseline). They are not in this bundle and must not be built.

## Boards

Window size on every app board: 920 x 600. Left pane 300 px, always "now". Right side: tabs Presence, Account, App, Logs.

### Mosaik in Graphite (default theme)

| Board | Shows |
|---|---|
| `G-Presence` | Presence tab: Activity and Buttons switches, live Discord preview with Playing/Developing toggle, Developer box with the violet role badge |
| `G-Account` | Account tab: username, Web API key, role badge next to "Your RA profile", Sign out, Save and reconnect |
| `G-App` | App tab: Start with Windows, Theme, check interval stepper, inactivity select, Updates box with an update available, project links. Update dot on the App tab |
| `G-Logs` | Logs tab while RA is unreachable: level filter, area select, Copy, Open folder, log well |
| `G-FirstRun` | First run: empty mosaic, Account tab with the connect form |
| `G-DiscordClosed` | Discord isn't running: amber status, Try now, preview replaced by an explanation |
| `G-NotActive` | Presence cleared after the inactivity timeout: stale mosaic, "Last seen 13:04" |
| `G-KeyRejected` | RA rejected the key: field error, red status, dot on the Account tab |
| `G-Updating` | Update downloading |
| `G-UpdateFailed` | Update failed: alert box, Try again, download link |
| `G-Tray` | Native tray menu (Windows) and menu bar menu (macOS) with the proposed wording, and the icon states |
| `G-LeftPane` | Left pane while starting, with no game running, and after Disconnect |

### Themes (same layout, same copy)

`T-{Paper,Moss,Coal,RA}-{Presence,App,Logs,KeyRejected}`: Paper (light, warm), Moss (dark, olive tint), Coal (neutral black, OLED), RA style (the colours of retroachievements.org). Graphite is the `G-*` set. "System" uses Paper or Graphite, following the OS.

### Update notice

| Board | Shows |
|---|---|
| `N-Windows` | Windows toast "CheevoPresence 1.6.0 is available" and the tray menu with "Update to 1.6.0…" |
| `N-Mac` | macOS banner and the menu bar menu with the same item |
| `N-PresenceDot` | Presence tab with the neutral update dot on App |
| `N-Available` | App tab, update available |
| `N-UpToDate` | App tab, up to date, last checked, Check now |

## Rules that are easy to break

- Gold means "achievement unlocked" and nothing else. Never use it for a button, a link, a focus ring or a highlight.
- Controls are ink: the text colour of the theme (light on dark, dark on Paper, blue in RA style). No accent colour.
- Green, amber and red only for real state coming from the worker. Nothing decorative may look live.
- Violet only for the user's RA role (badge and developer box).
- Blue only in the RA style theme.
- The Discord preview keeps Discord's own colours in every theme and shows the real strings the presence builder sends.
- Tray and menu bar stay native menus. No custom popover.
- Fonts are bundled (Atkinson Hyperlegible Next and Mono, OFL). The app loads nothing from the network for type.
