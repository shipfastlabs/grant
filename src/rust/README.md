# grant (Rust)

Rust port of [shipfastlabs/grant](https://github.com/shipfastlabs/grant). Early 0.x, framework-agnostic core.

```rust
let mut grant = Grant::<Role, _>::new(MemoryStore::new()).with_super_admin(Role::Admin);
grant.grant("1", Role::Editor, None)?;
grant.can("1", Permission::EditPosts, None)?; // true
```

Implement `Ability` on your permission enum, `Role` on your role enum, and `Store` for your database (schema: `../../spec/schema.sql`). See `tests/grant.rs`.
