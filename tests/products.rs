use app::models::{Organization, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn products_can_be_created(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.post("/products")
        .acting_as(&user)
        .form([
            ("sku", "SKU-1"),
            ("name", "Widget"),
            ("price", "19.99"),
            ("stock_quantity", "10"),
            ("low_stock_threshold", "2"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "products",
        json!({ "sku": "SKU-1", "name": "Widget", "stock_quantity": 10, "organization_id": organization.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_products_index_renders(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    create!(Product::factory() { organization: &organization }).await?;

    app.get("/products").acting_as(&user).await.assert_ok();

    Ok(())
}
