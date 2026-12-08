package grant

import (
	"context"
	"reflect"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	migrations "github.com/shipfastlabs/grant/database/migrations/go"
)

type Permission interface {
	DeniedMessage() string
}

type Role interface {
	Permissions() []Permission
}

type Scope struct {
	Kind string
	ID   int64
}

type Config struct {
	Roles      []Role
	SuperAdmin Role
}

type Package struct {
	config Config
	roles  map[string]Role
}

func New(config Config) *Package {
	return &Package{config: config}
}

func (p *Package) Register(app *laravel.Registrar) error {
	p.roles = make(map[string]Role, len(p.config.Roles))
	for _, role := range p.config.Roles {
		p.roles[value(role)] = role
	}

	app.Services(p)
	app.Migrations(migrations.All...)

	return nil
}

type Grantee struct {
	ctx    context.Context
	pkg    *Package
	userID int64
	scope  *Scope
}

func For(ctx context.Context, userID int64) *Grantee {
	return &Grantee{ctx: ctx, pkg: laravel.ServicesOf[*Package](ctx), userID: userID}
}

func (g *Grantee) On(scope Scope) *Grantee {
	scoped := *g
	scoped.scope = &scope

	return &scoped
}

func (g *Grantee) Grant(role Role) error {
	return insert(g.ctx, g.userID, value(role), g.scope)
}

func (g *Grantee) Revoke(role Role) error {
	return remove(g.ctx, g.userID, []string{value(role)}, g.scope)
}

func (g *Grantee) SyncRoles(roles ...Role) error {
	wanted := make([]string, 0, len(roles))
	for _, role := range roles {
		if v := value(role); !slices.Contains(wanted, v) {
			wanted = append(wanted, v)
		}
	}

	stored, err := values(g.ctx, g.userID, g.scope)
	if err != nil {
		return err
	}

	var stale []string
	for _, v := range stored {
		if !slices.Contains(wanted, v) {
			stale = append(stale, v)
		}
	}

	if err := remove(g.ctx, g.userID, stale, g.scope); err != nil {
		return err
	}

	for _, v := range wanted {
		if err := insert(g.ctx, g.userID, v, g.scope); err != nil {
			return err
		}
	}

	return nil
}

func (g *Grantee) HasRole(role Role) (bool, error) {
	roles, err := g.Roles()

	return slices.Contains(roles, role), err
}

func (g *Grantee) Roles() ([]Role, error) {
	stored, err := values(g.ctx, g.userID, g.scope)
	if err != nil {
		return nil, err
	}

	var roles []Role
	for _, v := range stored {
		if role, ok := g.pkg.roles[v]; ok && !slices.Contains(roles, role) {
			roles = append(roles, role)
		}
	}

	return roles, nil
}

func (g *Grantee) Permissions() ([]Permission, error) {
	global := *g
	global.scope = nil

	roles, err := global.Roles()
	if err != nil {
		return nil, err
	}

	if g.scope != nil {
		scoped, err := g.Roles()
		if err != nil {
			return nil, err
		}
		roles = append(roles, scoped...)
	}

	var permissions []Permission
	for _, role := range roles {
		for _, permission := range role.Permissions() {
			if !slices.Contains(permissions, permission) {
				permissions = append(permissions, permission)
			}
		}
	}

	return permissions, nil
}

func (g *Grantee) Can(permission Permission) (bool, error) {
	if admin := g.pkg.config.SuperAdmin; admin != nil {
		global := *g
		global.scope = nil

		isAdmin, err := global.HasRole(admin)
		if err != nil || isAdmin {
			return isAdmin, err
		}
	}

	permissions, err := g.Permissions()

	return slices.Contains(permissions, permission), err
}

func (g *Grantee) Authorize(permission Permission) error {
	allowed, err := g.Can(permission)
	if err != nil {
		return err
	}

	if !allowed {
		return auth.Deny(permission.DeniedMessage())
	}

	return nil
}

func RolesOf[R Role](g *Grantee) ([]R, error) {
	roles, err := g.Roles()
	if err != nil {
		return nil, err
	}

	typed := make([]R, 0, len(roles))
	for _, role := range roles {
		if r, ok := role.(R); ok {
			typed = append(typed, r)
		}
	}

	return typed, nil
}

func PermissionsOf[P Permission](g *Grantee) ([]P, error) {
	permissions, err := g.Permissions()
	if err != nil {
		return nil, err
	}

	typed := make([]P, 0, len(permissions))
	for _, permission := range permissions {
		if p, ok := permission.(P); ok {
			typed = append(typed, p)
		}
	}

	return typed, nil
}

func value(v any) string {
	return reflect.ValueOf(v).String()
}
