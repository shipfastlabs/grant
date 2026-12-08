# Testing the Rust Package

Prove package behavior with `#[laravel::test]` integration tests that boot an application with the package installed.

## Workflow

1. Write the smallest failing test for the behavior, then make the smallest change that passes it.
2. Test observable behavior through `HasRoles`, `laravel::auth` policies, and the database.
3. Iterate with `cargo test <name>`, and run every check in `package-rust` before finishing.

## Where Tests Go

- `src/rust/tests/common/mod.rs`: test enums, a `User`, and `configure()`, which builds an application with the package, in-memory SQLite, and the test migrations.
- `src/rust/tests/database/migrations/`: test-only migrations, such as `users`.
- `src/rust/tests/has_roles.rs` and `src/rust/tests/policy.rs`: the tests. Each file has a `[[test]]` entry in `Cargo.toml`.

## Anti-Patterns

- Asserting on a value the test itself constructed.
- Testing private modules instead of the crate's public API.
- Enabling test-only `laravel-rust` features in `[dependencies]`.
