<p align="center">
    <img src="../../art/og.png" alt="Grant: minimal enum-first roles and permissions">
</p>

## Introduction

Grant gives your Go app roles and permissions with almost nothing to learn. Permissions are a string type. Roles are a string type. Only the assignments live in the database:

```go
g.Grant(ctx, "1", Editor, nil)

g.Can(ctx, "1", EditPosts, nil) // true, nil
```

This is the Go port of [Grant for Laravel](../php/README.md). It shares the same `role_assignments` table, so PHP and Go apps can read and write the same roles. The core is framework-agnostic, so you can call it from any HTTP handler or middleware.

> [!NOTE]
> The Go port is pre-1.0. Expect the API to change.

## Installation

Grant requires Go 1.24+.

```shell
go get github.com/shipfastlabs/grant/src/go
```

```go
import grant "github.com/shipfastlabs/grant/src/go"
```

Create the `role_assignments` table from [`spec/schema.sql`](../../spec/schema.sql), or reuse the one your Laravel app already migrated.

## Quick Start

### Define permissions

A permission is a string type with `Value` and `DeniedMessage` methods. Each constant's value is the ability name stored and checked.

```go
type Permission string

const (
	EditPosts   Permission = "edit-posts"
	DeletePosts Permission = "delete-posts"
	ViewReports Permission = "view-reports"
)

func (p Permission) Value() string         { return string(p) }
func (p Permission) DeniedMessage() string { return "You are not allowed to do that." }
```

### Define roles

A role is a string type with `Value` and `Permissions` methods, listing the permissions it holds.

```go
type Role string

const (
	Admin  Role = "admin"
	Editor Role = "editor"
	Viewer Role = "viewer"
)

func (r Role) Value() string { return string(r) }

func (r Role) Permissions() []Permission {
	switch r {
	case Admin:
		return []Permission{EditPosts, DeletePosts, ViewReports}
	case Editor:
		return []Permission{EditPosts, DeletePosts}
	case Viewer:
		return []Permission{ViewReports}
	}
	return nil
}
```

> [!NOTE]
> Roles are for assigning, permissions are for checking. If you need to gate on a role, give it a permission.

Since `Permissions` returns a slice, one role can build on another:

```go
case Editor:
	return append([]Permission{EditPosts}, Viewer.Permissions()...)
```

### Create a Grant

Grant needs a store and a `Parse` function that turns a stored value back into a role:

```go
func parseRole(value string) (Role, bool) {
	r := Role(value)
	return r, slices.Contains([]Role{Admin, Editor, Viewer}, r)
}

g := &grant.Grant[Role, Permission]{
	Store: &grant.MemoryStore{},
	Parse: parseRole,
}
```

Swap `MemoryStore` for your own database store. See [Storage](#storage).

### Assign roles

Every method takes a `context.Context` and returns an `error`.

```go
g.Grant(ctx, "1", Editor, nil)
g.Revoke(ctx, "1", Editor, nil)
g.SyncRoles(ctx, "1", []Role{Editor, Viewer}, nil)

g.HasRole(ctx, "1", Admin, nil)
g.Roles(ctx, "1", nil)       // []Role
g.Permissions(ctx, "1", nil) // []Permission
```

`Grant` is idempotent. `SyncRoles` makes the given roles the exact set the user holds.

### Check permissions

```go
ok, err := g.Can(ctx, "1", EditPosts, nil)

err = g.Authorize(ctx, "1", DeletePosts, nil)
```

`Authorize` returns a `*grant.DeniedError` carrying the ability name and the permission's `DeniedMessage`:

```go
var denied *grant.DeniedError
if errors.As(g.Authorize(ctx, "1", DeletePosts, nil), &denied) {
	http.Error(w, denied.Message, http.StatusForbidden) // You are not allowed to do that.
}
```

## Scoped Roles

Pass a `*grant.Scope` as `on` to scope a role to a team, project, or anything else. `Kind` and `ID` map to `scopeable_type` and `scopeable_id`:

```go
team := &grant.Scope{Kind: `App\Models\Team`, ID: "5"}

g.Grant(ctx, "1", Admin, team)
g.Revoke(ctx, "1", Admin, team)
g.SyncRoles(ctx, "1", []Role{Admin}, team)

g.Roles(ctx, "1", team)
g.Permissions(ctx, "1", team)

g.Can(ctx, "1", EditPosts, team)
```

A scoped check also includes the user's global roles, so it never grants less than an unscoped check. `SyncRoles` only touches the scope you pass.

To share rows with a Laravel app, use the same morph class (or morph map alias) as `Kind`.

## Super Admins

Pick one role to pass every check:

```go
admin := Admin
g.SuperAdmin = &admin
```

Leave it `nil` to turn the bypass off. Only a globally granted role bypasses checks. The same role granted on a scope behaves like any other role.

## Renaming and Removing Roles

Only a role's value is stored. Changing a role's value or deleting a constant leaves orphaned rows. `Parse` returns `false` for them, so Grant ignores them and those users quietly lose the role.

## Storage

Grant reads and writes assignments through the `Store` interface. Implement it for your database:

```go
type Store interface {
	Assignments(ctx context.Context, userID string) ([]grant.Assignment, error)
	Insert(ctx context.Context, a grant.Assignment) error
	Delete(ctx context.Context, a grant.Assignment) error
}
```

An `Assignment` is one row: `UserID`, `Role`, and a `*Scope` (`nil` is unscoped). `Insert` must ignore duplicates, for example with `ON CONFLICT DO NOTHING`. The schema lives in [`spec/schema.sql`](../../spec/schema.sql).

`MemoryStore` is safe for concurrent use.

## Testing

`MemoryStore` keeps assignments in memory, so tests need no database:

```go
func TestEditorsCanEditPosts(t *testing.T) {
	g := &grant.Grant[Role, Permission]{Store: &grant.MemoryStore{}, Parse: parseRole}
	g.Grant(context.Background(), "1", Editor, nil)

	if ok, _ := g.Can(context.Background(), "1", EditPosts, nil); !ok {
		t.Fatal("editors should edit posts")
	}
}
```

## Releasing

The module lives in a subfolder, so release tags are prefixed: `src/go/v0.1.0`.

## Contributing

```shell
gofmt -l .
go vet ./...
go test -race ./...
```

Please read the [contribution guide](../../CONTRIBUTING.md) first. For security issues, see the [security policy](../../SECURITY.md).

## Credits

Grant is maintained by [Shipfastlabs](https://shipfastlabs.com) and released under the [MIT license](../../LICENSE.md).
