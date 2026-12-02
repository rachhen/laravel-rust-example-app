use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("customer_id").constrained().cascade_on_delete();
            table
                .enumeration(
                    "status",
                    ["pending", "paid", "fulfilling", "shipped", "delivered", "cancelled"],
                )
                .default("pending");
            table.decimal("total", 12, 2);
            table.timestamp("placed_at");
            table.timestamps();

            table.index(["created_at", "id"]);
        })
        .await
}
