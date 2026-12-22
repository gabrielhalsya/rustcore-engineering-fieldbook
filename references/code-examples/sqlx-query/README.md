# SQLx parameterized query pattern

**Assumptions:** async service, PostgreSQL backend, SQLx 0.8/0.9 API family; edition/MSRV and exact feature versions must match the target project. This is an integration fragment rather than a standalone Cargo project. Verify current SQLx docs and configured database support before copying.

```rust
use sqlx::{PgPool, FromRow};

#[derive(Debug, FromRow)]
pub struct RecordRow {
    pub id: i64,
    pub name: String,
}

pub async fn get_record(
    pool: &PgPool,
    id: i64,
) -> Result<Option<RecordRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordRow>(
        "SELECT id, name FROM records WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}
```

`$1` is a bound parameter; the caller's ID is never interpolated into SQL text. `fetch_optional` distinguishes no row from a SQL failure. This function returns a persistence row type; a larger domain-oriented application may map it to a domain entity at the infrastructure boundary.

For dynamic sorting, values can be bound but SQL identifiers generally cannot: map a typed enum to a fixed allow-listed SQL fragment, and keep every user-provided value bound. Add tests against the actual database. For compile-time checked macros, configure the database URL or checked-in offline metadata as documented by SQLx. Scope transactions tightly and choose explicit pool/connect/query timeouts.
