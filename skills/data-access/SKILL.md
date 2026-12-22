---
name: data-access
description: Use when selecting a database driver or ORM, implementing SQL access, CRUD, transactions, migrations, or connection pooling.
---

# Data access and persistence

## Select for the actual database and query model

- **SQLx:** async, SQL-first, compile-time query checking when configured with a schema/database or offline metadata. Strong fit for explicit SQL and supported Postgres/MySQL/SQLite backends. Dynamic query construction and runtime configuration need careful validation. SQL Server is not equivalent to the ordinary SQLx backend feature set: a separately versioned `sqlx-sqlserver` package exists; verify its current status and integration before adopting it.
- **Diesel:** typed query DSL and compile-time query construction; synchronous core workflow, with async integration choices. Official getting-started docs list PostgreSQL, SQLite, and MySQL/MariaDB support; do not assume SQL Server support. Good fit when typed query composition and Diesel conventions suit the team.
- **SeaORM:** async ORM with entity-oriented modeling and SQLx-backed common Postgres/MySQL/SQLite options. Its MSSQL support/availability is documented separately from the standard open-source database/runtime list; verify edition, licensing/commercial availability, and version before selecting it.
- **Tiberius:** Rust SQL Server/TDS client, async and runtime-compatible; appropriate when SQL Server is a hard requirement and a direct driver is preferred. It is not a drop-in ORM equivalent to Diesel/SeaORM.

See [database decision guide](../../references/decision-guides/database-selection.md) for distinctions and current source links. Never select a library only by name recognition. Verify current release, MSRV, maintenance, features, runtime, licensing, pooling, migration, and database-version compatibility.

## CRUD shape

Adapt the requested conventions into Rust domain operations:

- `get_record(id)` retrieves an optional single entity; distinguish not-found from storage failure.
- `get_list(query)` accepts typed filters, sort order, page size, and cursor/offset policy. Clamp or reject unreasonable page sizes and use a deterministic sort with a unique tie-breaker.
- `process(command)` accepts a typed enum such as `ProcessCommand::{Insert, Edit, Delete}`. Validate transitions and map each variant explicitly. Avoid magic operation characters/strings.

The std-only fixture in [domain CRUD](../../references/code-examples/domain-crud/README.md) implements an in-memory service boundary and tests. It is illustrative architecture, not a mandate to use a repository trait in every application.

## Operational rules

Use bound/parameterized queries for values. Never concatenate untrusted input into SQL; allow-list dynamic identifiers such as sort columns. Keep transactions scoped and short; do not hold a DB transaction across unrelated network calls. Acquire connections late and return them promptly. Configure pool sizes/timeouts based on database capacity and workload. Put schema changes in reviewed migrations. Handle unique/FK/deadlock/timeout errors deliberately. Avoid N+1 queries and unbounded result sets. Use `RETURNING` or equivalent only where supported by the target backend/version.

See [SQLx query example](../../references/code-examples/sqlx-query/README.md).
