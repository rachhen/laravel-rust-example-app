use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.foreign_id("organization_id").constrained().cascade_on_delete();
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.foreign_id("organization_id").constrained().cascade_on_delete();
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.foreign_id("organization_id").constrained().cascade_on_delete();
        })
        .await
}
