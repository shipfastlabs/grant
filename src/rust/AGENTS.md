# Grant for Laravel for Rust

A Laravel for Rust package: a library crate (`shipfastlabs-grant`, imported as `grant`) that an application installs with `cargo add shipfastlabs-grant` and activates by adding `grant::GrantServiceProvider` in its `src/app.rs`. The package guide is https://laravel.com/rust/docs/packages. The framework's docs for the exact version this crate uses are in Cargo's registry at `~/.cargo/registry/src/*/laravel-rust-<version>/docs/`; read those instead of answering from memory, because the framework is young and changes between minor versions.

Behavior must match the PHP package in `../php` and `../../spec/SPEC.md`.

## Layout

- `src/lib.rs`: only `mod` declarations, public exports, and the `Ability`, `Role`, and `Scope` types. Declare every new module here.
- `src/provider.rs`: `GrantServiceProvider`. It only registers the package's parts; logic goes in the modules below.
- `src/config.rs`: `GrantConfig`, read from `GRANT_*` environment variables.
- `src/has_roles.rs`: the `HasRoles` trait applications call on their users.
- `src/assignments.rs`: every query against `role_assignments`.
- `database/migrations/`: migrations, embedded by `laravel::db::migrations!` in `src/provider.rs`.

## Rules

- Keep `laravel-rust` at `default-features = false` in `[dependencies]` and enable only the features the package's own code uses. Features only tests need go in `[dev-dependencies]`.
- Prefix environment variables and command names with `grant`. The `role_assignments` table keeps the PHP package's name so PHP and Rust apps can share one database.
- An application's own configuration overrides the package's. Design defaults to be overridden.
- Every file an application compiles must be listed in `include` in `Cargo.toml`.
- Follow the PHP package's comment style: no prose comments.

## Tests

Tests live in `tests/` and use `#[laravel::test]` against in-memory SQLite with `refresh_database`. Shared helpers live in `tests/common/mod.rs`, and test-only migrations (such as `users`) in `tests/database/migrations/`.

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Releasing

1. Choose the version with Cargo's semver rules for 0.x crates: a breaking change to the public API, a renamed environment variable, or a changed migration bumps the minor version; anything else bumps the patch version.
2. Run the checks above.
3. Run `cargo package --list` and check that it lists `Cargo.toml`, `README.md`, `LICENSE.md`, `build.rs`, every file in `src/`, and every file in `database/migrations/`.
4. Commit the version bump, then ask before running `cargo publish` and pushing a `rust-v<version>` tag. A published version can't be replaced, only yanked.
