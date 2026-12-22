---
name: testing-and-quality
description: Use when planning tests, linting, formatting, audit, reproducible builds, benchmarks, or release readiness.
---

# Testing and quality

## Test pyramid and scope

- **Unit tests:** test domain rules and small modules without external infrastructure. Test edge cases and errors, not just happy paths.
- **Integration tests:** exercise public crate interfaces and real adapter behavior; use isolated fixtures/containers only when needed and keep cleanup deterministic.
- **Doc tests:** ensure examples in public documentation remain usable.
- **Property-based tests:** use when invariants span broad input spaces (parsers, serialization, state transitions, algorithms); choose bounded, reproducible strategies.
- **Test doubles:** use an in-memory fake at a real port; avoid elaborate mocks that reimplement production behavior.
- **Async tests:** exercise task errors, timeouts, cancellation, capacity/backpressure, and shutdown. Avoid flaky sleeps.
- **Benchmarks:** measure a defined workload and environment; use Criterion or the project's benchmark harness. Benchmark before optimization.

## Validation commands

See [command matrix](../../references/decision-guides/rust-quality-commands.md). Commands are evidence with bounded meaning: `cargo fmt --check` checks formatting, Clippy reports selected lint findings, `cargo check` checks compilation without producing normal final artifacts, `cargo test` runs discovered tests, and security tools compare dependencies against known data/policies. None alone proves correctness, security, performance, or production readiness.

For release, verify target/toolchain, features, lockfile policy, reproducible build inputs, migrations, configuration, observability, shutdown, resource budgets, and rollback. Run tests against the actual supported database/runtime versions. Use `cargo tree` and feature inspection when resolving dependency concerns.

## Reporting

Record the exact commands, target, feature flags, toolchain, and result. Distinguish not run, failed, skipped, and passed. Never report `cargo test` passed based only on code inspection.
