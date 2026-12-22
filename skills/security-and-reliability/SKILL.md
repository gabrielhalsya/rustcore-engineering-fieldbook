---
name: security-and-reliability
description: Use when handling untrusted input, credentials, authorization, dependencies, unsafe code, serialization, resource limits, or production failure modes.
---

# Security and reliability

## Establish trust boundaries

Validate and bound all external input: HTTP requests, CLI args, files, messages, environment values, database records, and deserialized payloads. Prefer typed parsing and explicit allow-lists. Treat deserialization as untrusted; validate invariants after syntactic decoding. Enforce authorization for each operation and resource, not merely at UI or route visibility.

## Secrets and configuration

Keep secrets out of source control, logs, error messages, metrics labels, and crash dumps where possible. Use deployment secret stores or OS facilities appropriate to the platform. Separate secret values from ordinary config. Validate required configuration at startup, use secure defaults, and avoid echoing values in parse errors. Rotate credentials and scope privileges narrowly.

## Dependencies and supply chain

Minimize crates and feature sets. Review crate ownership, release activity, advisories, licensing, build scripts, transitive dependencies, and platform support. Commit `Cargo.lock` for deployable applications when the project's reproducibility policy calls for it; libraries generally publish dependency ranges and test the intended MSRV. Run `cargo audit` or equivalent on a planned cadence, and consider `cargo-deny` policies. Auditing tools identify known advisories/policy violations; they do not prove packages safe or builds reproducible. A lockfile with `--locked` prevents silent resolution changes, but does not make an already-locked compromised release safe; review dependency updates and build scripts, and run untrusted builds without secrets or signing credentials.

## Unsafe and FFI

Keep unsafe blocks small, document safety invariants, validate pointer/ownership contracts, and isolate FFI. Review ABI, layout, string encoding, callback lifetime, and panic/unwind boundaries. Never use `unsafe` to bypass a design issue without a written proof.

## Reliability

Bound request bodies, queues, concurrency, memory, file sizes, SQL result sets, and execution time. Use timeouts, cancellation, retry budgets, and circuit-breaking only with idempotency and failure semantics in mind. Retries can amplify overload. Ensure graceful shutdown and durable handling of work that must not be lost. Use structured telemetry without sensitive data. Return generic public errors while retaining sanitized internal context.

Treat every shipped client binary as inspectable and modifiable. Never embed reusable service secrets or make security-critical authorization decisions only in the client. Enforce permissions and ownership server-side; sign release artifacts and updates; keep private signing keys outside ordinary build jobs. Symbol stripping and optimization are release hygiene/resilience measures, not a confidentiality boundary.

See the [Rust security policy](https://rust-lang.org/policies/security/), the [Rust Security, Memory, and Runtime Reliability Field Guide](../../references/decision-guides/rust-security-memory-reliability.md), the [Rust Binary Reverse Engineering and Hardening Field Guide](../../references/decision-guides/rust-binary-reversing-hardening.md), and [anti-patterns](../../references/anti-patterns/rust-anti-patterns.md).
