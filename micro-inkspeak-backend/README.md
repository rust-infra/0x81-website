# micro-inkspeak-backend

InkSpeak API backend built on rust-micro: proto-first RPC for JSON APIs plus an
internal HTTP compatibility listener for multipart and binary media endpoints.

## Layout

```text
src/
├── dao/       # models, repository contracts, Postgres/SQLite stores
├── domain/    # business services, errors/i18n, podcast & digital-human logic
└── handler/   # proto RPC handlers + HTTP compatibility routes
```

The vocabulary, typing, user-settings, AI-coach, app-config and YouTube-podcast
logic now lives directly in this crate (`src/dao` + `src/domain`) and operates
on the preserved shared `moyan` Postgres database. The standalone `moyan-backend`
service has been removed. Course-podcast translations and digital-human clips
are also owned by this service (the code is independent of
`micro-rehearse-backend`). Moyan-web keeps only typing practice and uses this
service as well.

## RPC services

| Service | Methods |
| --- | --- |
| `VocabularyService` | `ListDecks`, `CreateDeck`, `UpdateDeck`, `DeleteDeck`, `ListCards`, `CreateCard`, `UpdateCard`, `DeleteCard`, `ListStudyCards`, `GetStudyQueue`, `UpsertCardProgress`, `CreateReviewLog`, `GetDailyTrend` |
| `UserSettingsService` | `GetSettings`, `UpdateSettings` |
| `AppConfigService` | `GetAppConfig` |
| `ScenarioService` | `ListScenarios` |
| `CoachService` | `GetQuota`, `DraftScenario`, `Turn`, `Summary`, `InterviewProfile` |
| `PodcastService` | `ResolveYouTube`, `TranslateYouTube`, `GetCourseTranslations`, `GenerateCourseTranslations`, `CreateClip`, `GetClip` |
| `TypeService` | `Sync`, `GetStats`, `GetResume`, `PutResume`, `DeleteResume`, `ListMistakes`, `SyncMistakes` |

All JSON RPCs are called through `micro-gateway` with `Micro-Service:
micro-inkspeak-backend` and `Micro-Method: <Service>.<Method>`. User JWT
verification and identity injection happen in the gateway.

## Internal HTTP compatibility (`INKSPEAK_HTTP_ADDR`, default `0.0.0.0:4330`)

| Method | Path | Auth | Purpose |
| --- | --- | --- | --- |
| `GET` | `/health` | no | liveness + database check |
| `POST` | `/api/coach/transcribe` | Bearer JWT | multipart STT upload |
| `POST` | `/api/coach/tts` | Bearer JWT | synthesize audio bytes |
| `GET` | `/api/podcast/audio/{video_id}` | no | cached YouTube podcast audio |
| `GET` | `/api/inkspeak/podcast/clips/{key}/video` | Bearer JWT | digital-human clip proxy (Range) |
| `GET` | `/api/inkspeak/podcast/poster` | Bearer JWT | digital-human poster proxy |
| `POST` | `/internal/users/ensure` | `MOYAN_INTERNAL_TOKEN` | seed system vocabulary decks after login |

`inkspeak-web` Caddy forwards `/api/*` to this listener on
`inkspeak.0x81.uk`; business JSON APIs go to `api.0x81.uk/api/v1` instead.

## Configuration

| Variable | Required | Description |
| --- | --- | --- |
| `INKSPEAK_DATABASE_URL` | yes | Postgres `moyan` database (shared with `micro-auth-backend` / `micro-admin-backend`; existing data preserved) |
| `AUTH_SERVICE_URL` | HTTP compat | `micro-auth-backend` internal HTTP address (default `http://micro-auth-backend:4331`, not the public `:4326`) |
| `DIGITAL_HUMAN_URL` | no | clip/poster upstream |
| `MOYAN_INTERNAL_TOKEN` | `/internal/users/ensure` | shared bearer token for `micro-auth-backend` user initialization |
| `PODCAST_CACHE_DIR` | no | shared YouTube audio cache, compose uses `/data/podcast` |
| `PODCAST_CACHE_MAX_AGE_DAYS` | no | delete cache files older than N days, default `7`; `0` disables age pruning |
| `PODCAST_CACHE_MAX_BYTES` | no | delete oldest files above this total size, default `1073741824` (1 GiB); `0` disables the cap |
| `PODCAST_CACHE_PRUNE_INTERVAL_SECS` | no | cleanup interval after the startup pass, default `21600` (6 h); `0` disables cleanup |
| `INKSPEAK_HTTP_ADDR` | no | default `0.0.0.0:4330` |
| `MOYAN_LLM_PROXY` | no | optional outbound proxy for LLM calls |
| `MICRO_TRANSPORT` / `MICRO_REGISTRY` | no | default `grpc` / `mdns` |

The shared podcast cache is pruned on startup and then every
`PODCAST_CACHE_PRUNE_INTERVAL_SECS`. Files older than
`PODCAST_CACHE_MAX_AGE_DAYS` are removed; if the remaining total exceeds
`PODCAST_CACHE_MAX_BYTES`, the oldest files are removed first. Files modified
within the last 10 minutes are skipped by the size-cap pass so in-flight
downloads/writes are not disrupted. Audio, captions and translations are only
cache and are regenerated on the next resolve/translate request.

Rate limits are enforced by `micro-gateway` using the shared Redis
(`micro-redis`): `GATEWAY_RATE_LIMITS` covers `/api/v1` RPCs, while the direct
HTTP/media endpoints under `inkspeak-web /api/*` are pre-checked by Caddy via
`forward_auth` to `micro-gateway:8081` using `GATEWAY_HTTP_RATE_LIMITS`
(`http.<method>.<path>` rules).

## Verify

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- --deny warnings
cargo test --all-targets
```
