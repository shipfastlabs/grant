package grant_test

import (
	"context"
	"slices"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	grant "github.com/shipfastlabs/grant/src/go"
)

func TestGrantingIsIdempotentAndRevokingRemovesTheRole(t *testing.T) {
	ctx, g := newApp(t)

	ok(t, g.Grant(ctx, 1, Editor))
	ok(t, g.Grant(ctx, 1, Editor))

	type count struct {
		N int64 `db:"n"`
	}
	if rows := must(db.SelectOne[count](ctx, "select count(*) as n from role_assignments")); rows.N != 1 {
		t.Fatalf("want 1 row, got %d", rows.N)
	}
	if !must(g.Can(ctx, 1, EditPosts)) || !must(g.Can(ctx, 1, ViewReports)) {
		t.Fatal("editors should edit posts and view reports")
	}
	if must(g.Can(ctx, 2, EditPosts)) {
		t.Fatal("other users should not edit posts")
	}

	ok(t, g.Revoke(ctx, 1, Editor))

	if must(g.HasRole(ctx, 1, Editor)) {
		t.Fatal("the role should be revoked")
	}
}

func TestPermissionsAreUniqueAndInOrder(t *testing.T) {
	ctx, g := newApp(t)
	ok(t, g.Grant(ctx, 1, Editor))
	ok(t, g.Grant(ctx, 1, Viewer))

	if got := must(g.Permissions(ctx, 1)); !slices.Equal(got, []Permission{EditPosts, DeletePosts, ViewReports}) {
		t.Fatalf("got %v", got)
	}
}

func TestSyncingReplacesOnlyThatScope(t *testing.T) {
	ctx, g := newApp(t)
	ok(t, g.Grant(ctx, 1, Admin))
	ok(t, g.Grant(ctx, 1, Editor, team(7)))

	ok(t, g.SyncRoles(ctx, 1, []Role{Viewer, Viewer}, team(7)))

	if got := must(g.Roles(ctx, 1, team(7))); !slices.Equal(got, []Role{Viewer}) {
		t.Fatalf("scoped roles: %v", got)
	}
	if got := must(g.Roles(ctx, 1)); !slices.Equal(got, []Role{Admin}) {
		t.Fatalf("global roles: %v", got)
	}
}

func TestScopedRolesDoNotLeak(t *testing.T) {
	ctx, g := newApp(t)
	ok(t, g.Grant(ctx, 1, Editor, team(1)))

	if !must(g.Can(ctx, 1, EditPosts, team(1))) {
		t.Fatal("should edit posts in the team")
	}
	if must(g.Can(ctx, 1, EditPosts, team(2))) || must(g.Can(ctx, 1, EditPosts)) {
		t.Fatal("the scoped role leaked")
	}

	ok(t, g.Revoke(ctx, 1, Editor, team(1)))

	if must(g.HasRole(ctx, 1, Editor, team(1))) {
		t.Fatal("the scoped role should be revoked")
	}
}

func TestGlobalRolesApplyInsideScopes(t *testing.T) {
	ctx, g := newApp(t)
	ok(t, g.Grant(ctx, 1, Viewer))

	if !must(g.Can(ctx, 1, ViewReports, team(1))) {
		t.Fatal("a global role should apply in a scope")
	}
}

func TestTheSuperAdminPassesEveryCheck(t *testing.T) {
	ctx, g := newApp(t, func(cfg *grant.Config[Role]) {
		admin := Admin
		cfg.SuperAdmin = &admin
	})
	ok(t, g.Grant(ctx, 1, Admin))
	ok(t, g.Grant(ctx, 2, Admin, team(1)))

	if !must(g.Can(ctx, 1, DeletePosts)) {
		t.Fatal("the super admin should pass")
	}
	if must(g.Can(ctx, 2, DeletePosts)) {
		t.Fatal("a scoped admin should not pass")
	}
}

func TestAuthorizeDeniesWithTheMessage(t *testing.T) {
	ctx, g := newApp(t)

	err := g.Authorize(ctx, 1, EditPosts)
	if err == nil || err.Error() != "You may not edit-posts." {
		t.Fatalf("got %v", err)
	}
}

func TestPoliciesCanCheckGrantPermissions(t *testing.T) {
	ctx, g := newApp(t)
	ok(t, g.Grant(ctx, 1, Editor))

	type User struct{ ID int64 }

	updatePosts := func() auth.Ability[User] {
		return func(ctx context.Context, user *User) error {
			return grant.From[Role, Permission](ctx).Authorize(ctx, user.ID, EditPosts)
		}
	}

	if !must(auth.Allows(ctx, &User{ID: 1}, updatePosts())) {
		t.Fatal("editors should pass the policy")
	}
	if must(auth.Allows(ctx, &User{ID: 2}, updatePosts())) {
		t.Fatal("other users should fail the policy")
	}
}

func TestUnknownStoredRolesAreIgnored(t *testing.T) {
	ctx, g := newApp(t)
	ok(t, g.Grant(ctx, 1, Viewer))
	must(db.Exec(ctx, "insert into role_assignments (user_id, role) values (1, 'ghost')"))

	if got := must(g.Roles(ctx, 1)); !slices.Equal(got, []Role{Viewer}) {
		t.Fatalf("got %v", got)
	}
}
