// Package grant provides minimal enum-first roles and permissions.
//
// Permissions and roles are plain Go string types. Only role assignments are
// stored, through the Store interface. Checks go through Grant.Can and
// Grant.Authorize, which a framework adapter can wire into its gate.
package grant

import (
	"context"
	"slices"
)

// Ability is a permission. Value is the ability name.
type Ability interface {
	comparable
	Value() string
	DeniedMessage() string
}

// Role lists the permissions it holds.
type Role[P Ability] interface {
	comparable
	Value() string
	Permissions() []P
}

// Scope is the model a role is scoped to (PHP's scopeable_type / scopeable_id).
type Scope struct {
	Kind string
	ID   string
}

// Assignment is one row of the role_assignments table. A nil Scope is unscoped.
type Assignment struct {
	UserID string
	Role   string
	Scope  *Scope
}

// Store persists role assignments.
type Store interface {
	Assignments(ctx context.Context, userID string) ([]Assignment, error)
	// Insert adds the assignment if it is absent.
	Insert(ctx context.Context, a Assignment) error
	Delete(ctx context.Context, a Assignment) error
}

// DeniedError is returned by Authorize when a check fails.
type DeniedError struct {
	Ability string
	Message string
}

func (e *DeniedError) Error() string { return e.Message }

// Grant checks and assigns roles of type R holding permissions of type P.
type Grant[R Role[P], P Ability] struct {
	Store Store
	// Parse turns a stored role value back into R; ok=false skips unknown values.
	Parse func(value string) (R, bool)
	// SuperAdmin, when set, passes every check for users holding it unscoped.
	SuperAdmin *R
}

func (g *Grant[R, P]) Grant(ctx context.Context, userID string, role R, on *Scope) error {
	return g.Store.Insert(ctx, Assignment{UserID: userID, Role: role.Value(), Scope: on})
}

func (g *Grant[R, P]) Revoke(ctx context.Context, userID string, role R, on *Scope) error {
	return g.Store.Delete(ctx, Assignment{UserID: userID, Role: role.Value(), Scope: on})
}

// SyncRoles makes roles the exact set the user holds in this scope.
func (g *Grant[R, P]) SyncRoles(ctx context.Context, userID string, roles []R, on *Scope) error {
	wanted := map[string]bool{}
	for _, r := range roles {
		wanted[r.Value()] = true
	}

	existing, err := g.Store.Assignments(ctx, userID)
	if err != nil {
		return err
	}
	for _, a := range existing {
		if sameScope(a.Scope, on) && !wanted[a.Role] {
			if err := g.Store.Delete(ctx, a); err != nil {
				return err
			}
		}
	}

	for _, r := range roles {
		if err := g.Grant(ctx, userID, r, on); err != nil {
			return err
		}
	}
	return nil
}

func (g *Grant[R, P]) HasRole(ctx context.Context, userID string, role R, on *Scope) (bool, error) {
	roles, err := g.Roles(ctx, userID, on)
	return slices.Contains(roles, role), err
}

// Roles returns roles held exactly in this scope (nil = unscoped).
func (g *Grant[R, P]) Roles(ctx context.Context, userID string, on *Scope) ([]R, error) {
	rows, err := g.Store.Assignments(ctx, userID)
	if err != nil {
		return nil, err
	}

	var roles []R
	for _, a := range rows {
		if !sameScope(a.Scope, on) {
			continue
		}
		if r, ok := g.Parse(a.Role); ok && !slices.Contains(roles, r) {
			roles = append(roles, r)
		}
	}
	return roles, nil
}

// Permissions returns unscoped permissions, plus the scope's when on is set.
func (g *Grant[R, P]) Permissions(ctx context.Context, userID string, on *Scope) ([]P, error) {
	roles, err := g.Roles(ctx, userID, nil)
	if err != nil {
		return nil, err
	}
	if on != nil {
		scoped, err := g.Roles(ctx, userID, on)
		if err != nil {
			return nil, err
		}
		roles = append(roles, scoped...)
	}

	var perms []P
	for _, r := range roles {
		for _, p := range r.Permissions() {
			if !slices.Contains(perms, p) {
				perms = append(perms, p)
			}
		}
	}
	return perms, nil
}

func (g *Grant[R, P]) Can(ctx context.Context, userID string, permission P, on *Scope) (bool, error) {
	if g.SuperAdmin != nil {
		ok, err := g.HasRole(ctx, userID, *g.SuperAdmin, nil)
		if err != nil || ok {
			return ok, err
		}
	}

	perms, err := g.Permissions(ctx, userID, on)
	return slices.Contains(perms, permission), err
}

// Authorize returns a *DeniedError carrying the permission's message on failure.
func (g *Grant[R, P]) Authorize(ctx context.Context, userID string, permission P, on *Scope) error {
	ok, err := g.Can(ctx, userID, permission, on)
	if err != nil {
		return err
	}
	if !ok {
		return &DeniedError{Ability: permission.Value(), Message: permission.DeniedMessage()}
	}
	return nil
}

func sameScope(a, b *Scope) bool {
	if a == nil || b == nil {
		return a == b
	}
	return *a == *b
}
