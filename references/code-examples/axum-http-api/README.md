# Axum HTTP API fixture

**Assumptions:** Rust 2024 / minimum 1.85; Axum 0.8, Tokio 1.x, Serde 1.x. `Cargo.toml` uses compatible-major constraints, not a verified latest patch pin. Resolve and commit a lockfile for a deployable binary according to its repository policy.

Run `cargo fmt --check`, `cargo check`, and `cargo test` after dependencies are resolved. Included handler tests cover a successful lookup and a missing identifier; they do not exercise the full HTTP stack. The example provides a typed state, path extraction, JSON response, and sanitized not-found error with a stable code. The data is an in-memory vector and the listener binds to loopback for local demonstration.

**Intentionally omitted:** authentication, resource-level authorization, request validation beyond typed path parsing, tracing, request/body limits, timeouts, rate limiting, OpenAPI, persistence, graceful shutdown, TLS, and integration tests. It is not production-ready. Add those deliberately based on deployment requirements; do not treat route compilation as a security review.
