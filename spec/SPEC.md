# Grant

Every package (`src/php`, `src/rust`, `src/go`) implements this spec.

## Settings

| Setting | PHP | Rust | Go | Default |
| --- | --- | --- | --- | --- |
| Super admin role | `grant.super_admin` | `GRANT_SUPER_ADMIN` | `Config.SuperAdmin` | none |

## Database

| Table | Columns |
| --- | --- |
| `role_assignments` | `id`, `user_id` (foreign key to `users.id`, cascade on delete), `role`, `scopeable_type` (nullable), `scopeable_id` (nullable), unique on `user_id`, `role`, `scopeable_type`, `scopeable_id` |

Every package reads and writes the same table, so one database can serve applications in any language.

## Behavior

- Permissions are a string-valued enum. Each has a denied message.
- Roles are a string-valued enum. Each lists its permissions.
- Only assignments are stored, in `role_assignments`. A null scope means unscoped.
- `grant(user, role, on?)` is idempotent. `revoke` removes it.
- `syncRoles(user, roles, on?)` makes `roles` the exact set for that scope only. Other scopes are untouched.
- `roles(user, on?)` returns roles held exactly in that scope (none = unscoped). Unknown stored values are skipped.
- `permissions(user, on?)` = unscoped roles' permissions + (if `on`) that scope's, de-duplicated, in order.
- `can(user, permission, on?)`: true if a super admin role is set and the user holds it unscoped; otherwise permission ∈ `permissions(user, on)`.
- `authorize` fails with the permission's denied message.
