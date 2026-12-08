package grant_test

import (
	"context"
	"slices"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	grant "github.com/shipfastlabs/grant/src/go"
)

func TestThePackageMigrationsRun(t *testing.T) {
	ctx := newApp(t)

	type count struct {
		N int64 `db:"n"`
	}
	if rows := must(db.SelectOne[count](ctx, "select count(*) as n from role_assignments")); rows.N != 0 {
		t.Fatalf("want an empty table, got %d rows", rows.N)
	}
}

func TestGrantingIsIdempotentAndRevokingRemovesTheRole(t *testing.T) {
	ctx := newApp(t)
	user := grant.For(ctx, 1)

	ok(t, user.Grant(Editor))
	ok(t, user.Grant(Editor))

	type count struct {
		N int64 `db:"n"`
	}
	if rows := must(db.SelectOne[count](ctx, "select count(*) as n from role_assignments")); rows.N != 1 {
		t.Fatalf("want 1 row, got %d", rows.N)
	}
	if !must(user.Can(EditPosts)) || !must(user.Can(ViewReports)) {
		t.Fatal("editors should edit posts and view reports")
	}
	if must(grant.For(ctx, 2).Can(EditPosts)) {
		t.Fatal("other users should not edit posts")
	}

	ok(t, user.Revoke(Editor))

	if must(user.HasRole(Editor)) {
		t.Fatal("the role should be revoked")
	}
}

func TestPermissionsAreUniqueAndInOrder(t *testing.T) {
	ctx := newApp(t)
	user := grant.For(ctx, 1)
	ok(t, user.Grant(Editor))
	ok(t, user.Grant(Viewer))

	if got := must(grant.PermissionsOf[Permission](user)); !slices.Equal(got, []Permission{EditPosts, DeletePosts, ViewReports}) {
		t.Fatalf("got %v", got)
	}
}

func TestSyncingReplacesOnlyThatScope(t *testing.T) {
	ctx := newApp(t)
	user := grant.For(ctx, 1)
	ok(t, user.Grant(Admin))
	ok(t, user.On(team(7)).Grant(Editor))

	ok(t, user.On(team(7)).SyncRoles(Viewer, Viewer))

	if got := must(grant.RolesOf[Role](user.On(team(7)))); !slices.Equal(got, []Role{Viewer}) {
		t.Fatalf("scoped roles: %v", got)
	}
	if got := must(grant.RolesOf[Role](user)); !slices.Equal(got, []Role{Admin}) {
		t.Fatalf("global roles: %v", got)
	}
}

func TestScopedRolesDoNotLeak(t *testing.T) {
	ctx := newApp(t)
	user := grant.For(ctx, 1)
	ok(t, user.On(team(1)).Grant(Editor))

	if !must(user.On(team(1)).Can(EditPosts)) {
		t.Fatal("should edit posts in the team")
	}
	if must(user.On(team(2)).Can(EditPosts)) || must(user.Can(EditPosts)) {
		t.Fatal("the scoped role leaked")
	}

	ok(t, user.On(team(1)).Revoke(Editor))

	if must(user.On(team(1)).HasRole(Editor)) {
		t.Fatal("the scoped role should be revoked")
	}
}

func TestGlobalRolesApplyInsideScopes(t *testing.T) {
	ctx := newApp(t)
	user := grant.For(ctx, 1)
	ok(t, user.Grant(Viewer))

	if !must(user.On(team(1)).Can(ViewReports)) {
		t.Fatal("a global role should apply in a scope")
	}
}

func TestThereIsNoSuperAdminByDefault(t *testing.T) {
	ctx := newApp(t)
	user := grant.For(ctx, 1)
	ok(t, user.Grant(Admin))

	if must(user.Can(DeletePosts)) {
		t.Fatal("admin should not bypass checks without a super admin")
	}
}

func TestTheSuperAdminPassesEveryCheck(t *testing.T) {
	ctx := newApp(t, Admin)
	ok(t, grant.For(ctx, 1).Grant(Admin))
	ok(t, grant.For(ctx, 2).On(team(1)).Grant(Admin))

	if !must(grant.For(ctx, 1).Can(DeletePosts)) {
		t.Fatal("the super admin should pass")
	}
	if must(grant.For(ctx, 2).Can(DeletePosts)) {
		t.Fatal("a scoped admin should not pass")
	}
}

func TestAuthorizeDeniesWithTheMessage(t *testing.T) {
	ctx := newApp(t)

	err := grant.For(ctx, 1).Authorize(EditPosts)
	if err == nil || err.Error() != "You may not edit-posts." {
		t.Fatalf("got %v", err)
	}
}

func TestPoliciesCanCheckGrantPermissions(t *testing.T) {
	ctx := newApp(t)
	ok(t, grant.For(ctx, 1).Grant(Editor))

	type User struct{ ID int64 }

	updatePosts := func() auth.Ability[User] {
		return func(ctx context.Context, user *User) error {
			return grant.For(ctx, user.ID).Authorize(EditPosts)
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
	ctx := newApp(t)
	user := grant.For(ctx, 1)
	ok(t, user.Grant(Viewer))
	must(db.Exec(ctx, "insert into role_assignments (user_id, role) values (1, 'ghost')"))

	if got := must(grant.RolesOf[Role](user)); !slices.Equal(got, []Role{Viewer}) {
		t.Fatalf("got %v", got)
	}
}
