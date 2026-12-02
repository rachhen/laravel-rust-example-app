use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("addresses", |table| {
            table.id();
            table.foreign_id("customer_id").constrained().cascade_on_delete();
            table.enumeration("kind", ["shipping", "billing"]);
            table.string("line_1");
            table.string("line_2").nullable();
            table.string("city");
            table.string("state").nullable();
            table.string("postcode");
            table.string("country");
            table.timestamps();
        })
        .await
}
