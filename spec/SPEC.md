# Grant behavior spec

Every port (PHP at the repo root, `rust/`, `go/`) implements this.

- **Permissions** are a string-valued enum. Each has a `deniedMessage`.
- **Roles** are a string-valued enum. Each lists its permissions.
- Only **assignments** are stored, in `role_assignments` (see `schema.sql`).
- `grant(user, role, on?)` is idempotent. `revoke` removes it.
- `syncRoles(user, roles, on?)` makes `roles` the exact set for that scope only. Other scopes are untouched.
- `roles(user, on?)` returns roles held exactly in that scope (none = unscoped). Unknown stored values are skipped.
- `permissions(user, on?)` = unscoped roles' permissions + (if `on`) that scope's, de-duplicated, in order.
- `can(user, permission, on?)`: true if a `superAdmin` role is set and the user holds it unscoped; otherwise permission ∈ `permissions(user, on)`.
- `authorize` fails with the permission's denied message.
