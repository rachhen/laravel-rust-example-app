use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shipments", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.string("carrier");
            table.string("tracking_number").nullable();
            table
                .enumeration("status", ["pending", "shipped", "delivered"])
                .default("pending");
            table.timestamp("shipped_at").nullable();
            table.timestamps();
        })
        .await
}
