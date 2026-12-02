use app::models::{Customer, Order, OrderStatus, Organization, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn tenant() -> laravel::Result<(Organization, User)> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    Ok((organization, user))
}

#[laravel::test]
async fn customers_can_be_searched_by_name(app: Application) -> laravel::Result<()> {
    let (organization, user) = tenant().await?;
    create!(Customer::factory() { organization: &organization, name: "Acme Rockets" }).await?;
    create!(Customer::factory() { organization: &organization, name: "Globex Corp" }).await?;

    app.get("/customers?search=Acme")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Customers/Index")
        .has("filters")
        .equals("customers.data.0.name", "Acme Rockets")
        .missing("customers.data.1");

    Ok(())
}

#[laravel::test]
async fn products_can_be_searched_by_name_or_sku(app: Application) -> laravel::Result<()> {
    let (organization, user) = tenant().await?;
    create!(Product::factory() { organization: &organization, name: "Blue Widget" }).await?;
    create!(Product::factory() { organization: &organization, name: "Red Gadget" }).await?;

    app.get("/products?search=Widget")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("products.data.0.name", "Blue Widget")
        .missing("products.data.1");

    Ok(())
}

#[laravel::test]
async fn orders_can_be_filtered_by_status(app: Application) -> laravel::Result<()> {
    let (organization, user) = tenant().await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;

    create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;
    create!(Order::factory() {
        organization: &organization,
        customer: &customer,
        status: OrderStatus::Shipped,
    })
    .await?;

    app.get("/orders?status=shipped")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Orders/Index")
        .equals("orders.data.0.status", "shipped")
        .missing("orders.data.1");

    Ok(())
}

#[laravel::test]
async fn orders_can_be_searched_by_customer(app: Application) -> laravel::Result<()> {
    let (organization, user) = tenant().await?;
    let alice = create!(Customer::factory() { organization: &organization, name: "Alice Anderson" }).await?;
    let bob = create!(Customer::factory() { organization: &organization, name: "Bob Brown" }).await?;

    create!(Order::factory() {
        organization: &organization,
        customer: &alice,
    })
    .await?;
    create!(Order::factory() {
        organization: &organization,
        customer: &bob,
    })
    .await?;

    app.get("/orders?search=Alice")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Orders/Index")
        .equals("orders.data.0.customer.name", "Alice Anderson")
        .missing("orders.data.1");

    Ok(())
}
