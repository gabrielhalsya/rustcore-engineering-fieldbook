# Backend framework decision guide

| Framework | Model and strengths | Choose when | Verify / trade-offs |
|---|---|---|---|
| Axum | Tokio-oriented, Tower middleware, typed extractors/state, Hyper ecosystem | Tower integration, composable middleware and explicit Rust types are valuable | Check Axum/Tower/Hyper version alignment, body limits, extractor rejection mapping, and middleware order. |
| Actix Web | Async actor-inspired service model and mature HTTP middleware/extractor ecosystem | Existing Actix expertise or a requirement aligns with its ecosystem | Check Actix-specific app state/middleware idioms, runtime compatibility and crate versions. |

Neither is automatically faster, safer, or more scalable in every workload. Benchmark the real deployment shape when performance is a deciding factor. Use a small prototype to validate request extraction, error mapping, middleware, tracing, cancellation, and shutdown before committing to a framework.

A minimal service should provide typed request/response contracts, ingress validation, authentication, per-resource authorization, stable error codes, request IDs/tracing, body/concurrency/time budgets, rate limits where needed, and health/readiness semantics. Keep domain behavior out of HTTP handlers. Avoid building a framework-independent abstraction around all framework types unless the project has a second adapter or a stable cross-boundary need.

Official docs: Axum https://docs.rs/axum/latest/axum/ ; Actix Web https://docs.rs/actix-web/latest/actix_web/ and https://actix.rs/docs/ .
