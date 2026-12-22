# Bounded Tokio worker

**Assumptions:** Rust edition 2024, minimum Rust 1.85; Tokio 1.x with macros, multi-thread runtime, sync and time features. The example uses bounded `mpsc` channels and owns the worker's `JoinHandle` in its test. Closing the sender ends input and allows queued jobs to drain. A closed result channel stops further processing.

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` from this directory after resolving dependencies.

The example demonstrates bounded producer/consumer flow and basic task lifecycle; it is not a complete production worker. It intentionally omits durable queues, retry/idempotency policy, tracing, a shutdown deadline, task supervision, poison/dead-letter handling, and persistence. Production workers should define those policies from failure semantics and must not rely on in-memory channel delivery for durable work.

The tests use timeouts so a deadlock/hung worker fails rather than waiting indefinitely. They are included but were not run during archive creation because `rustc` and `cargo` were unavailable.
