---
name: package-go
description: "Use this skill when changing the Laravel Go package: code in src/go, its migrations in database/migrations/go, the root go.mod, tests, or checks. Do not use for the packages in other languages."
license: MIT
metadata:
  author: shipfastlabs
---

# Package Go

## Primary Goal

Keep the `github.com/shipfastlabs/grant/src/go` package a small, idiomatic Laravel Go package that behaves as `spec/SPEC.md` says and stays in step with the PHP and Rust packages.

## Workflow

1. Read `spec/SPEC.md`. If the change alters behavior, settings, or tables, update the spec and note which other languages need the same change.
2. Read the framework docs for the installed version in `$(go env GOMODCACHE)/go.laravel.com@<version>/docs/` (start with `packages.md`) instead of answering from memory.
3. Put each kind of code where *Where Things Go* says.
4. Test it as `references/testing.md` describes, then run the checks below from the repository root, where `go.mod` lives.

## Where Things Go

- `src/go/grant.go`: `Package`, `New`, and `Register`, plus the fluent `Grantee` handle from `For(ctx, userID)`.
- `src/go/assignments.go`: every query against `role_assignments`.
- `database/migrations/go/`: package `migrations`, one file per migration, each listed in `migrations.All` and registered in `Register`.
- `src/go/helpers_test.go`: `newApp`, which builds a fresh application with the package installed for each test.

## Rules

- Assign settings and lists in `Register` instead of appending. Laravel may call it more than once.
- Keep the `role_assignments` table name so every language can share one database.
- Keep `go.work` in the root: without it, Go reads Composer's `vendor/` as Go vendoring and refuses to build.
- Never call `fmt.Print*`, `os.Exit`, or `os.Getenv`. Return errors and read settings from `app.Env()`.
- Follow the PHP package's comment style: no prose comments.
- Never edit or rename a released migration. Change a released table with a new migration.

## Checks

```shell
test -z "$(gofmt -l $(go list -f '{{.Dir}}' ./...))"
go vet ./...
go test -race ./...
```

## Releasing

The module is the repository root, so tags are plain `vX.Y.Z`. Run the checks, then ask before pushing a tag.

## References

- https://laravel.com/go/docs/packages
- `spec/SPEC.md`
- `go.mod`
- `references/testing.md`
