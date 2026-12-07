package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createRoleAssignmentsTable(ctx context.Context) error {
	return schema.Create(ctx, "role_assignments", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("role")
		table.NullableMorphs("scopeable")
		table.Unique("user_id", "role", "scopeable_type", "scopeable_id")
	})
}
