# Settings review of 1.5 and how 2.0 resolves it

Found while reviewing every setting of CheevoPresence 1.5.0 (`desktop/core/settings.py`, `config.example.json`, `desktop/shell/web_assets/*`, `desktop/shell/web_settings.py`).

| # | Problem in 1.5 | In 2.0 |
|---|---|---|
| 1 | `show_developer_sets_button` is missing from `config.example.json`. | The config schema is defined once in Rust (serde, with defaults). The example file is generated from it or checked against it in a test. |
| 2 | `dev_mode` is not a user value but sits among the user settings in the config. | Derived role state is not stored in the config. If it has to be cached, it goes in a separate state file. |
| 3 | The timeout input allows 0 to 129, the backend silently turns that into 130. The tooltip recommends 180, the default is 130. | "Clear the presence after" is a select with fixed values: 3, 5, 10, 30 minutes, 1 hour, Never. Migration maps old seconds to the nearest option that is not shorter (130 s becomes 3 minutes, 0 stays Never). |
| 4 | While connected, the Behaviour and RA Dev pages are locked, although the worker reads the presence switches live. Only interval, timeout and credentials depend on the session. | Presence switches apply on the next check without reconnecting ("Discord updates on the next check."). Only credential changes need "Save and reconnect". Interval and timeout apply on the next cycle. |
| 5 | "Start on boot" sits under Behaviour. | It is the first row under App > General ("Start with Windows" / "Open at login" on macOS). |
| 6 | The log level is not saved. | The level filter in Logs is a view filter. The level the app writes is a saved setting (default Info). |
| 7 | The "Exit App" button is very prominent; the README even warns about it. | Quit lives only in the tray and menu bar menus, last item. The window's close button hides the window. |
| 8 | The version line shows the newest version, not the installed one. | The Updates box always says the installed version and, separately, whether a newer one exists. |
| 9 | Fonts load from Google Fonts at runtime: a privacy problem in Germany and broken offline. | Fonts are bundled. No runtime requests except RetroAchievements, GitHub Releases (updates) and Discord. |
| 10 | The status text is cut off after 45 characters. | The status block in the left pane has two lines (title and detail) and wraps. |
| 11 | The window is fixed at 720 x 600 and can't be resized. | 920 x 600 is the design size and the minimum. The window may grow; the left pane stays 300 px, the right side takes the rest. |
| 12 | The link to the API key is only under About. | It sits under the key field ("On retroachievements.org under Settings, then Keys. Open RA settings") and in the first-run form. |
| 13 | The Status page mixes credentials and status. | Status lives in the left pane, credentials in the Account tab. |
| 14 | The tray item is called "Open RA Settings (Web)". | "Open RA settings in browser". |
