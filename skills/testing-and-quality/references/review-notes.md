# Test and release evidence notes

## Select tests by risk

- Domain transitions and parsers: unit and property-based tests for invariants.
- Public crate interfaces: integration tests through exported APIs.
- SQL constraints, migrations and isolation: tests against the real supported database engine.
- HTTP routing/middleware: request-level tests, including unauthorized and object-level forbidden cases.
- Async lifecycle: deterministic tests for close, cancellation, queue full, task error and shutdown deadlines.
- Public API examples: doc tests and examples checked on the declared MSRV.

## Release evidence record

Record toolchain version, target triple, feature flags, lockfile state, commands and exit codes. Distinguish compilation, unit tests, integration tests, lints, dependency audits, benchmarks, and manual operational checks. Do not summarize them as a generic “all good” result if a layer was skipped.

See [quality commands and their limits](../../../references/decision-guides/rust-quality-commands.md).
