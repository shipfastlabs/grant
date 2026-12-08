use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_assignments", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table.string("role");
            table.nullable_morphs("scopeable");
            table.unique(["user_id", "role", "scopeable_type", "scopeable_id"]);
        })
        .await
}
