# InkSpeak

Flutter rewrite of the MoYan English learning app, styled with the **Focus
Walk · Cozy Diorama** design language and ported from `rehearse-app` for the
coach and course-podcast experience.

## What is in the app

- Login with Kimi device flow, Google or a pasted JWT token.
- Home dashboard: today's focus, diorama hero card, practice shortcuts and the
  learning journal.
- AI Coach: scenario library, live coach session (text, mic dictation, TTS,
  drafts, feedback/immersion modes), summary, history, scenario editor,
  settings and the AI-interviewer flow.
- Decks / SRS: deck list, deck detail, card editor, spaced-repetition study
  screen, stats screen with a 7-day trend.
- Podcast: bundled **Rehearse course podcast library** (第一册 / 第二册 lessons and
  dialogues, per-deck resume progress, shadowing / loop-line / autoplay /
  translations / speed), the full-screen episode player with clip playback and
  TTS fallback, and the secondary YouTube search page.
- Settings: light/dark theme, language, STT/TTS provider, voices, speed,
  auto-speak, audio cache, backend sync.
- Android/Voice: native `TextToSpeech` bridge in `MainActivity.kt` (Android) and
  `AVSpeechSynthesizer` + lock-screen Now Playing / remote controls in
  `ios/Runner/AppDelegate.swift`.

## Requirements

- Flutter 3.24.x (Dart 3.5.x) — locally `/Users/rg/development/flutter/bin/flutter`.
- Xcode 27+ with an iOS 27.x simulator (this repo was verified on iPhone 18 Pro).
- For Android: Android SDK + JDK (not installed in this environment; Android
  builds are currently unverified).

## Backend configuration

`lib/core/config.dart` picks defaults per platform:

- `AppConfig.apiBase`: `moyan-backend`, default `http://localhost:4323` on iOS
  simulator / desktop, `http://10.0.2.2:4323` on Android emulator. Override with
  `--dart-define=API_URL=http://...` (`AUTH_URL` for the auth base).
- `AppConfig.authBase`: defaults to the same backend.
- `AppConfig.rehearseApiBase`: `rehearse-backend`, default
  `http://localhost:4324` (`http://10.0.2.2:4324` on Android emulator),
  overridable with `--dart-define=REHEARSE_API_URL=http://...`. It serves:
  - `POST /api/rehearse/podcast/clips`
  - `GET /api/rehearse/podcast/clips/:key`
  - `GET /api/rehearse/podcast/clips/:key/video`
  - `GET /api/rehearse/podcast/poster`
  - `POST /api/rehearse/podcast/clips/translations` (via `InkApi`)

In non-release builds, the login page's `Environment (dev build only)` switcher offers:

- **Dev**: local `moyan-backend` (`:4323`) and `rehearse-backend` (`:4324`)
- **Production**: `https://moyan.0x81.uk` for API, `https://auth.0x81.uk` for auth,
  and `https://rehearse.0x81.uk` for podcast/rehearse endpoints

The choice persists in `SharedPreferences` under `inkspeak_environment` and takes effect by
rebuilding the app's providers and restarting the root widget. Release builds always use the
`--dart-define` URLs and do not show this switcher.

### Running the dev backends

```bash
# 1) moyan-backend on :4323 (legacy token auth enabled for the simulator JWT)
cd ../moyan-backend
ALLOW_LEGACY_TOKEN_AUTH=1 npm run dev        # or the project's dev script

# 2) rehearse-backend on :4324 (digital-human clips; without it the player
#    falls back to native TTS)
cd ../rehearse-backend
go run ./cmd/rehearse
```

Authentication uses a Bearer JWT issued by `moyan-backend`. The simulator was
seeded with a dev HS256 JWT (claims `status=active`, `sub` of an existing dev
user, signed with the backend `JWT_SECRET`) stored in simulator preferences as
`flutter.inkspeak_token`.

## Build & run

```bash
cd inkspeak-app
/Users/rg/development/flutter/bin/flutter pub get

# Analyze and test (keep analyze at 0 issues where possible)
/Users/rg/development/flutter/bin/flutter analyze
/Users/rg/development/flutter/bin/flutter test

# iOS simulator
/Users/rg/development/flutter/bin/flutter build ios --simulator --debug
xcrun simctl install booted build/ios/iphonesimulator/Runner.app
xcrun simctl launch booted uk.x81.inkspeak

# Run directly on a booted simulator
/Users/rg/development/flutter/bin/flutter run -d <device-id>
```

The booted simulator used during development is iPhone 18 Pro
`5F4BBA85-A0C7-4C4D-96CE-082B01A0109A` (iOS 27.2).

```bash
# Android (requires Android SDK; currently not installed here)
flutter build apk --debug
```

## App identity

- Display name: **InkSpeak** (`ios/Runner/Info.plist` CFBundleDisplayName,
  `android:label`).
- Bundle / application id: `uk.x81.inkspeak`.
- App icons were generated from the Cozy Diorama podcast cover
  (`assets/podcast/podcast-cover.png`) into iOS `AppIcon.appiconset`, Android
  `mipmap-*` + adaptive icon foreground, and `web/icons/*` + `web/favicon.png`.
  Regenerate with:

```bash
cd inkspeak-app
xcrun swift tool/gen_icons.swift
```

- Web metadata (`web/index.html`, `web/manifest.json`) uses the warm paper
  theme color `#F7F3EA`.

## Project layout (lib/)

```
core/        API client, models, theme tokens, controllers, storage, speech
             (SpeechService / native TTS bridge), coach logic, podcast data
  rehearse_podcast.dart        course episode builder, hash, player loop
  podcast_playback_policy.dart clip source/polling, transport visibility,
                               Now Playing metadata
data/        bundled Rehearse course data + Chinese translations
widgets/     cozy_ui (BrandMark, SectionHeading, ModeTile, JournalCard...),
             coach_ui (CozyHeader/Group/Row/PrimaryButton...), home_diorama
             backdrop & diorama painter, common (shared legacy widgets now
             styled with Cozy tokens)
screens/     home, coach_*, interview_*, decks, deck_detail, study, stats,
             login, settings, speech_settings, podcast_screen,
             rehearse_podcast_player_screen, podcast_player_screen,
             youtube_podcast_screen, podcast_mini_player, main_shell
```

## Notes

- The app's default theme is resolved from `AppThemeName.light/dark`;
  `themeNameFrom` migrates legacy remote theme values (`xuanzhi`, `shenyemo`,
  etc.) to the Cozy light/dark pair.
- The Rehearse podcast player falls back to native TTS whenever the digital
  human clip service is unavailable or returns `queued`/`processing`/`failed`.
- `PodcastMiniPlayer` in `main_shell.dart` controls the YouTube transcript
  player; the Rehearse course podcast uses its own full-screen player.
