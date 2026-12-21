# Implementation notes for 2.0

## What the boards assume that 1.5 doesn't do

- **"Last seen 13:04" with a dimmed mosaic** (`G-NotActive`, `G-KeyRejected`, `G-Logs`). The app must keep the last game (id, title, console, image, per-achievement state, time) after the presence is cleared. 1.5 drops it on "Not playing" and "Not actively playing". Persist it, so the left pane isn't empty after a restart either.
- **"Try now"** (`G-DiscordClosed`, `G-Logs`). 1.5's `_sleep()` waits out the full backoff. The worker needs a wake signal (for example a `tokio::sync::Notify`) that ends the wait and runs one cycle now.
- **Which achievements are unlocked** (the mosaic tiles). `API_GetGameInfoAndUserProgress` returns every achievement with `DateEarned` and `DateEarnedHardcore`. 1.5 already loads it on a game change when the playtime timer is on. In 2.0 load it once per game change always, and refresh the counts from the cheaper calls in between. Tile order is the set's display order. Hardcore mode lights tiles earned in hardcore; softcore lights both.
- **Status lines.** The left pane uses the strings the worker reports today ("Starting...", "Not playing", "Not actively playing", "Discord is not open", "Invalid Web API Key", "API error: network unavailable", "Stopped"), rendered with the design's wording: title plus one detail line ("Shown on Discord" / "Updates every 60 s"). Keep one source for these strings in Rust and send state, not prose, to the UI where possible.
- **Role badge.** The badge shows the user's actual role label ("Developer", "Junior Developer", "Code Reviewer", "Moderator") from `desktop/core/roles.py`. The developer box and badge only appear when the role is in `DEV_MODE_TIERS`. No badge while the key is rejected (role unknown).
- **Developing preview.** The Playing/Developing toggle in the preview switches between the normal and the developer activity, using the same builder as the real presence.
- **Title bar.** The boards draw a Windows title bar so they read as a window. The app uses native decorations; don't build a custom title bar.
- **Window size.** 920 x 600 is the minimum and the default. The left pane stays 300 px.

## Copy that changes with the Tauri updater

| Board | 1.5 wording on the board | 2.0 wording |
|---|---|---|
| `G-Updating` | "Then the SHA-256 checksum is checked and the app restarts." | "Then the signature is checked and the app restarts." |
| `G-UpdateFailed` | "The download didn't match its SHA-256 checksum, so nothing was installed." | Name the real reason in one sentence, for example "The download's signature didn't match, so nothing was installed." or "The download stopped.", then "You still have 1.5.0." |
| `G-App` (Start with Windows) | "Start with Windows" | macOS: "Open at login". Linux: "Start at login". |
| `G-Account` key note | "Your key is encrypted with your Windows account and never written to logs." | macOS: "Your key is stored in your Keychain and never written to logs." Linux: "Your key is stored in your keyring and never written to logs." |

## Config: schema 3

Keep the existing key names where they still mean the same thing, so the migration stays readable.

| Key | Type, default | Note |
|---|---|---|
| `username` | string, "" | |
| `apikey` | not in the file | Lives in the OS keyring (`keyring` crate) under service `org.denzi.cheevopresence`, account `retroachievements-api-key` (same names as the 1.5 macOS Keychain item). |
| `show_profile_button`, `show_gamepage_button`, `show_achievement_progress`, `show_total_playtime`, `show_console_name_in_title`, `strip_game_type_from_title`, `use_retroachievements_developer_titles`, `show_developer_sets_button` | bool, as in 1.5 | |
| `interval` | seconds, 45 to 120, default as in 1.5 | Stepper in the UI. |
| `clear_after` | one of 3, 5, 10, 30, 60 minutes or `never` | Replaces `timeout` (seconds). |
| `start_on_boot` | bool, false | Through `tauri-plugin-autostart`. The OS state wins if they disagree. |
| `theme` | `system`, `graphite`, `paper`, `moss`, `coal`, `ra`; default `graphite` | |
| `log_level` | `error`, `warning`, `info`, `debug`; default `info` | |
| `schema_version` | 3 | |

State that isn't a setting goes in a separate `state.json`: last game for "Last seen", last update check, last notified version, cached role.

## Migration from 1.5

- Config location of 1.5: Windows `%APPDATA%\CheevoPresence\`, macOS Application Support `CheevoPresence`, Linux `$XDG_CONFIG_HOME/CheevoPresence`. Read the old `config.json` (schema 1 or 2) on first start, write schema 3, keep a backup of the old file.
- `timeout` seconds to `clear_after`: 0 is `never`, otherwise the nearest option that isn't shorter (130 becomes 3 minutes, 3600 becomes 60).
- API key:
  - Windows: 1.5 stores base64 of a DPAPI blob (`CryptProtectData`, user scope, description "CheevoPresence", no entropy). Same user, so `CryptUnprotectData` from Rust (`windows` crate) can read it. Move it into the keyring, then remove it from the config.
  - macOS: 1.5 stores `keychain://org.denzi.cheevopresence/retroachievements-api-key` in the config and the secret in the Keychain. Read the item; the new app may need the user to allow access once, because the Keychain ties items to the app that created them.
  - Linux: 1.5 stores plain base64. Move it into the keyring.
  - If any step fails: keep the username, ask for the key once (Account tab with a short note), never crash.
- Autostart: remove the 1.5 autostart entry (Windows registry Run key or startup shortcut, macOS LaunchAgent, Linux .desktop file; see `desktop/platform/*.py`) when 2.0 takes over.

## Python to Rust module map

| 1.5 | 2.0 |
|---|---|
| `desktop/core/settings.py`, `desktop/runtime/storage.py`, `config.example.json` | `cheevo-core::config` (+ `migrate`) |
| `desktop/core/ra_client.py`, `api.py`, `ra_models.py` | `cheevo-core::ra` (`reqwest`, rustls, User-Agent `CheevoPresence/<version>`, V2 activity endpoint and `API_Get*` calls as today) |
| `desktop/core/roles.py` | `cheevo-core::roles` (including `DEBUG_FORCE_ROLE_PERMISSION`) |
| `desktop/runtime/presence_builder.py` | `cheevo-core::presence` (builds a sink-independent `Activity`) |
| `desktop/runtime/worker.py`, `backoff.py`, `state.py` | app runtime: worker task, backoff (max 60 s), wake for "Try now", state snapshots to the UI |
| `desktop/runtime/discord_gateway.py` | `cheevo-discord`: `PresenceSink` trait, `IpcSink`, later `SocialSdkSink` |
| `desktop/core/log_events.py`, `desktop/runtime/logging_setup.py`, `diagnostics.py` | `tracing` with the same `[AREA] event key=value` lines, the same areas, secret redaction, rotation at 2 MB, last 5 files |
| `desktop/runtime/update_service.py`, `desktop/core/update.py` | `tauri-plugin-updater` and a small update module (6 h check, notified version) |
| `desktop/platform/*`, `desktop/shell/*` (tray, menu bar, indicator, single-instance IPC, web settings) | Tauri: tray, `tauri-plugin-single-instance`, `tauri-plugin-autostart`, window, commands and events. These files go away. |
| `desktop/shell/web_assets/*` | new UI in `app/src` |
| `tests/test_*.py` (about 6,000 lines) | Rust unit tests for core and runtime; port the cases of `test_presence_builder.py`, `test_roles.py`, `test_settings.py`, `test_config_migration.py`, `test_ra_client.py`, `test_backoff.py`, `test_log_events.py` first |
