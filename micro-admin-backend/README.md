# micro-admin-backend

Moyan and Rehearse admin backend built on `rust-micro`.

## What it owns

- `VocabularyService`: system decks, cards, xlsx template/export/import.
- `UserService`: user list/detail/status/role.
- `SettingsService`: LLM, coach, STT, TTS and podcast settings in the `moyan` database.
- `ConfigService`: `app_configs` CRUD.
- `CollectService`: YouTube captions, LLM card extraction, collect jobs, captions and audio cache.
- `RehearseSettingsService`: quota + LLM settings in the `rehearse` database.
- Internal HTTP `:4325`: `/health` and authenticated audio download
  `GET /api/admin/files/collect-jobs/{id}/audio`.

All RPCs use proto definitions under `proto/admin/v1`. Business errors travel in
`common.v1.Result` at field 100; `message` is localized from `Accept-Language`.
RPC authentication (`X-Admin-Token`) is enforced by `micro-gateway`.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `ADMIN_MOYAN_DATABASE_URL` | required | Postgres connection to the `moyan` database |
| `ADMIN_REHEARSE_DATABASE_URL` | required | Postgres connection to the `rehearse` database |
| `ADMIN_TOKEN` | required | Verifies `X-Admin-Token` on the audio download endpoint |
| `ADMIN_CACHE_DIR` | `/data/podcast` | Shared audio cache directory (pruned by `micro-inkspeak-backend` on a timer) |
| `ADMIN_HTTP_ADDR` | `0.0.0.0:4325` | Internal HTTP listen address |
| `ADMIN_YTDLP_PATH` | `yt-dlp` | yt-dlp executable |
| `ADMIN_LLM_PROXY` | empty | Optional LLM outbound proxy |
| `MICRO_TRANSPORT` | `grpc` | rust-micro transport |
| `MICRO_REGISTRY` | `mdns` | rust-micro registry |

## Development

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Unit/integration tests use an in-memory store and stubbed collect/LLM paths. The
production path uses `PostgresStore` with separate pools for `moyan` and
`rehearse`.

## Calls through the gateway

```bash
curl -sS http://127.0.0.1:8080/api/v1 \
  -H 'Content-Type: application/json' \
  -H 'Accept-Language: zh-CN' \
  -H 'X-Admin-Token: <token>' \
  -H 'Micro-Service: micro-admin-backend' \
  -H 'Micro-Method: VocabularyService.ListDecks' \
  -d '{"page":1,"pageSize":20}'
```

Audio downloads are fetched from the admin Caddy route with the same
`X-Admin-Token` header:

```text
GET /api/admin/files/collect-jobs/{job_id}/audio
```
