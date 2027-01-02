# AGENTS.md

This project is a [`rust-micro`](https://docs.rs/rust-micro) service named
`micro-admin-backend`.

## Commands

```bash
cargo check
cargo test
cargo run
```

If the `micro` CLI is installed, call the generated endpoint with:

```bash
micro call micro-admin-backend Greeter.Hello '{"name":"rust"}'
```

Inspect a running service's versions, endpoints, schemas, and nodes:

```bash
micro describe micro-admin-backend --json
micro describe micro-admin-backend --latest --json
micro describe micro-admin-backend --version <version> --json
```

## Golden path

- This project is proto-first: define RPCs in `proto/admin/v1/*.proto`, compile
  them in `build.rs` with `micro-build` (`emit_json(true)`), and implement the
  generated service traits in `src/handler.rs`.
- Register generated services with the generated `register_*_service` helpers;
  do not add a parallel `#[rust_micro::service]` endpoint surface.
- Business errors travel in `common.v1.Result` at field 100. `err_code` uses the
  five-digit rule (`40000`, `40400`, `42200`, `50301`, ...); `message` and field
  values are localized from `Accept-Language` (`zh` / `en`, default `en`).
- RPC auth is enforced by `micro-gateway` (`X-Admin-Token`). The internal HTTP
  listener only serves the `/health` check and authenticated audio downloads.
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
