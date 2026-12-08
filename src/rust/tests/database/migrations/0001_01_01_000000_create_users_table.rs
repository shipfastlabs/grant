use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
        })
        .await?;

    laravel::db::query!("INSERT INTO users (id) VALUES (1), (2)")
        .insert()
        .await?;

    Ok(())
}
