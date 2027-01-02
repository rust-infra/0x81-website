# AGENTS.md

This project is a [`rust-micro`](https://docs.rs/rust-micro) service named
`micro-rehearse-backend`.

## Commands

```bash
cargo check
cargo test
cargo run
```

If the `micro` CLI is installed, call the generated endpoint with:

```bash
micro call micro-rehearse-backend Greeter.Hello '{"name":"rust"}'
```

Inspect a running service's versions, endpoints, schemas, and nodes:

```bash
micro describe micro-rehearse-backend --json
micro describe micro-rehearse-backend --latest --json
micro describe micro-rehearse-backend --version <version> --json
```

## Golden path

- This project is proto-first: define RPCs in `proto/rehearse/v1/*.proto`, compile
  them in `build.rs` with `micro-build` (`emit_json(true)`), and implement the
  generated service traits in `src/handler.rs`.
- RPC handlers trust identity headers injected by `micro-gateway`
  (`X-User-Id`, `X-User-Status`, ...); do not verify JWTs in this service.
- The internal HTTP listener in `src/http.rs` keeps the legacy
  `/api/rehearse/*` JSON shapes and verifies Bearer tokens by calling
  `micro-auth-backend`'s internal `POST /internal/auth/verify`
  (`AUTH_SERVICE_URL`, default `http://micro-auth-backend:4331`).
- Business errors travel in `common.v1.Result` at field 100; transport/internal
  failures use `rust_micro::Error`.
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
