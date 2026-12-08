---
name: package-rust
description: "Use this skill when changing the Laravel Rust package: code in src/rust, its migrations in database/migrations/rust, the root Cargo.toml, tests, or checks. Do not use for the packages in other languages."
license: MIT
metadata:
  author: shipfastlabs
---

# Package Rust

## Primary Goal

Keep the `shipfastlabs-grant` crate (imported as `grant`) a small, idiomatic Laravel Rust package that behaves as `spec/SPEC.md` says and stays in step with the PHP and Go packages.

## Workflow

1. Read `spec/SPEC.md`. If the change alters behavior, settings, or tables, update the spec and note which other languages need the same change.
2. Read the framework docs for the installed version in `~/.cargo/registry/src/*/laravel-rust-<version>/docs/` (start with `packages.md`) instead of answering from memory; the framework changes between minor versions.
3. Put each kind of code where *Where Things Go* says, and declare every new module in `src/rust/src/lib.rs`.
4. Test it as `references/testing.md` describes, then run the checks below from the repository root, where `Cargo.toml` lives.

## Where Things Go

- `src/rust/src/lib.rs`: `mod` declarations, public exports, and the `Ability`, `Role`, and `Scope` types.
- `src/rust/src/provider.rs`: `GrantServiceProvider`. It only registers the package's parts.
- `src/rust/src/config.rs`: `GrantConfig`, a `#[derive(Section)]` read from `GRANT_*` variables and loaded by `config.discover`.
- `src/rust/src/has_roles.rs`: the `HasRoles` trait applications call on their users.
- `src/rust/src/assignments.rs`: every query against `role_assignments`.
- `database/migrations/rust/`: one `migrate` function per timestamped file, embedded by `laravel::db::migrations!`.
- `src/rust/tests/`: integration tests. A new test file needs its own `[[test]]` entry in `Cargo.toml`.
- `src/rust/rustfmt.toml` and `[lints]` in `Cargo.toml`: formatter and lint configuration.

## Rules

- Keep `laravel-rust` at `default-features = false` in `[dependencies]`. Features only tests need go in `[dev-dependencies]`.
- Prefix environment variables and command names with `grant`. Keep the `role_assignments` table name so every language can share one database.
- List every file an application compiles in `include` in `Cargo.toml`, with a leading `/`.
- Never call `dbg!`, `todo!`, `unimplemented!`, `std::process::exit`, or `println!`; the `[lints]` table rejects them.
- Follow the PHP package's comment style: no prose comments.
- Never edit or rename a released migration. Change a released table with a new migration.

## Checks

```shell
cargo fmt --check
rustfmt --check --edition 2024 --config-path src/rust/rustfmt.toml database/migrations/rust/*.rs
cargo clippy --all-targets -- -D warnings
cargo test
cargo package --allow-dirty --features laravel-rust/database-sqlite
```

`cargo fmt` only formats files reachable through `mod` declarations, so migrations are checked with `rustfmt` directly.

## Releasing

1. Bump the minor version for a breaking API change, a renamed environment variable, or a changed migration; otherwise bump the patch version.
2. Run the checks and confirm `cargo package --list` lists `src/rust/src`, `src/rust/build.rs`, `src/rust/README.md`, `database/migrations/rust`, `Cargo.toml`, and `LICENSE.md`.
3. Ask before running `cargo publish`. A published version can't be replaced, only yanked.

## References

- https://laravel.com/rust/docs/packages
- `spec/SPEC.md`
- `Cargo.toml`
- `references/testing.md`
