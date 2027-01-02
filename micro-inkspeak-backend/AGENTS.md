# AGENTS.md

This project is a [`rust-micro`](https://docs.rs/rust-micro) service named
`micro-inkspeak-backend`.

## Commands

```bash
cargo check
cargo test
cargo run
```

## Layout

- `src/dao/` — models, repository contracts, Postgres/SQLite stores.
- `src/domain/` — business services, errors, course-podcast/digital-human logic.
- `src/handler/` — generated proto RPC handlers and internal HTTP compatibility endpoints.
- `proto/inkspeak/v1/*.proto` — the API contract; compile with `micro-build` in `build.rs`.

## Golden path

- RPC handlers trust identity headers injected by `micro-gateway`
  (`X-User-Id`, `X-User-Status`, ...); do not verify JWTs in this service.
- JSON business APIs go through `micro-gateway` (`api.0x81.uk/api/v1`).
  STT/TTS, podcast audio, clip video and poster remain internal HTTP compatibility
  endpoints under `src/handler/http.rs` and verify Bearer tokens through
  `micro-auth-backend`'s internal `/internal/auth/verify` (`AUTH_SERVICE_URL`,
  default `http://micro-auth-backend:4331`).
- Rate limiting belongs to `micro-gateway` (`GATEWAY_RATE_LIMITS`), not this
  service. Do not add an in-process rate limiter here.
- Business errors travel in `common.v1.Result` at field 100; transport/internal
  failures use `rust_micro::Error`.
- The migrated vocabulary, typing, coach, settings, config and YouTube podcast
  logic lives in `src/dao` and `src/domain`, and reads/writes the preserved
  `moyan` Postgres database.

## Rules

- Return `rust_micro::errors::Error` values instead of panicking in handlers.
- Do not edit build output or generated files.
- Prefer the `memory` registry/transport and `127.0.0.1:0` in tests.
- Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`
  before finishing.

## References

- API docs: https://docs.rs/rust-micro
- Architecture: https://github.com/rust-infra/rust-micro/blob/main/docs/ARCHITECTURE.md
- Gateway: `../micro-gateway/README.md`
