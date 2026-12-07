<p align="center">
    <img src="../../art/og.png" alt="Grant: minimal enum-first roles and permissions">
</p>

## Introduction

Grant gives your [Laravel for Go](https://laravel.com/go) app roles and permissions with almost nothing to learn. Permissions are a string type. Roles are a string type. Only the assignments live in the database, and every check plugs into Laravel's policies:

```go
g := grant.From[roles.Role, roles.Permission](r)

g.Grant(r, user.ID, roles.Editor)

g.Can(r, user.ID, roles.EditPosts) // true, nil
```

This is the Go port of [Grant for Laravel](../php/README.md). It uses the same `role_assignments` table, so PHP and Go apps can share one database.

> [!NOTE]
> Laravel for Go is pre-1.0, and so is this package. Expect the API to change.

## Installation

Grant requires Go 1.27+ and `go.laravel.com` v0.2.

```shell
go get github.com/shipfastlabs/grant/src/go
```

List the package in `bootstrap/app.go`, with your role and permission types:

```go
import (
	grant "github.com/shipfastlabs/grant/src/go"
	laravel "go.laravel.com"

	"app/roles"
)

func Options() laravel.Options {
	return laravel.Options{
		Packages: []laravel.Package{grant.New[roles.Role, roles.Permission]()},
		// ...
	}
}
```

The package adds the `role_assignments` migration, so run it with the rest of your migrations:

```shell
laravel migrate
```

## Quick Start

### Define permissions

A permission is a string type with a `DeniedMessage` method. Each constant's value is the ability name stored and checked.

```go
package roles

type Permission string

const (
	EditPosts   Permission = "edit-posts"
	DeletePosts Permission = "delete-posts"
	ViewReports Permission = "view-reports"
)

func (p Permission) DeniedMessage() string { return "You are not allowed to do that." }
```

### Define roles

A role is a string type with `Permissions` and `Valid` methods. `Permissions` lists what the role holds, and `Valid` reports whether a stored value is still a role.

```go
type Role string

const (
	Admin  Role = "admin"
	Editor Role = "editor"
	Viewer Role = "viewer"
)

func (r Role) Valid() bool { return slices.Contains([]Role{Admin, Editor, Viewer}, r) }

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

### Assign roles

`grant.From` returns the package from any context that carries your application: a request, a command, a job, or a test client's context.

```go
g := grant.From[roles.Role, roles.Permission](r)

g.Grant(r, user.ID, roles.Editor)
g.Revoke(r, user.ID, roles.Editor)
g.SyncRoles(r, user.ID, []roles.Role{roles.Editor, roles.Viewer})

g.HasRole(r, user.ID, roles.Admin)
g.Roles(r, user.ID)       // []roles.Role
g.Permissions(r, user.ID) // []roles.Permission
```

Every method returns an `error`. `Grant` is idempotent. `SyncRoles` makes the given roles the exact set the user holds.

### Check permissions

```go
allowed, err := g.Can(r, user.ID, roles.EditPosts)

err = g.Authorize(r, user.ID, roles.DeletePosts)
```

`Authorize` returns `nil`, or an `auth.Deny` with the permission's `DeniedMessage`, so it drops straight into a policy:

```go
package policies

func UpdatePost(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		return grant.From[roles.Role, roles.Permission](ctx).Authorize(ctx, user.ID, roles.EditPosts)
	}
}
```

Then authorize as usual:

```go
if err := auth.Authorize(r, policies.UpdatePost(&post)); err != nil {
	return web.Fail(err)
}
```

## Scoped Roles

Pass a `grant.Scope` as the last argument to scope a role to a team, project, or anything else. `Kind` and `ID` map to `scopeable_type` and `scopeable_id`:

```go
team := grant.Scope{Kind: `App\Models\Team`, ID: 5}

g.Grant(r, user.ID, roles.Admin, team)
g.Revoke(r, user.ID, roles.Admin, team)
g.SyncRoles(r, user.ID, []roles.Role{roles.Admin}, team)

g.Roles(r, user.ID, team)
g.Permissions(r, user.ID, team)

g.Can(r, user.ID, roles.EditPosts, team)
g.Authorize(r, user.ID, roles.EditPosts, team)
```

A scoped check also includes the user's global roles, so it never grants less than an unscoped check. `SyncRoles` only touches the scope you pass.

To share rows with a PHP app, use the same morph class (or morph map alias) as `Kind`.

## Policies

Policies keep owning model-level rules like ownership. Grant supplies the capability, your policy adds the context:

```go
func UpdatePost(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.ID != post.UserID {
			return auth.Deny("You do not own this post.")
		}

		return grant.From[roles.Role, roles.Permission](ctx).Authorize(ctx, user.ID, roles.EditPosts)
	}
}
```

## Super Admins

Pick one role to pass every check:

```go
grant.New[roles.Role, roles.Permission](func(cfg *grant.Config[roles.Role]) {
	admin := roles.Admin
	cfg.SuperAdmin = &admin
})
```

Leave it unset to turn the bypass off. Only a globally granted role bypasses checks. The same role granted on a scope behaves like any other role.

## Renaming and Removing Roles

Only a role's value is stored. Changing a role's value or deleting a constant leaves orphaned rows. `Valid` returns `false` for them, so Grant ignores them and those users quietly lose the role.

## Testing

Grant reads and writes through `go.laravel.com/db`, so `laraveltest.RefreshDatabase` covers it. Pass the client's context:

```go
func TestEditorsCanEditPosts(t *testing.T) {
	client := laraveltest.New(t, bootstrap.Options(), laraveltest.RefreshDatabase)
	ctx := client.Context()
	g := grant.From[roles.Role, roles.Permission](ctx)

	g.Grant(ctx, 1, roles.Editor)

	if allowed, _ := g.Can(ctx, 1, roles.EditPosts); !allowed {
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
