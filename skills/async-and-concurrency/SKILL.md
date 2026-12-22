---
name: async-and-concurrency
description: Use when working with Tokio, futures, task spawning, channels, shared state, synchronization, cancellation, backpressure, or graceful shutdown.
---

# Async and concurrency

## Decide whether async is needed

Async is useful when a task spends meaningful time waiting on concurrent I/O and the runtime can multiplex many in-flight operations. Synchronous code is often simpler for CPU-bound work, local scripts, small utilities, and sequential operations. Async does not make CPU work faster and does not automatically make code concurrent.

## Tokio design

Use the runtime already selected by the application. Bound task creation and channel capacity. Prefer structured ownership of task handles; define what happens when a task fails or is cancelled. Use `tokio::time::timeout` for operation budgets, and propagate cancellation. Do not swallow `JoinError` without a policy.

Use async-aware synchronization only when a lock genuinely must cross an `.await`. A standard mutex can be suitable for short, synchronous critical sections that do not cross await points. Keep lock scope narrow; avoid awaiting while holding a lock unless the design proves it is safe. Avoid nested locks or document a global lock order. Use atomics only when the memory ordering and invariant are understood.

Use bounded `mpsc` channels for backpressure. Decide whether full queues should wait, reject, shed, or coalesce. For CPU-heavy/blocking operations, use an appropriate blocking pool or dedicated worker rather than blocking Tokio executor threads. Do not spawn a task as a replacement for a normal function call.

## Cancellation and shutdown

Design cancellation before production deployment. Stop accepting new work, signal tasks, allow bounded draining, close channels, await owned tasks, and enforce a shutdown deadline. A timeout that merely drops a future does not guarantee an external side effect was rolled back. Make operations idempotent or use compensating/reconciliation mechanisms when needed.

## Traits and tests

Async trait design depends on MSRV, object safety, and whether dynamic dispatch is required. Native `async fn` in traits has different dyn-compatibility trade-offs than boxed-future patterns or helper crates; inspect the project's Rust version and dependency choice. Test timeouts, cancellation, queue saturation, task failures, and shutdown races. Prefer deterministic tests and avoid arbitrary sleeps.

For Rust's ownership-first concurrency, message-passing versus mutex selection, cancellation safety, and task-owned resources, also read [Rust leverage patterns](../../references/decision-guides/rust-leverage-patterns.md#6-concurrency-ownership-message-passing-and-bounded-work).

See the [bounded Tokio worker fixture](../../references/code-examples/tokio-worker/README.md), [async decision guide](../../references/decision-guides/async-decision-guide.md), [Tokio shared state](https://tokio.rs/tokio/tutorial/shared-state), and [Tokio shutdown](https://tokio.rs/tokio/topics/shutdown).
