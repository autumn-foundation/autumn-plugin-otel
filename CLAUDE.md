# CLAUDE.md — autumn-plugin-otel

The OpenTelemetry traces/metrics/logs exporter for the Autumn web framework.

## Build gates (run all three, in this order)

CI runs each gate through `cargo xtask <task>` (`xtask/src/repo.rs`). `cargo xtask list` shows the commands. `cargo xtask ci` runs all CI tasks in order. A new CI step is a task plus one `run: cargo xtask <task>` line. Do not put logic in the YAML.

Every Cargo command runs with:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/autumn-arena/target
```

Tests additionally use `TMPDIR=~/workspace/.tmp-cargo`. Never `cargo clean` the
shared arena target dir. Do not run concurrent Cargo builds.

1. `cargo fmt --all -- --check`
2. `cargo clippy --locked --all-targets --all-features -- -D warnings`
3. `cargo test --locked --all-targets --all-features`
4. `cargo hack test --feature-powerset --exclude-features default --locked --all-targets`
   (and the same with `clippy ... -- -D warnings`): every feature combination,
   including no transport, must build warning-free and pass. CI runs it in the
   `features` job.

CI pins its toolchain in `RUST_TOOLCHAIN` in `.github/workflows/ci.yml`; run the
gates with that toolchain (`cargo +<version> ...`) so new clippy lints match.

## Design notes

- README Rust snippets are doctests. Make them compile; use `no_run`, not `ignore`.
  `tests/doc_snippets.rs` checks the TOML snippets and the version pins in the docs.
- Autumn APIs are grounded in the docs MCP (`~/workspace/skills/autumn-mcp/`),
  never from training memory. The tier-1 hook is
  `AppBuilder::with_telemetry_provider`, with the exact trait signature
  `fn init(&self, log: &LogConfig, telemetry: &TelemetryConfig, profile: Option<&str>)
  -> Result<TelemetryGuard, TelemetryInitError>`.
- The provider replaces the framework's default initializer, so the framework's
  log-capture buffer and `/actuator/loggers` reload handle are not installed.
  This is a documented known issue, not an oversight.
- `TelemetryInitError` is `#[non_exhaustive]`: exporter build failures fall back
  to a logging-only subscriber with a stderr warning. Bad `[otel]` configuration
  stops the boot in the startup hook instead.
- OTLP has no cheap health probe: the health check is `HealthOnly` and reports
  configuration only.
- gRPC exporters need a Tokio runtime at build time (tonic); Autumn always
  boots on Tokio.
- Tests use `src/<module>/tests.rs` and must not touch a collector or the
  network. Tests that need a transport are gated on `grpc`/`http` and pick an
  available protocol; never assume `--all-features`. `allow-unwrap-in-tests` is on; production code never unwraps.
- The commit message convention is `feat: initial autumn-plugin-otel`.
