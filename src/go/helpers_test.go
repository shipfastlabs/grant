package grant_test

import (
	"context"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/schema"

	grant "github.com/shipfastlabs/grant/src/go"
)

type Permission string

const (
	EditPosts   Permission = "edit-posts"
	DeletePosts Permission = "delete-posts"
	ViewReports Permission = "view-reports"
)

func (p Permission) DeniedMessage() string { return "You may not " + string(p) + "." }

type Role string

const (
	Admin  Role = "admin"
	Editor Role = "editor"
	Viewer Role = "viewer"
)

func (r Role) Valid() bool { return slices.Contains([]Role{Admin, Editor, Viewer}, r) }

func (r Role) Permissions() []Permission {
	switch r {
	case Editor:
		return append([]Permission{EditPosts, DeletePosts}, Viewer.Permissions()...)
	case Viewer:
		return []Permission{ViewReports}
	}

	return nil
}

func team(id int64) grant.Scope {
	return grant.Scope{Kind: `App\Models\Team`, ID: id}
}

func createUsersTable(ctx context.Context) error {
	if err := schema.Create(ctx, "users", func(table *schema.Blueprint) {
		table.ID()
	}); err != nil {
		return err
	}

	_, err := db.Exec(ctx, "insert into users (id) values (1), (2)")

	return err
}

func newApp(t testing.TB, configure ...func(cfg *grant.Config[Role])) (context.Context, *grant.Grant[Role, Permission]) {
	t.Helper()

	client := laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver},
		Packages:   []laravel.Package{grant.New[Role, Permission](configure...)},
		Migrations: []db.Migration{{Name: "0001_01_01_000000_create_users_table", Run: createUsersTable}},
	}, laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"}), laraveltest.RefreshDatabase)

	ctx := client.Context()

	return ctx, grant.From[Role, Permission](ctx)
}

func must[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}

	return value
}

func ok(t testing.TB, err error) {
	t.Helper()

	if err != nil {
		t.Fatal(err)
	}
}
