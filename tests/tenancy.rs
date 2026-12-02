use app::models::{Customer, Order, Organization, Plan, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn tenant() -> laravel::Result<(Organization, User)> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    Ok((organization, user))
}

#[laravel::test]
async fn customers_are_isolated_between_organizations(app: Application) -> laravel::Result<()> {
    let (own_org, user) = tenant().await?;
    let other_org = Organization::factory().create().await?;
    let own_customer = create!(Customer::factory() { organization: &own_org }).await?;
    let other_customer = create!(Customer::factory() { organization: &other_org }).await?;

    app.get(format!("/customers/{}", own_customer.id))
        .acting_as(&user)
        .await
        .assert_ok();

    app.get(format!("/customers/{}", other_customer.id))
        .acting_as(&user)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn orders_are_isolated_between_organizations(app: Application) -> laravel::Result<()> {
    let (_own_org, user) = tenant().await?;
    let other_org = Organization::factory().create().await?;
    let other_customer = create!(Customer::factory() { organization: &other_org }).await?;
    let other_order = create!(Order::factory() {
        organization: &other_org,
        customer: &other_customer,
    })
    .await?;

    app.get(format!("/orders/{}", other_order.id))
        .acting_as(&user)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn products_are_isolated_between_organizations(app: Application) -> laravel::Result<()> {
    let (_own_org, user) = tenant().await?;
    let other_org = Organization::factory().create().await?;
    let other_product = create!(Product::factory() { organization: &other_org }).await?;

    app.get(format!("/products/{}/edit", other_product.id))
        .acting_as(&user)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn orders_cannot_reference_another_orgs_customer(app: Application) -> laravel::Result<()> {
    let (_own_org, user) = tenant().await?;
    let other_org = Organization::factory().create().await?;
    let other_customer = create!(Customer::factory() { organization: &other_org }).await?;
    let other_product = create!(Product::factory() { organization: &other_org }).await?;

    let body = vec![
        ("customer_id", other_customer.id.to_string()),
        ("items[0][product_id]", other_product.id.to_string()),
        ("items[0][quantity]", "1".to_string()),
    ];

    app.post("/orders").acting_as(&user).form(body).await.assert_status(404);

    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_free_plan_limits_products(app: Application) -> laravel::Result<()> {
    let organization = create!(Organization::factory() { plan: Plan::Free }).await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    for _ in 0..5 {
        create!(Product::factory() { organization: &organization }).await?;
    }

    app.post("/products")
        .acting_as(&user)
        .form([
            ("sku", "CAP-6"),
            ("name", "Over the limit"),
            ("price", "1.00"),
            ("stock_quantity", "0"),
            ("low_stock_threshold", "0"),
        ])
        .await
        .assert_redirect_to("/products/create");

    assert_eq!(
        Product::query()
            .filter(Product::organization_id.eq(organization.id))
            .count()
            .await?,
        5
    );

    Ok(())
}
