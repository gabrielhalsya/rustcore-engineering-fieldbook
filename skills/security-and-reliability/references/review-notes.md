# Trust boundary reference notes

## Input and serialization

Deserialize into a transport type, then validate domain invariants before calling business logic. A successful JSON decode only proves syntactic compatibility with the DTO. Bound payload size, collection lengths, string lengths, nesting/recursion, and numeric ranges. Reject unknown enum variants or define forward-compatibility behavior deliberately.

## Secrets and telemetry

Redact authorization headers, cookies, API keys, passwords, connection strings, and sensitive personal fields. Avoid user-controlled high-cardinality metric labels. Log stable error codes and correlation IDs, not raw exception/SQL output.

## Dependency review

Review the full transitive graph and build scripts; inspect advisories and license policy. A clean advisory report cannot detect undisclosed bugs or malicious code without an advisory. Keep lockfiles according to application/library policy and reproduce builds in the target environment.

## Resource exhaustion

Set request size, connection pool, per-user rate, concurrency, queue, retry, time, and output limits. Retry only classified transient failures and bound the total retry budget.
