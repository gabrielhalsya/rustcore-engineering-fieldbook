# Async and concurrency decision guide

1. **Is the bottleneck waiting on I/O?** If no, begin synchronously and profile. Async will not improve CPU throughput by itself.
2. **Are many independent I/O operations in flight?** If yes, async runtime multiplexing may be useful. If the program performs one or a few sequential operations, sync may be simpler.
3. **What owns spawned work?** Prefer task handles owned by a service/supervisor. Define failure propagation, cancellation, retry, and shutdown.
4. **Can work be bounded?** Bound task concurrency, channel capacity, request body, queue depth, and operation timeout. Define overload response.
5. **What crosses await points?** Avoid holding synchronous locks across await; use async locks only where waiting while locked is genuinely required. Keep critical sections short.
6. **Can cancellation safely interrupt it?** Dropping a future does not undo external effects. Use idempotency, transaction semantics, and reconciliation.
7. **Does it need a blocking pool?** Move CPU-heavy or blocking system calls off executor workers, with bounded concurrency.

Prefer bounded channels for producer-consumer flow, explicit shutdown signals, bounded draining, and owned task join. Define lock ordering if multiple locks exist. Avoid unbounded `tokio::spawn` per inbound request. Test saturation and cancellation; do not test races using only sleeps.

References: Tokio docs https://tokio.rs/tokio/ ; shared state https://tokio.rs/tokio/tutorial/shared-state ; shutdown https://tokio.rs/tokio/topics/shutdown .
