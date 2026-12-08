<p align="center">
    <img src="../../art/og.png" alt="Grant: minimal enum-first roles and permissions">
</p>

## Introduction

Grant gives your [Laravel Rust](https://laravel.com/rust) app roles and permissions with almost nothing to learn. Permissions are an enum. Roles are an enum. Only the assignments live in the database, and every check plugs into Laravel's policies:

```rust
user.grant(Role::Editor).await?;

user.has_permission(Permission::EditPosts).await?; // true
```

This is the Rust port of [Grant for Laravel](../php/README.md). It uses the same `role_assignments` table, so PHP and Rust apps can share one database.

> [!NOTE]
> Laravel Rust is pre-1.0, and so is this package. Expect the API to change.

## Installation

Grant requires Rust 1.99+ and `laravel-rust` 0.2.

```shell
cargo add shipfastlabs-grant
```

The crate's library is named `grant`. Register the service provider in `src/app.rs`:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(grant::GrantServiceProvider);
    })
```

The provider adds the `role_assignments` migration, so run it with the rest of your migrations:

```shell
laravel migrate
```

Grant works with any user that implements `Authenticatable` with an `i64` ID, which is what `laravel new --rust` generates.

## Quick Start

### Define permissions

A permission is a fieldless enum that implements `Ability`. `value` is the ability name stored and checked, and `Role` names your role enum.

```rust
use grant::Ability;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Permission {
    EditPosts,
    DeletePosts,
    ViewReports,
}

impl Ability for Permission {
    type Role = Role;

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
pub enum Role {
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

### Assign roles

Import the `HasRoles` trait, and every user gets these methods:

```rust
use grant::HasRoles;

user.grant(Role::Editor).await?;
user.revoke(Role::Editor).await?;
user.sync_roles([Role::Editor, Role::Viewer]).await?;

user.has_role(Role::Admin).await?;
user.roles::<Role>().await?;       // Vec<Role>
user.permissions::<Role>().await?; // Vec<Permission>
```

`grant` is idempotent. `sync_roles` makes the given roles the exact set the user holds.

### Check permissions

```rust
user.has_permission(Permission::EditPosts).await?; // bool

user.access(Permission::DeletePosts).await?; // laravel::auth::Access
```

`access` returns `Access::allow()`, or `Access::deny(..)` with the permission's `denied_message`, so it drops straight into a policy:

```rust
use grant::HasRoles;
use laravel::auth::{Access, policy};

#[policy]
impl PostPolicy {
    pub async fn update(user: &User, _post: &Post) -> laravel::Result<Access> {
        user.access(Permission::EditPosts).await
    }
}
```

Then authorize as usual:

```rust
pub async fn update(user: Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    // ...
}
```

## Scoped Roles

Pass a `Scope` to the `_on` methods to scope a role to a team, project, or anything else. `kind` and `id` map to `scopeable_type` and `scopeable_id`:

```rust
use grant::Scope;

let team = Scope::new("App\\Models\\Team", 5);

user.grant_on(Role::Admin, &team).await?;
user.revoke_on(Role::Admin, &team).await?;
user.sync_roles_on([Role::Admin], &team).await?;

user.roles_on::<Role>(&team).await?;
user.permissions_on::<Role>(&team).await?;

user.has_permission_on(Permission::EditPosts, &team).await?;
user.access_on(Permission::EditPosts, &team).await?;
```

A scoped check also includes the user's global roles, so it never grants less than an unscoped check. `sync_roles_on` only touches the scope you pass.

Implement `From<&Team> for Scope` to pass your models directly. To share rows with a PHP app, use the same morph class (or morph map alias) as `kind`.

## Policies

Policies keep owning model-level rules like ownership. Grant supplies the capability, your policy adds the context:

```rust
#[policy]
impl PostPolicy {
    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        if post.user_id != user.id {
            return Ok(Access::deny("You do not own this post."));
        }

        user.access(Permission::EditPosts).await
    }
}
```

## Super Admins

Pick one role to pass every check with `GRANT_SUPER_ADMIN` in your `.env`:

```ini
GRANT_SUPER_ADMIN=admin
```

Or set it in code, in `src/app.rs`:

```rust
use grant::GrantConfig;

Application::configure()
    .with_config(|config, _| {
        config.section_mut::<GrantConfig>().super_admin = Some(Role::Admin.value().to_string());
    })
```

Leave it unset to turn the bypass off. Only a globally granted role bypasses checks. The same role granted on a scope behaves like any other role.

## Configuration

`GrantConfig` has one option:

| Field | Variable | Default |
| --- | --- | --- |
| `super_admin` | `GRANT_SUPER_ADMIN` | None |

## Renaming and Removing Roles

Only a role's value is stored. Renaming a variant needs no data changes. Changing a role's value or deleting a variant leaves orphaned rows. `from_value` returns `None` for them, so Grant ignores them and those users quietly lose the role.

## Testing

Grant reads and writes through `laravel::db`, so your tests' `refresh_database` covers it:

```rust
use grant::HasRoles;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_can_edit_posts(app: Application) -> laravel::Result<()> {
    let user = create!(User { name: "Taylor", email: "taylor@laravel.com", password: "password" }).await?;
    user.grant(Role::Editor).await?;

    assert!(user.has_permission(Permission::EditPosts).await?);

    Ok(())
}
```

## Contributing

```shell
cargo fmt --check
rustfmt --check --edition 2024 --config-path src/rust/rustfmt.toml database/migrations/rust/*.rs
cargo clippy --all-targets -- -D warnings
cargo test
```

Please read the [contribution guide](../../CONTRIBUTING.md) first. For security issues, see the [security policy](../../SECURITY.md).

## Credits

Grant is maintained by [Shipfastlabs](https://shipfastlabs.com) and released under the [MIT license](../../LICENSE.md).
