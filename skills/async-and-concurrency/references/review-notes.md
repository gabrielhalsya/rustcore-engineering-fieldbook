# Async lifecycle reference notes

## Bounded producer/consumer pattern

A bounded `tokio::sync::mpsc::channel(capacity)` makes queue capacity explicit. Producers await capacity, so pressure propagates instead of growing memory without bound. Decide what should happen when producers are too slow: await, reject, shed low-priority work, or coalesce.

## Lock scope

For short synchronous state access, a standard mutex can be appropriate even inside async code, provided its guard is not held across `.await` and contention does not block executor workers for material time. Use `tokio::sync::Mutex` when a task must wait for the lock across async suspension. Neither choice fixes poor lock granularity or lock ordering.

## Shutdown sequence

Stop intake → signal workers → drain accepted work within a deadline → close channels → await owned JoinHandles → report tasks that did not stop. A dropped future does not undo a remote side effect. Use idempotency/reconciliation where delivery outcomes can be ambiguous.

See the [Tokio worker example](../../../references/code-examples/tokio-worker/README.md) and [async decision guide](../../../references/decision-guides/async-decision-guide.md).
