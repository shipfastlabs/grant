package grant

import (
	"context"
	"slices"
	"strings"

	"go.laravel.com/db"
)

type assignment struct {
	Role string `db:"role"`
}

func values(ctx context.Context, userID int64, scope *Scope) ([]string, error) {
	query, args := where(userID, scope)

	rows, err := db.Select[assignment](ctx, "select role from role_assignments where "+query+" order by id", args...)
	if err != nil {
		return nil, err
	}

	stored := make([]string, 0, len(rows))
	for _, row := range rows {
		stored = append(stored, row.Role)
	}

	return stored, nil
}

func insert(ctx context.Context, userID int64, role string, scope *Scope) error {
	stored, err := values(ctx, userID, scope)
	if err != nil || slices.Contains(stored, role) {
		return err
	}

	if scope == nil {
		_, err = db.Exec(ctx, "insert into role_assignments (user_id, role) values (?, ?)", userID, role)
	} else {
		_, err = db.Exec(
			ctx,
			"insert into role_assignments (user_id, role, scopeable_type, scopeable_id) values (?, ?, ?, ?)",
			userID, role, scope.Kind, scope.ID,
		)
	}

	return err
}

func remove(ctx context.Context, userID int64, roles []string, scope *Scope) error {
	if len(roles) == 0 {
		return nil
	}

	query, args := where(userID, scope)
	placeholders := strings.TrimSuffix(strings.Repeat("?, ", len(roles)), ", ")
	for _, role := range roles {
		args = append(args, role)
	}

	_, err := db.Exec(ctx, "delete from role_assignments where "+query+" and role in ("+placeholders+")", args...)

	return err
}

func where(userID int64, scope *Scope) (string, []any) {
	if scope == nil {
		return "user_id = ? and scopeable_type is null and scopeable_id is null", []any{userID}
	}

	return "user_id = ? and scopeable_type = ? and scopeable_id = ?", []any{userID, scope.Kind, scope.ID}
}
