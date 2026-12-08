# Grant

This repository builds one package for Laravel (PHP), Laravel Rust, and Laravel Go. Each language owns a folder under `src`, and the root holds only what they share. Keep each package focused, idiomatic, and easy to install, test, and maintain.

## Layout

- `src/php`, `src/rust`, `src/go`: each language's code, tests, README, and tool configuration. `src/php` also holds `config` and `stubs`.
- `database/migrations/{php,rust,go}`: each language's migration for the shared `role_assignments` table. `database/migrations/go` is a Go package named `migrations`.
- `spec/SPEC.md`: the settings, tables, and behavior every package implements.
- Manifests: `composer.json`, `Cargo.toml` (its `[lib]`, `[[test]]`, `build`, and `include` point into `src/rust` and `database/migrations/rust`), and `go.mod` with `go.work`. `go.work` keeps Go from reading Composer's `vendor/` as Go vendoring.
- `testbench.yaml` and `workbench` stay in the root because Testbench only looks there.
- Change behavior in every language and in `spec/SPEC.md` together.

## Package Conventions

- Use Laravel-native package APIs and the existing service provider shape before adding abstractions.
- Keep package names, namespaces, Composer metadata, publish tags, documentation, and examples aligned with `shipfastlabs/grant`.
- Add only the files and dependencies needed for the package behavior being implemented.
- Prefer explicit Laravel package code over helper abstractions unless the extension point is real.
- Keep tests focused on observable package behavior through public APIs, service provider wiring, commands, routes, published resources, and documentation promises.

## PHP Commands

- Full validation: `composer test`
- Formatting check: `composer test:lint`
- Static analysis: `composer test:types`
- Type coverage: `composer test:type-coverage`
- Refactor check: `composer test:refactor`
- Pest tests: `composer test:unit`
- Workbench build: `composer build`
- Workbench server: `composer serve`

## Rust Commands

- `cargo fmt --check`
- `rustfmt --check --edition 2024 --config-path src/rust/rustfmt.toml database/migrations/rust/*.rs`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## Go Commands

- `test -z "$(gofmt -l $(go list -f '{{.Dir}}' ./...))"`
- `go vet ./...`
- `go test -race ./...`

## Local Skills

- `package-rust`: use when changing the Laravel Rust package in `src/rust`, its migrations, or `Cargo.toml`.
- `package-go`: use when changing the Laravel Go package in `src/go`, its migrations, or `go.mod`.
- `package-scaffold`: use when adding package capabilities or wiring them through the service provider, including commands, migrations, routes, config, views, translations, assets, middleware, publish tags, workbench files, and console-only behavior.
- `package-testing`: use when adding or changing package tests with Pest 4/5 and Orchestra Testbench.
- `package-release`: use when preparing changelog, release notes, tags, or GitHub release workflow changes.
- `package-compatibility`: use when reviewing code, dependencies, or CI against the PHP and Laravel support matrix.
- `package-generate-skill`: use when updating the bundled Boost skill from the package implementation, README, and examples.
