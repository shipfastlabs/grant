<p align="center">
    <img src="../../art/og.png" alt="Grant: minimal enum-first roles and permissions">
</p>

## Introduction

Grant gives your [Laravel Go](https://laravel.com/go) app roles and permissions with almost nothing to learn. Permissions are a string type. Roles are a string type. Only the assignments live in the database, and every check plugs into Laravel's policies:

```go
user := grant.For(r, u.ID)

user.Grant(roles.Editor)

user.Can(roles.EditPosts) // true, nil
```

This is the Go port of [Grant for Laravel](../php/README.md). It uses the same `role_assignments` table, so PHP and Go apps can share one database.

> [!NOTE]
> Laravel Go is pre-1.0, and so is this package. Expect the API to change.

## Installation

Grant requires Go 1.27+ and `go.laravel.com` v0.2.

```shell
go get github.com/shipfastlabs/grant/src/go
```

List the package in `bootstrap/app.go` with every role your app grants:

```go
import (
	grant "github.com/shipfastlabs/grant/src/go"
	laravel "go.laravel.com"

	"app/roles"
)

func Options() laravel.Options {
	return laravel.Options{
		Packages: []laravel.Package{
			grant.New(grant.Config{
				Roles: []grant.Role{roles.Admin, roles.Editor, roles.Viewer},
			}),
		},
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

A role is a string type with a `Permissions` method that lists the permissions it holds.

```go
type Role string

const (
	Admin  Role = "admin"
	Editor Role = "editor"
	Viewer Role = "viewer"
)

func (r Role) Permissions() []grant.Permission {
	switch r {
	case Admin:
		return []grant.Permission{EditPosts, DeletePosts, ViewReports}
	case Editor:
		return []grant.Permission{EditPosts, DeletePosts}
	case Viewer:
		return []grant.Permission{ViewReports}
	}

	return nil
}
```

> [!NOTE]
> Roles are for assigning, permissions are for checking. If you need to gate on a role, give it a permission.

Since `Permissions` returns a slice, one role can build on another:

```go
case Editor:
	return append([]grant.Permission{EditPosts}, Viewer.Permissions()...)
```

### Assign roles

`grant.For` binds a user to any context that carries your application: a request, a command, a job, or a test client's context.

```go
user := grant.For(r, u.ID)

user.Grant(roles.Editor)
user.Revoke(roles.Editor)
user.SyncRoles(roles.Editor, roles.Viewer)

user.HasRole(roles.Admin)
user.Roles()       // []grant.Role
user.Permissions() // []grant.Permission
```

Every method returns an `error`. `Grant` is idempotent. `SyncRoles` makes the given roles the exact set the user holds.

For your own types instead of the interfaces, use the typed helpers:

```go
grant.RolesOf[roles.Role](user)             // []roles.Role
grant.PermissionsOf[roles.Permission](user) // []roles.Permission
```

### Check permissions

```go
allowed, err := user.Can(roles.EditPosts)

err = user.Authorize(roles.DeletePosts)
```

`Authorize` returns `nil`, or an `auth.Deny` with the permission's `DeniedMessage`, so it drops straight into a policy:

```go
package policies

func UpdatePost(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		return grant.For(ctx, user.ID).Authorize(roles.EditPosts)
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

Call `On` with a `grant.Scope` to scope a role to a team, project, or anything else. `Kind` and `ID` map to `scopeable_type` and `scopeable_id`:

```go
team := grant.Scope{Kind: `App\Models\Team`, ID: 5}

user.On(team).Grant(roles.Admin)
user.On(team).Revoke(roles.Admin)
user.On(team).SyncRoles(roles.Admin)

user.On(team).Roles()
user.On(team).Permissions()

user.On(team).Can(roles.EditPosts)
user.On(team).Authorize(roles.EditPosts)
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

		return grant.For(ctx, user.ID).Authorize(roles.EditPosts)
	}
}
```

## Super Admins

Pick one role to pass every check:

```go
grant.New(grant.Config{
	Roles:      []grant.Role{roles.Admin, roles.Editor, roles.Viewer},
	SuperAdmin: roles.Admin,
})
```

Leave it unset to turn the bypass off. Only a globally granted role bypasses checks. The same role granted on a scope behaves like any other role.

## Renaming and Removing Roles

Only a role's value is stored. Changing a role's value or removing it from `Config.Roles` leaves orphaned rows, which Grant ignores, so those users quietly lose the role.

## Testing

Grant reads and writes through `go.laravel.com/db`, so `laraveltest.RefreshDatabase` covers it. Pass the client's context:

```go
func TestEditorsCanEditPosts(t *testing.T) {
	client := laraveltest.New(t, bootstrap.Options(), laraveltest.RefreshDatabase)
	user := grant.For(client.Context(), 1)

	user.Grant(roles.Editor)

	if allowed, _ := user.Can(roles.EditPosts); !allowed {
		t.Fatal("editors should edit posts")
	}
}
```

## Releasing

The module is the repository root, so release tags are plain: `v0.1.0`.

## Contributing

```shell
test -z "$(gofmt -l $(go list -f '{{.Dir}}' ./...))"
go vet ./...
go test -race ./...
```

Please read the [contribution guide](../../CONTRIBUTING.md) first. For security issues, see the [security policy](../../SECURITY.md).

## Credits

Grant is maintained by [Shipfastlabs](https://shipfastlabs.com) and released under the [MIT license](../../LICENSE.md).
