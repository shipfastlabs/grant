# Testing the Go Package

Prove package behavior with `laraveltest`, which boots an application with the package installed for each test.

## Workflow

1. Write the smallest failing test for the behavior, then make the smallest change that passes it.
2. Test observable behavior through the public API from the external `grant_test` package.
3. Iterate with `go test -race -run <Name> ./src/go/`, and run every check in `package-go` before finishing.

## Where Tests Go

- `src/go/helpers_test.go`: `newApp(t)`, which builds a fresh application with the package, an in-memory SQLite database, and a `users` table.
- `src/go/grant_test.go`: the package's tests.

## Anti-Patterns

- Sharing one application between tests instead of calling `newApp(t)`.
- Testing unexported identifiers from an internal test package.
- Skipping `-race`: Laravel Go serves requests concurrently.
