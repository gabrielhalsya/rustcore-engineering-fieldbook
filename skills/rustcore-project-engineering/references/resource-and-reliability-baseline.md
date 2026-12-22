# Resource and reliability baseline

## Convert impossible absolutes into verifiable requirements

“Zero memory loss,” “zero CPU loss,” “never crash,” and “never lose data” cannot be guaranteed by a language or configuration. Convert them into explicit SLOs, budgets, limits, and recovery properties.

| Concern | Specify | Verify |
|---|---|---|
| Memory | Peak RSS, per-request budget, queue/cache limits, max payload | Load tests, soak tests, memory profiling, container metrics |
| CPU | CPU quota, throughput, max work per input, deadlines | Profiling, adversarial inputs, saturation tests |
| Latency | p50/p95/p99 and timeout | Representative load tests and production telemetry |
| Concurrency | Max in-flight requests/tasks/connections | Load tests and queue-depth monitoring |
| Persistence | Atomicity, durability, idempotency, recovery point | Crash/fault injection, restart and restore tests |
| Availability | Failure domains, restart behavior, health checks | Chaos/fault tests and operational drills |

## Memory controls

- Cap all untrusted input and decoded/decompressed output.
- Bound collections, nesting, recursion, queues, caches, worker pools, retries, and task creation.
- Use streaming for large bodies/files and incremental parsing where possible.
- Define overload behavior: reject, backpressure, shed load, or durable spill.
- Audit reference-counted cycles and retained task captures.
- Measure peak memory and post-load retention; do not infer from source size.
- Treat allocator changes as benchmark-driven decisions.
- Understand target-specific OOM behavior. Standard Rust allocation APIs do not universally make allocation failure a recoverable `Result`.

## CPU controls

- Analyze worst-case complexity on attacker-controlled input.
- Use request deadlines, cancellation, rate limits, and bounded retries.
- Avoid busy polling and uncontrolled fan-out.
- Limit expensive parsing, cryptography, compression, and regex work.
- Profile before micro-optimizing; measure tail latency as well as averages.

## Data durability

- Specify write atomicity and durability separately.
- Use transactions or atomic replacement appropriate to the storage backend.
- Define crash points and idempotent retry behavior.
- Test partial writes, process kill, disk full, database disconnect, and recovery.
- Document backup retention and actually test restoration.
- Do not use `Drop` as the sole mechanism for committing durable state.

## Cargo and release configuration

- Preserve Cargo's diagnostic-friendly dev/test behavior.
- Consider release overflow checks when domain semantics do not permit wraparound; use explicit checked/saturating/wrapping arithmetic regardless where correctness requires it.
- Do not set custom allocators, panic strategy, LTO, codegen units, target CPU, linker flags, stripping, or global `RUSTFLAGS` without a concrete requirement and test plan.
- Pin toolchains only with an explicit reproducibility/update policy.
- Keep configuration local, visible, documented, and minimal.
- Test the exact release profile and target shipped to users.

## Baseline verification

Adapt to project targets and available tools:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo tree -e features
```

Add only relevant specialized verification: Criterion for performance, Proptest for properties, cargo-fuzz for parsers/protocols, Miri for unsafe Rust, Loom for concurrency, Kani or other model checking for bounded critical logic, sanitizers for native boundaries, and crash/fault injection for persistence.

Report commands actually run. A command's absence is a limitation, not a pass.
