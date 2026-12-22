# Architecture boundary reference notes

## Map the dependency direction

```text
HTTP handler / CLI ─────┐
Postgres adapter ────────┼──> application use case ───> domain types
composition root ───────┘
```

A transport handler should parse/validate an input DTO, call a use case, and map the result to a response. A database adapter maps rows and database errors. Domain policy should not import either adapter.

## Port example

```rust
pub trait AccountReader {
    type Error;
    fn balance_cents(&self, account_id: AccountId) -> Result<i64, Self::Error>;
}
```

This is appropriate only when the use case needs a stable contract and a concrete adapter is genuinely separated or replaceable. In an async application, choose an async trait/boxed future pattern based on MSRV, object-safety and dynamic dispatch requirements. Keep port methods domain-specific; avoid a generic `Repository<T>` API that hides query intent.

## When to split a crate

Split if a boundary needs independent versioning/reuse, a different feature or target set, a stronger visibility boundary, or independent ownership. Otherwise use modules. Every crate adds public API/versioning and dependency management work.
