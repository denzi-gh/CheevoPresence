# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
RetroAchievements players on a Windows or macOS PC (Linux secondary) who also run the Discord desktop app. They set CheevoPresence up once, then it runs in the tray; day to day they only glance at the tray icon or open the tray menu to confirm it is live (confirmed by the owner). Secondary: RetroAchievements developers, who get extra options when their RA account has a developer role.

## Product Purpose
Mirrors the player's current RetroAchievements session to Discord Rich Presence: game, platform, rich-presence line, hardcore/softcore, achievement progress, playtime, and up to two link buttons. Success: setup takes a minute, then the user never has to think about it, and what Discord shows is always correct.

## Positioning
It reads the player's RetroAchievements account through the RA Web API instead of hooking an emulator, so it works with any RA-supported emulator and needs no emulator plugin. It can show RA developer activity ("Developing RetroAchievements", created-sets button) for developer accounts.

## Operating Context
Runs next to an emulator (often fullscreen) and the Discord desktop app on the same PC. Polls RA every 45 to 120 s; clears the presence after an inactivity timeout. The settings window is opened rarely: first run, changing what is shown, an update, or a problem.

## Capabilities and Constraints
- UI is plain HTML/CSS/TypeScript in the system webview of a Tauri 2 app (decided; the Python/pywebview app is replaced in stages). Standard web controls only.
- Tray stays a native OS menu (Tauri tray: Windows notification area, macOS menu bar, Linux AppIndicator). No custom tray popover window.
- Settings: username, Web API key (DPAPI on Windows, Keychain on macOS, Secret Service on Linux), presence toggles (achievement progress, total playtime as timer, console in title, strip game type tags, game page button, profile button), developer toggles (developer activity as title, created sets button), poll interval 45 to 120 s, inactivity timeout (0 = never, else 130 to 3600 s), start on boot.
- States the app really has: not running, connecting, connected and playing, "Not playing", "Not actively playing", "Discord is not open", "Invalid Web API Key", "API error: network unavailable / request timed out / HTTP n", update available, downloading, update failed.
- Updater: Tauri updater with signed GitHub Releases; checks at start and every 6 hours, one OS notification per version, install only on click.
- Discord output: Discord Social SDK without sign-in (SetApplicationId + UpdateRichPresence) on Windows, macOS and later Android; own IPC as fallback (Linux, builds without the SDK). Reading RetroAchievements stays on the Web API key.
- Logs with levels and areas (STARTUP, UPDATE, WORKER, RA, DISCORD, SETTINGS).
- UI language is English.

## Brand Commitments
- Name: CheevoPresence. Tagline in README: "Mirror your RetroAchievements Activity to Discord".
- App and tray icon: a pixel-art trophy (.github/assets/tray-*.png). Tray states recolor it: gold default, green active, gray inactive, red error; macOS uses a white template trophy with a green or red dot.
- The owner rejects two outcomes: looking like every other app (the generic AI default) and a retro/gaming costume that outweighs the function.

## Evidence on Hand
- Real Discord activity screenshots: .github/assets/discordactivity.png, discordquickinfo.png.
- Current settings window: .github/assets/cheevopresence-settings-window.png.
- No testimonials, user counts or reviews exist; none may be invented. Sample game data in mocks (Metroid Fusion, 31 of 59, user "Denzi") is synthetic.

## Product Principles
1. Set up once, then out of the way.
2. Every status shown is real state; nothing decorative claims to be live.
3. What Discord shows is the truth to preview, not an approximation.
4. Familiar desktop affordances: native menus, standard controls, OS conventions per platform.
5. Identity comes from the player's world, never as a costume over the task.
