<p align="center">
    <img src="../../art/og.png" alt="Grant: minimal enum-first roles and permissions">
</p>

## Introduction

Grant gives your Rust app roles and permissions with almost nothing to learn. Permissions are an enum. Roles are an enum. Only the assignments live in the database:

```rust
grant.grant("1", Role::Editor, None)?;

grant.can("1", Permission::EditPosts, None)?; // true
```

This is the Rust port of [Grant for Laravel](../php/README.md). It shares the same `role_assignments` table, so PHP and Rust apps can read and write the same roles. The core is framework-agnostic, so you can call it from a [Laravel for Rust](https://laravel.com/rust) handler, an Axum extractor, or anywhere else.

> [!NOTE]
> The Rust port is pre-1.0. Expect the API to change.

## Installation

```toml
[dependencies]
grant = { git = "https://github.com/shipfastlabs/grant" }
```

Create the `role_assignments` table from [`spec/schema.sql`](../../spec/schema.sql), or reuse the one your Laravel app already migrated.

## Quick Start

### Define permissions

A permission is a fieldless enum that implements `Ability`. `value` is the ability name stored and checked.

```rust
use grant::Ability;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Permission {
    EditPosts,
    DeletePosts,
    ViewReports,
}

impl Ability for Permission {
    fn value(&self) -> &'static str {
        match self {
            Self::EditPosts => "edit-posts",
            Self::DeletePosts => "delete-posts",
            Self::ViewReports => "view-reports",
        }
    }

    fn denied_message(&self) -> String {
        "You are not allowed to do that.".to_string()
    }
}
```

`denied_message` is optional and defaults to `This action is unauthorized.`

### Define roles

A role is a fieldless enum that implements `Role` and lists the permissions it holds.

```rust
use grant::Role as RoleContract;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Role {
    Admin,
    Editor,
    Viewer,
}

impl RoleContract for Role {
    type Permission = Permission;

    fn value(&self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Editor => "editor",
            Self::Viewer => "viewer",
        }
    }

    fn from_value(value: &str) -> Option<Self> {
        match value {
            "admin" => Some(Self::Admin),
            "editor" => Some(Self::Editor),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    fn permissions(&self) -> Vec<Permission> {
        match self {
            Self::Admin => vec![Permission::EditPosts, Permission::DeletePosts, Permission::ViewReports],
            Self::Editor => vec![Permission::EditPosts, Permission::DeletePosts],
            Self::Viewer => vec![Permission::ViewReports],
        }
    }
}
```

> [!NOTE]
> Roles are for assigning, permissions are for checking. If you need to gate on a role, give it a permission.

Since `permissions` returns a `Vec`, one role can build on another:

```rust
Self::Editor => {
    let mut permissions = vec![Permission::EditPosts];
    permissions.extend(Self::Viewer.permissions());
    permissions
}
```

### Create a Grant

```rust
use grant::{Grant, MemoryStore};

let mut grant = Grant::<Role, _>::new(MemoryStore::new());
```

Swap `MemoryStore` for your own database store. See [Storage](#storage).

### Assign roles

```rust
grant.grant("1", Role::Editor, None)?;
grant.revoke("1", Role::Editor, None)?;
grant.sync_roles("1", [Role::Editor, Role::Viewer], None)?;

grant.has_role("1", Role::Admin, None)?;
grant.roles("1", None)?;       // Vec<Role>
grant.permissions("1", None)?; // Vec<Permission>
```

`grant` is idempotent. `sync_roles` makes the given roles the exact set the user holds.

### Check permissions

```rust
grant.can("1", Permission::EditPosts, None)?; // bool

grant.authorize("1", Permission::DeletePosts, None)?; // Result<(), Denied>
```

`authorize` returns `Err(Denied)` carrying the ability name and the permission's `denied_message`:

```rust
if let Err(denied) = grant.authorize("1", Permission::DeletePosts, None)? {
    println!("{}: {}", denied.ability, denied); // delete-posts: You are not allowed to do that.
}
```

## Scoped Roles

Pass a `Scope` as `on` to scope a role to a team, project, or anything else. `kind` and `id` map to `scopeable_type` and `scopeable_id`:

```rust
use grant::Scope;

let team = Scope::new("App\\Models\\Team", 5);

grant.grant("1", Role::Admin, Some(&team))?;
grant.revoke("1", Role::Admin, Some(&team))?;
grant.sync_roles("1", [Role::Admin], Some(&team))?;

grant.roles("1", Some(&team))?;
grant.permissions("1", Some(&team))?;

grant.can("1", Permission::EditPosts, Some(&team))?;
```

A scoped check also includes the user's global roles, so it never grants less than an unscoped check. `sync_roles` only touches the scope you pass.

To share rows with a Laravel app, use the same morph class (or morph map alias) as `kind`.

## Super Admins

Pick one role to pass every check:

```rust
let grant = Grant::<Role, _>::new(store).with_super_admin(Role::Admin);
```

Only a globally granted role bypasses checks. The same role granted on a scope behaves like any other role.

## Renaming and Removing Roles

Only a role's value is stored. Renaming a variant needs no data changes. Changing a role's value or deleting a variant leaves orphaned rows. `from_value` returns `None` for them, so Grant ignores them and those users quietly lose the role.

## Storage

Grant reads and writes assignments through the `Store` trait. Implement it for your database:

```rust
use grant::{Assignment, Store};

impl Store for PgStore {
    type Error = sqlx::Error;

    fn assignments(&self, user_id: &str) -> Result<Vec<Assignment>, Self::Error> {
        // SELECT role, scopeable_type, scopeable_id FROM role_assignments WHERE user_id = $1
    }

    fn insert(&mut self, assignment: Assignment) -> Result<(), Self::Error> {
        // INSERT ... ON CONFLICT DO NOTHING
    }

    fn delete(&mut self, assignment: &Assignment) -> Result<(), Self::Error> {
        // DELETE FROM role_assignments WHERE user_id = $1 AND role = $2 AND scopeable_* match
    }
}
```

An `Assignment` is one row: `user_id`, `role`, and an optional `Scope`. `insert` must ignore duplicates. The schema lives in [`spec/schema.sql`](../../spec/schema.sql).

## Testing

`MemoryStore` keeps assignments in memory, so tests need no database:

```rust
#[test]
fn editors_can_edit_posts() {
    let mut grant = Grant::<Role, _>::new(MemoryStore::new());
    grant.grant("1", Role::Editor, None).unwrap();

    assert!(grant.can("1", Permission::EditPosts, None).unwrap());
    assert!(!grant.can("2", Permission::EditPosts, None).unwrap());
}
```

## Contributing

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Please read the [contribution guide](../../CONTRIBUTING.md) first. For security issues, see the [security policy](../../SECURITY.md).

## Credits

Grant is maintained by [Shipfastlabs](https://shipfastlabs.com) and released under the [MIT license](../../LICENSE.md).
