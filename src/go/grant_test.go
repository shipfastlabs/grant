package grant_test

import (
	"context"
	"errors"
	"slices"
	"testing"

	"github.com/shipfastlabs/grant/src/go"
)

type Permission string

const (
	EditPosts   Permission = "edit-posts"
	DeletePosts Permission = "delete-posts"
	ViewReports Permission = "view-reports"
)

func (p Permission) Value() string         { return string(p) }
func (p Permission) DeniedMessage() string { return "You may not " + string(p) + "." }

type Role string

const (
	Admin  Role = "admin"
	Editor Role = "editor"
	Viewer Role = "viewer"
)

func (r Role) Value() string { return string(r) }

func (r Role) Permissions() []Permission {
	switch r {
	case Editor:
		return append([]Permission{EditPosts, DeletePosts}, Viewer.Permissions()...)
	case Viewer:
		return []Permission{ViewReports}
	}
	return nil
}

func parseRole(v string) (Role, bool) {
	r := Role(v)
	return r, slices.Contains([]Role{Admin, Editor, Viewer}, r)
}

var ctx = context.Background()

func newGrant() (*grant.Grant[Role, Permission], *grant.MemoryStore) {
	store := &grant.MemoryStore{}
	return &grant.Grant[Role, Permission]{Store: store, Parse: parseRole}, store
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func TestGrantAndRevoke(t *testing.T) {
	g, store := newGrant()
	g.Grant(ctx, "1", Editor, nil)
	g.Grant(ctx, "1", Editor, nil)

	if store.Len() != 1 {
		t.Fatalf("want 1 row, got %d", store.Len())
	}
	if !must(g.Can(ctx, "1", EditPosts, nil)) || !must(g.Can(ctx, "1", ViewReports, nil)) {
		t.Fatal("editor should edit posts and view reports")
	}
	if must(g.Can(ctx, "2", EditPosts, nil)) {
		t.Fatal("other user should not edit posts")
	}

	g.Revoke(ctx, "1", Editor, nil)
	if must(g.HasRole(ctx, "1", Editor, nil)) {
		t.Fatal("role should be revoked")
	}
}

func TestPermissionsAreUnique(t *testing.T) {
	g, _ := newGrant()
	g.Grant(ctx, "1", Editor, nil)
	g.Grant(ctx, "1", Viewer, nil)

	got := must(g.Permissions(ctx, "1", nil))
	if !slices.Equal(got, []Permission{EditPosts, DeletePosts, ViewReports}) {
		t.Fatalf("got %v", got)
	}
}

func TestSyncRolesReplacesOnlyThatScope(t *testing.T) {
	team := &grant.Scope{Kind: "team", ID: "7"}
	g, _ := newGrant()
	g.Grant(ctx, "1", Admin, nil)
	g.Grant(ctx, "1", Editor, team)

	if err := g.SyncRoles(ctx, "1", []Role{Viewer, Viewer}, &grant.Scope{Kind: "team", ID: "7"}); err != nil {
		t.Fatal(err)
	}

	if got := must(g.Roles(ctx, "1", team)); !slices.Equal(got, []Role{Viewer}) {
		t.Fatalf("scoped roles: %v", got)
	}
	if got := must(g.Roles(ctx, "1", nil)); !slices.Equal(got, []Role{Admin}) {
		t.Fatalf("global roles: %v", got)
	}
}

func TestScopedRolesDoNotLeak(t *testing.T) {
	team := &grant.Scope{Kind: "team", ID: "1"}
	other := &grant.Scope{Kind: "team", ID: "2"}
	g, _ := newGrant()
	g.Grant(ctx, "1", Editor, team)

	if !must(g.Can(ctx, "1", EditPosts, team)) {
		t.Fatal("should edit in team")
	}
	if must(g.Can(ctx, "1", EditPosts, other)) || must(g.Can(ctx, "1", EditPosts, nil)) {
		t.Fatal("scoped role leaked")
	}
}

func TestGlobalRolesApplyInsideScopes(t *testing.T) {
	g, _ := newGrant()
	g.Grant(ctx, "1", Viewer, nil)

	if !must(g.Can(ctx, "1", ViewReports, &grant.Scope{Kind: "team", ID: "1"})) {
		t.Fatal("global role should apply in scope")
	}
}

func TestSuperAdmin(t *testing.T) {
	g, _ := newGrant()
	admin := Admin
	g.SuperAdmin = &admin
	g.Grant(ctx, "1", Admin, nil)

	if !must(g.Can(ctx, "1", DeletePosts, nil)) {
		t.Fatal("super admin should pass")
	}
	if must(g.Can(ctx, "2", DeletePosts, nil)) {
		t.Fatal("non-admin should fail")
	}
}

func TestAuthorizeReturnsDeniedMessage(t *testing.T) {
	g, _ := newGrant()

	var denied *grant.DeniedError
	if err := g.Authorize(ctx, "1", EditPosts, nil); !errors.As(err, &denied) {
		t.Fatalf("want DeniedError, got %v", err)
	}
	if denied.Ability != "edit-posts" || denied.Error() != "You may not edit-posts." {
		t.Fatalf("got %+v", denied)
	}
}

func TestUnknownRoleValuesAreIgnored(t *testing.T) {
	g, store := newGrant()
	g.Grant(ctx, "1", Viewer, nil)
	store.Insert(ctx, grant.Assignment{UserID: "1", Role: "ghost"})

	if got := must(g.Roles(ctx, "1", nil)); !slices.Equal(got, []Role{Viewer}) {
		t.Fatalf("got %v", got)
	}
}
