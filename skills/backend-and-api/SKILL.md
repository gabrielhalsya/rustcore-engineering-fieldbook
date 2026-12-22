---
name: backend-and-api
description: Use when designing or implementing an HTTP backend, REST contract, request validation, auth boundaries, middleware, tracing, or OpenAPI.
---

# Backend and API engineering

## Framework selection

- **Axum:** Tower/Hyper ecosystem integration, extractors, typed state, middleware layers, and Tokio-oriented async service composition. Good default when Tower middleware composability and explicit handler/state types are useful.
- **Actix Web:** mature async web framework with its own app/service/extractor model and middleware ecosystem. Prefer it when the team has experience or its ecosystem/features match the workload. Do not assume framework choice alone determines performance or security.

See [framework decision guide](../../references/decision-guides/backend-framework-selection.md). Verify framework and runtime versions from the actual project; examples in this repository label their intended major versions.

## API boundaries

Keep transport DTOs separate from domain entities when their validation, compatibility, or serialization needs differ. Validate syntactic shape and semantic constraints at ingress. Parse identifiers into domain types early. Treat every client-controlled field as untrusted. Do not rely on frontend validation.

Authentication establishes identity; authorization checks whether that identity may perform the requested action on the specific resource. Enforce authorization close to the operation and avoid object-level access gaps. Use TLS at the deployment edge and secure cookie/token handling appropriate to the threat model.

Define stable success and error contracts. Map internal errors to safe public codes/messages and correlation IDs; never serialize SQL errors, stack traces, tokens, or secrets. Use correct HTTP status codes, content types, idempotency semantics, and pagination contracts. Document breaking API changes.

## Middleware and operations

Use middleware for cross-cutting concerns (request IDs, tracing, compression, CORS, rate limiting, authn) while keeping resource authorization in the appropriate policy/use-case boundary. Configure body size, concurrency, request and downstream timeouts, and rate limits. Propagate cancellation; do not launch unbounded background tasks per request. Add health/readiness endpoints with distinct meanings.

Use `tracing` spans/fields for request and operation context. Correlate logs with trace/request IDs without placing secrets, full credentials, or sensitive personal data into fields. OpenAPI generators such as Utoipa can keep docs near route/schema code, but verify generated output matches actual runtime behavior.

See [Axum fixture](../../references/code-examples/axum-http-api/README.md) and [Utoipa docs](https://docs.rs/utoipa/latest/utoipa/).
