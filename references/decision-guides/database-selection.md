# Database driver and ORM selection

**Decision date:** 2026-12-22. Driver features and licensing can change; the official project docs linked below are authoritative for current support.

| Option | Model | Strong fit | Important constraints to verify |
|---|---|---|---|
| SQLx | Async SQL-first driver/query layer | Hand-written SQL, explicit query control, async Postgres/MySQL/SQLite | Build-time query checking setup, compile-time/offline metadata, runtime features, migrations, connection pool, MSRV. Treat SQL Server `sqlx-sqlserver` as separately versioned; it is not the ordinary bundled backend feature. |
| Diesel | Typed query DSL/ORM, synchronous core | Compile-time typed query composition, relational application with Diesel ecosystem | Official getting-started support lists PostgreSQL, SQLite, MySQL/MariaDB; async use requires integration strategy; SQL Server should not be assumed. Diesel guide currently documents a Rust 1.86 minimum. |
| SeaORM | Async entity ORM | Entity-oriented model and async application | Standard install docs list PostgreSQL/MySQL/SQLite (with runtime choices); MSSQL has separate support/availability documentation. Confirm exact version, licensing and commercial access. |
| Tiberius | Async SQL Server/TDS client | SQL Server requirement with explicit driver/query access | It is a low-level client rather than equivalent full ORM; verify TLS, runtime integration, pooling approach, database version, and maintenance. |

## Selection sequence

1. Identify the database engine/version, deployment topology, TLS/auth method, and required features.
2. Decide whether the project benefits from an ORM DSL or direct SQL. Complex SQL, reporting, and database-specific features often favor explicit SQL; a stable entity model may favor an ORM.
3. Check MSRV, runtime, TLS, pool, migration story, transactions, type mapping, JSON/array support, and license.
4. Inspect last releases, issues, advisories, open PRs, compatibility matrix, and maintainer status. A docs page alone is not a maintenance guarantee.
5. Prototype representative queries and migration workflows before standardizing.

## Query and transaction conventions

- Bind values. Use allow-listed SQL fragments only for dynamic identifiers/order clauses.
- Use a stable ordering with a unique tie-breaker for pagination. Prefer keyset/cursor pagination at scale or when rows change frequently.
- Distinguish `Option<Row>` (no row) from `Err` (query/connection/decoding failure).
- Keep transactions short. Never hold locks/transactions across slow remote requests without a deliberate reason.
- Make retry policy error-specific; unique violations are not transient, and a timeout can leave transaction outcome uncertain.
- Apply migrations through a reviewed, repeatable mechanism. Test upgrade and rollback strategy against a disposable DB instance.
- Limit pool size per service instance against the total database connection budget.

## CRUD mapping

`GetRecord` → typed key, optional entity, storage error. `GetList` → structured filter/sort/page object, validated bounds, deterministic result order. `Process` → enum with Insert/Edit/Delete; map each arm to a transaction or direct command and return a typed result. This is a convention, not a mandatory service/repository layering choice.

## Primary documentation

- SQLx: https://docs.rs/sqlx/latest/sqlx/ and https://docs.rs/sqlx-sqlserver/latest/sqlx_sqlserver/
- Diesel: https://diesel.rs/guides/getting-started
- SeaORM: https://www.sea-ql.org/SeaORM/docs/install-and-config/database-and-async-runtime/ and https://www.sea-ql.org/docs/sea-orm-x/sea_orm/
- Tiberius: https://docs.rs/tiberius/latest/tiberius/
