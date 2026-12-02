use app::models::{Customer, Order, OrderItem, OrderStatus, Organization, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn tenant() -> laravel::Result<(Organization, User, Customer)> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;

    Ok((organization, user, customer))
}

#[laravel::test]
async fn a_line_item_can_be_added_and_the_total_recalculated(app: Application) -> laravel::Result<()> {
    let (organization, user, customer) = tenant().await?;
    let product = create!(Product::factory() {
        organization: &organization,
        price: Decimal::from(7),
        stock_quantity: 10,
    })
    .await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;

    app.post(format!("/orders/{}/order-items", order.id))
        .acting_as(&user)
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await
        .assert_redirect();

    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.total, Decimal::from(14));
    assert_eq!(Product::find_or_fail(product.id).await?.stock_quantity, 8);
    assert_eq!(
        OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn a_line_item_can_be_removed_and_stock_returned(app: Application) -> laravel::Result<()> {
    let (organization, user, customer) = tenant().await?;
    let product = create!(Product::factory() {
        organization: &organization,
        price: Decimal::from(7),
        stock_quantity: 8,
    })
    .await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;
    let item = create!(OrderItem::factory() {
        order: &order,
        product: &product,
        quantity: 2,
        unit_price: Decimal::from(7),
    })
    .await?;

    app.delete(format!("/orders/{}/order-items/{}", order.id, item.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(OrderItem::find(item.id).await?.is_none());
    assert_eq!(Product::find_or_fail(product.id).await?.stock_quantity, 10);
    assert_eq!(Order::find_or_fail(order.id).await?.total, Decimal::from(0));

    Ok(())
}

#[laravel::test]
async fn reopening_a_cancelled_order_reserves_stock_again(app: Application) -> laravel::Result<()> {
    let (organization, user, customer) = tenant().await?;
    let product = create!(Product::factory() {
        organization: &organization,
        stock_quantity: 8,
    })
    .await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
        status: OrderStatus::Cancelled,
    })
    .await?;

    create!(OrderItem::factory() {
        order: &order,
        product: &product,
        quantity: 2,
    })
    .await?;

    app.put(format!("/orders/{}", order.id))
        .acting_as(&user)
        .form([("status", "pending")])
        .await
        .assert_redirect();

    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Pending);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_quantity, 6);

    Ok(())
}

#[laravel::test]
async fn cancelled_orders_cannot_have_items_added(app: Application) -> laravel::Result<()> {
    let (organization, user, customer) = tenant().await?;
    let product = create!(Product::factory() { organization: &organization }).await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
        status: OrderStatus::Cancelled,
    })
    .await?;

    app.post(format!("/orders/{}/order-items", order.id))
        .acting_as(&user)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn a_line_item_rejects_another_orgs_product(app: Application) -> laravel::Result<()> {
    let (organization, user, customer) = tenant().await?;
    let other_org = Organization::factory().create().await?;
    let other_product = create!(Product::factory() { organization: &other_org }).await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;

    app.post(format!("/orders/{}/order-items", order.id))
        .acting_as(&user)
        .form([
            ("product_id", other_product.id.to_string()),
            ("quantity", "1".to_string()),
        ])
        .await
        .assert_status(404);

    Ok(())
}
