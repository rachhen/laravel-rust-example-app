use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("sku").unique();
            table.string("name");
            table.decimal("price", 10, 2);
            table.integer("stock_quantity").default(0);
            table.integer("low_stock_threshold").default(0);
            table.timestamps();
        })
        .await
}
