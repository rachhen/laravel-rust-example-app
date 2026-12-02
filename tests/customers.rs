use app::models::{Customer, Organization, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn customers_can_be_created(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.post("/customers")
        .acting_as(&user)
        .form([("name", "Acme Corp"), ("email", "ops@acme.test"), ("phone", "555-0100")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "customers",
        json!({ "name": "Acme Corp", "email": "ops@acme.test", "organization_id": organization.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn customer_pages_render(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;

    app.get("/customers").acting_as(&user).await.assert_ok();
    app.get(format!("/customers/{}", customer.id))
        .acting_as(&user)
        .await
        .assert_ok();
    app.get(format!("/customers/{}/edit", customer.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_shipping_address_can_be_added(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;

    app.post(format!("/customers/{}/addresses", customer.id))
        .acting_as(&user)
        .form([
            ("kind", "shipping"),
            ("line_1", "1 Main St"),
            ("city", "Springfield"),
            ("postcode", "12345"),
            ("country", "US"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "addresses",
        json!({ "customer_id": customer.id, "kind": "shipping", "city": "Springfield" }),
    )
    .await;

    Ok(())
}
