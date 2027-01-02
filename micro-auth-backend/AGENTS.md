# AGENTS.md

This project is a [`rust-micro`](https://docs.rs/rust-micro) service named
`micro-auth-backend`.

## Commands

```bash
cargo check
cargo test
cargo run
```

If the `micro` CLI is installed, call the generated endpoint with:

```bash
micro call micro-auth-backend Greeter.Hello '{"name":"rust"}'
```

Inspect a running service's versions, endpoints, schemas, and nodes:

```bash
micro describe micro-auth-backend --json
micro describe micro-auth-backend --latest --json
micro describe micro-auth-backend --version <version> --json
```

## Golden path

- This project is proto-first: define RPCs in `proto/auth/v1/*.proto`, compile
  them in `build.rs` with `micro-build` (`emit_json(true)`), and implement the
  generated `AuthServiceService` trait in `src/handler.rs`.
- Register generated services with `register_auth_service`; do not add a
  parallel `#[rust_micro::service]` endpoint surface.
- Public HTTP endpoints (`/api/auth/*`, `/health`) and the internal
  `/internal/auth/verify` listener are split in `src/http.rs`; `auth.0x81.uk`
  must only route to the public listener. Public endpoints keep the legacy
  `{success, data}` / `{success:false, error}` JSON shapes.
- Return `rust_micro::Error` 401 from `VerifyToken` for invalid/expired/inactive
  tokens; business login errors use `AppError`.
- For external drivers, enable the matching `rust-micro` feature and call
  `rust_micro::register_plugins()` before building `cmd::Config`.

## Rules

- Return `rust_micro::errors::Error` values instead of panicking in handlers.
- Do not edit build output or generated files.
- Prefer the `memory` registry/transport and `127.0.0.1:0` in tests so they do
  not depend on mDNS or external services.
- Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and
  `cargo test` before finishing.

## References

- API docs: https://docs.rs/rust-micro
- Architecture: https://github.com/rust-infra/rust-micro/blob/main/docs/ARCHITECTURE.md
- Examples: https://github.com/rust-infra/rust-micro/tree/main/examples
