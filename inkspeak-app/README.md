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

- `AppConfig.apiBase`: `micro-gateway` JSON RPC entry, production
  `https://api.0x81.uk`, local default `http://localhost:8080`
  (`http://10.0.2.2:8080` on Android emulator). Override with
  `--dart-define=API_URL=http://...`.
- `AppConfig.authBase`: `micro-auth-backend`, production
  `https://auth.0x81.uk`, local default `http://localhost:4329`. Override with
  `--dart-define=AUTH_URL=http://...`.
- `AppConfig.httpApiBase`: internal HTTP compatibility endpoints for binary and
  multipart requests (STT/TTS, YouTube audio, digital-human video/poster).
  Production defaults to `https://inkspeak.0x81.uk` (Caddy `/api/*` route),
  local default `http://localhost:4330`; override with
  `--dart-define=HTTP_API_URL=http://...`.

Business JSON requests use `POST {apiBase}/api/v1` with
`Micro-Service: micro-inkspeak-backend`, `Micro-Method: <Service>.<Method>`,
`Accept-Language`, and `Authorization: Bearer <JWT>`. The client converts
snake_case models to proto3 JSON camelCase and back.

In non-release builds, the login page's `Environment (dev build only)` switcher offers:

- **Dev**: local `micro-gateway` (`:8080`), `micro-auth-backend` (`:4329`) and
  `micro-inkspeak-backend` HTTP (`:4330`)
- **Production**: `https://api.0x81.uk` for gateway RPC, `https://auth.0x81.uk`
  for auth, and `https://inkspeak.0x81.uk` for HTTP media endpoints

The choice persists in `SharedPreferences` under `inkspeak_environment` and takes effect by
rebuilding the app's providers and restarting the root widget. Release builds always use the
`--dart-define` URLs and do not show this switcher.

### Running the dev backends

```bash
# 网关 :8080、认证 :4329、InkSpeak 后端 RPC/HTTP 兼容层 :4330
docker compose up -d moyan-postgres micro-auth-backend micro-inkspeak-backend micro-gateway
```

Authentication uses a Bearer JWT issued and verified by `micro-auth-backend`.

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
