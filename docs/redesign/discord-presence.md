# How 2.0 sends presence to Discord

Two separate paths:

- **Reading RetroAchievements stays on the Web API key.** RA has no OAuth. Username and Web API key are the only way to get the current game, on every platform.
- **Sending to Discord uses the Discord Social SDK without sign-in** on Windows and macOS, later Android. The app's own IPC client stays as the fallback.

```
RetroAchievements API --(Web API key)--> worker (Rust, all platforms)
                                            | builds one Activity
                                            v
                                     PresenceSink (trait)
              +-----------------------------+-----------------------------+
   SocialSdkSink, no sign-in                                     IpcSink
   Windows, macOS, Android                       Linux, source builds, SDK not available
```

Nobody needs a Discord login. A "Connect with Discord" flow would only matter for iOS, which is out of scope.

## Social SDK facts (from Discord's docs, December 2026)

- **Rich Presence without authentication** works over RPC with the running Discord client: `Client::SetApplicationId(APP_ID)`, build an `Activity`, call `Client::UpdateRichPresence(activity, callback)`. No `Client::Connect`, no OAuth. Callbacks only fire while the app calls `discordpp::RunCallbacks()` regularly.
- **Platforms:** desktop needs the Discord desktop client running. Android works since Social SDK 1.10 if the Discord app is installed and signed in. iOS needs account linking (OAuth), so no. Linux is marked "Experimental".
- **Fields that map 1:1 to today's presence builder** (`desktop/runtime/presence_builder.py`): type Playing, `SetName` (overrides the top line, more characters allowed than the registered app name), details, state, start timestamp (count up), large and small image with tooltip text, up to two buttons (`AddButton`), party id and size. External image URLs are allowed, so `https://media.retroachievements.org/...` keeps working. `SetDetailsUrl`, `SetStateUrl` and `SetLargeUrl` make fields clickable. `SetStatusDisplayType` picks whether the member list shows the name, state or details.
- Buttons are only visible to other users, never on your own profile. Test them with a second account.
- **Language:** the standalone SDK is C++ and needs C++20. There is no official Rust crate. It needs a thin C ABI shim plus Rust FFI. Community bindings for Java (socialsdk4j) and Haxe (Hxcord) show it can be wrapped.

Docs: https://docs.discord.com/developers/discord-social-sdk/development-guides/setting-rich-presence (section "Rich Presence Without Authentication"), https://docs.discord.com/developers/discord-social-sdk/core-concepts/mobile, https://docs.discord.com/developers/discord-social-sdk/core-concepts/platform-compatibility

## What must be cleared first (owner only)

1. **Enable the SDK** for the existing application `1485964205713788958` in the Discord Developer Portal: create a developer team, move the app into it, fill in the Social SDK form. The form asks about "your game". CheevoPresence is a companion tool, not a game. Whether Discord approves it only shows there.
2. **Download the SDK** (Windows, macOS, Android) from the portal. Only possible with the owner's login.
3. **Licence.** The Social SDK is proprietary. Discord's Social SDK Terms allow distributing it only as part of your application, not on its own. So it never goes into the public repo. CI fetches it from private storage (for example a private release asset or an encrypted secret URL) and links it into the release builds.
4. **GPL.** CheevoPresence is GPL-3.0. Linking a proprietary library into a GPL program needs an additional permission under GPLv3 section 7 ("linking exception"). The git history shows one human author plus Renovate, so the owner can add it. Get legal advice if unsure; this is not legal advice.

## Fallback: own IPC

- Rust crate `discord-rich-presence` (1.x) speaks the same local IPC as pypresence today.
- Used on Linux, in builds without the SDK (source builds, forks, CI on pull requests), and when the SDK isn't approved.
- Discord Phoenix (Discord's new Rust client, Nitro early access since 10 December 2026) reportedly breaks third-party IPC on fresh installs. With the SDK that is Discord's problem; with own IPC it is ours. Test both clients.

## Android (later)

- Same Rust core, same UI, Tauri 2 Android target, SDK sink.
- Polling RA while the user plays in RetroArch needs a foreground service with a persistent notification. Android 15 limits the `dataSync` service type to 6 hours a day. Pick the right type and check Play Store policy.
- Unknown: whether the Discord app keeps the presence while CheevoPresence runs in the background. A prototype has to answer this before any Android work.

## Prototype checklist (before the SDK replaces IPC as default)

- [ ] SDK enabled for app 1485964205713788958 and downloaded
- [ ] Presence set without sign-in on Windows, macOS, with the classic Discord client and with Phoenix
- [ ] Two buttons visible to a second account
- [ ] External image URLs from media.retroachievements.org shown
- [ ] `SetName` override shows the game title as the top line
- [ ] Presence cleared reliably on disconnect, timeout and quit (the docs in the clone show no clear call; check the SDK headers, for example a `ClearRichPresence` on `Client`, or destroying the client)
- [ ] Discord started after CheevoPresence, Discord quit while running: sink recovers
- [ ] Android: presence set from a background foreground service and still shown after 30 minutes
