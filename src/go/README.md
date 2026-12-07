# grant (Go)

Go port of [shipfastlabs/grant](https://github.com/shipfastlabs/grant). Early v0, framework-agnostic core.

```go
g := &grant.Grant[Role, Permission]{Store: &grant.MemoryStore{}, Parse: parseRole}
g.Grant(ctx, "1", Editor, nil)
ok, _ := g.Can(ctx, "1", EditPosts, nil) // true
```

Define `Permission` and `Role` string types with `Value()`, `DeniedMessage()` / `Permissions()`, and implement `Store` for your database (schema: `../../spec/schema.sql`). See `grant_test.go`. Tag releases `src/go/vX.Y.Z`.
