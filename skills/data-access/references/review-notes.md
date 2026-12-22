# Persistence implementation notes

## Typed query inputs

Keep query behavior typed and bounded:

```rust
pub enum RecordSort { CreatedAtAscending, CreatedAtDescending }
pub struct RecordListQuery {
    pub owner_id: UserId,
    pub sort: RecordSort,
    pub limit: u16,
    pub after: Option<RecordCursor>,
}
```

Validate `limit` at the boundary. `owner_id` should come from an authorized identity/resource policy, not be trusted merely because the client supplied it. Use a deterministic unique sort key for pagination.

## SQL rules

Use bound parameters for values. Map `RecordSort` to a fixed allow-listed SQL ordering clause. Never append arbitrary client text to SQL. Keep transactions short and make unique/FK/not-found/deadlock/timeout behavior explicit. Test against the actual engine because SQL dialect and transaction semantics differ.

See the [SQLx bound query example](../../../references/code-examples/sqlx-query/README.md) and [database selection guide](../../../references/decision-guides/database-selection.md).
