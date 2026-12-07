package grant

import (
	"context"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"github.com/shipfastlabs/grant/src/go/migrations"
)

type Ability interface {
	~string
	DeniedMessage() string
}

type Role[P Ability] interface {
	~string
	Permissions() []P
	Valid() bool
}

type Scope struct {
	Kind string
	ID   int64
}

type Config[R any] struct {
	SuperAdmin *R
}

type Grant[R Role[P], P Ability] struct {
	configure []func(cfg *Config[R])
	config    Config[R]
}

func New[R Role[P], P Ability](configure ...func(cfg *Config[R])) *Grant[R, P] {
	return &Grant[R, P]{configure: configure}
}

func From[R Role[P], P Ability](ctx context.Context) *Grant[R, P] {
	return laravel.ServicesOf[*Grant[R, P]](ctx)
}

func (g *Grant[R, P]) Register(app *laravel.Registrar) error {
	cfg := Config[R]{}
	for _, change := range g.configure {
		change(&cfg)
	}
	g.config = cfg

	app.Services(g)
	app.Migrations(migrations.All...)

	return nil
}

func (g *Grant[R, P]) Grant(ctx context.Context, userID int64, role R, on ...Scope) error {
	return insert(ctx, userID, string(role), scopeOf(on))
}

func (g *Grant[R, P]) Revoke(ctx context.Context, userID int64, role R, on ...Scope) error {
	return remove(ctx, userID, []string{string(role)}, scopeOf(on))
}

func (g *Grant[R, P]) SyncRoles(ctx context.Context, userID int64, roles []R, on ...Scope) error {
	scope := scopeOf(on)
	wanted := make([]string, 0, len(roles))
	for _, role := range roles {
		if !slices.Contains(wanted, string(role)) {
			wanted = append(wanted, string(role))
		}
	}

	stored, err := values(ctx, userID, scope)
	if err != nil {
		return err
	}

	var stale []string
	for _, value := range stored {
		if !slices.Contains(wanted, value) {
			stale = append(stale, value)
		}
	}

	if err := remove(ctx, userID, stale, scope); err != nil {
		return err
	}

	for _, role := range wanted {
		if err := insert(ctx, userID, role, scope); err != nil {
			return err
		}
	}

	return nil
}

func (g *Grant[R, P]) HasRole(ctx context.Context, userID int64, role R, on ...Scope) (bool, error) {
	roles, err := g.Roles(ctx, userID, on...)

	return slices.Contains(roles, role), err
}

func (g *Grant[R, P]) Roles(ctx context.Context, userID int64, on ...Scope) ([]R, error) {
	stored, err := values(ctx, userID, scopeOf(on))
	if err != nil {
		return nil, err
	}

	var roles []R
	for _, value := range stored {
		if role := R(value); role.Valid() && !slices.Contains(roles, role) {
			roles = append(roles, role)
		}
	}

	return roles, nil
}

func (g *Grant[R, P]) Permissions(ctx context.Context, userID int64, on ...Scope) ([]P, error) {
	roles, err := g.Roles(ctx, userID)
	if err != nil {
		return nil, err
	}

	if scope := scopeOf(on); scope != nil {
		scoped, err := g.Roles(ctx, userID, *scope)
		if err != nil {
			return nil, err
		}
		roles = append(roles, scoped...)
	}

	var permissions []P
	for _, role := range roles {
		for _, permission := range role.Permissions() {
			if !slices.Contains(permissions, permission) {
				permissions = append(permissions, permission)
			}
		}
	}

	return permissions, nil
}

func (g *Grant[R, P]) Can(ctx context.Context, userID int64, permission P, on ...Scope) (bool, error) {
	if admin := g.config.SuperAdmin; admin != nil {
		isAdmin, err := g.HasRole(ctx, userID, *admin)
		if err != nil || isAdmin {
			return isAdmin, err
		}
	}

	permissions, err := g.Permissions(ctx, userID, on...)

	return slices.Contains(permissions, permission), err
}

func (g *Grant[R, P]) Authorize(ctx context.Context, userID int64, permission P, on ...Scope) error {
	allowed, err := g.Can(ctx, userID, permission, on...)
	if err != nil {
		return err
	}

	if !allowed {
		return auth.Deny(permission.DeniedMessage())
	}

	return nil
}

func scopeOf(on []Scope) *Scope {
	if len(on) == 0 {
		return nil
	}

	return &on[0]
}
