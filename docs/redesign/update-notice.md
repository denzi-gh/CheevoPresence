# Update notice (issue #80)

## Why people miss updates

1.5 asks GitHub for a new version once, at start. People who start the app with Windows and leave it in the tray don't restart it for weeks. And the result only shows in the settings window, which hardly anyone opens after setup.

## Behaviour

1. Check at start, then every 6 hours. That is 4 requests a day, far below GitHub's unauthenticated limit of 60 an hour.
2. One system notification per new version. Dismissing it means no more notifications for that version. No window pops up on start, nothing repeats. Store the last notified version.
3. While an update is pending: a menu item "Update to 1.6.0…" in the tray and menu bar menus, right below the version line, and a neutral dot on the App tab (ink colour, not red: it is not an error, `aria-label="update available"`). The tray icon gets no badge, because its colours already mean connection state.
4. Clicking the notification or the menu item opens the window on the App tab with the Updates box. Installing only happens there, after a click on "Install update". Never silently in the background.
5. App > Updates also shows the up-to-date state: "CheevoPresence 1.5.0 is up to date", "Last checked 13:04. Checks again every 6 hours.", and a "Check now" button.
6. Turning it off: through the notification settings of Windows or macOS. No extra switch in the app.

## Copy

- Notification title: "CheevoPresence 1.6.0 is available"
- Notification body: "You have 1.5.0. Click to update."
- Menu item: "Update to 1.6.0…"
- Box, available: "Version 1.6.0 is available", "You have 1.5.0. Release notes", button "Install update"
- Box, downloading: "Downloading 1.6.0…", "Then the signature is checked and the app restarts."
- Box, failed: "Update failed." followed by the reason in one sentence, "You still have 1.5.0.", button "Try again", link "Download 1.6.0 from GitHub"
- Box, current: "CheevoPresence 1.5.0 is up to date", "Last checked 13:04. Checks again every 6 hours.", button "Check now"

## In 2.0 (Tauri)

- Check and install with `tauri-plugin-updater` against a signed `latest.json` in GitHub Releases. Download progress comes from the plugin's progress events.
- Notification with `tauri-plugin-notification`. A click on a desktop notification is not reported back the same way on every OS: verify it on Windows and macOS. If a click can't be caught, the notification still points people to the tray item and the App tab dot.
- Boards: `N-Windows`, `N-Mac`, `N-PresenceDot`, `N-Available`, `N-UpToDate`, `G-App`, `G-Updating`, `G-UpdateFailed`.

## Optional: in 1.5.x before 2.0

The same behaviour works in the Python app, so current users get it before the rewrite ships:
- Windows: `pystray.Icon.notify()` shows a normal Windows 10/11 notification. The click arrives at the tray window as `NIN_BALLOONUSERCLICK`; the app already subclasses that window procedure in `desktop/platform/windows.py` (`WindowsDoubleClickIcon._on_notify`).
- macOS: `UNUserNotificationCenter` through pyobjc. Needs the .app bundle and asks for permission once.
- Linux: `notify-send`, which the app already uses for "already running".
- Code that changes: `desktop/runtime/update_service.py` (periodic check, notified version), `desktop/runtime/controller.py:79` (today a single `start_update_check()`), the tray and menu bar files under `desktop/shell/`, and the settings web assets for the up-to-date state and the tab dot.
