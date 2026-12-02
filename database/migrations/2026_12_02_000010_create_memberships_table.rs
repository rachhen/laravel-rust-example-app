use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("memberships", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "organization_id"]);
        })
        .await?;

    db::query!(
        tx,
        "INSERT INTO memberships (user_id, organization_id, created_at, updated_at)
         SELECT id, organization_id, now(), now() FROM users
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    Ok(())
}
