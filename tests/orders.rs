use app::models::{Customer, Order, OrderItem, OrderStatus, Organization, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn placing_an_order_computes_the_total_and_reserves_stock(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;
    let widget = create!(Product::factory() {
        organization: &organization,
        price: Decimal::from(10),
        stock_quantity: 50,
    })
    .await?;
    let gadget = create!(Product::factory() {
        organization: &organization,
        price: Decimal::from(5),
        stock_quantity: 50,
    })
    .await?;

    let body = vec![
        ("customer_id", customer.id.to_string()),
        ("items[0][product_id]", widget.id.to_string()),
        ("items[0][quantity]", "2".to_string()),
        ("items[1][product_id]", gadget.id.to_string()),
        ("items[1][quantity]", "1".to_string()),
    ];

    app.post("/orders").acting_as(&user).form(body).await.assert_redirect();

    let order = Order::query().order_by(Order::id.desc()).first_or_fail().await?;
    assert_eq!(order.total, Decimal::from(25));
    assert_eq!(order.customer_id, customer.id);
    assert_eq!(order.organization_id, organization.id);

    let lines = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .count()
        .await?;
    assert_eq!(lines, 2);

    let widget = Product::find_or_fail(widget.id).await?;
    let gadget = Product::find_or_fail(gadget.id).await?;
    assert_eq!(widget.stock_quantity, 48);
    assert_eq!(gadget.stock_quantity, 49);

    Ok(())
}

#[laravel::test]
async fn orders_are_rejected_when_stock_is_insufficient(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;
    let product = create!(Product::factory() {
        organization: &organization,
        stock_quantity: 1,
    })
    .await?;

    let body = vec![
        ("customer_id", customer.id.to_string()),
        ("items[0][product_id]", product.id.to_string()),
        ("items[0][quantity]", "2".to_string()),
    ];

    app.post("/orders").acting_as(&user).form(body).await.assert_status(422);

    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_quantity, 1);

    Ok(())
}

#[laravel::test]
async fn the_order_show_page_renders_with_its_items(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;
    let product = create!(Product::factory() { organization: &organization }).await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;

    create!(OrderItem::factory() {
        order: &order,
        product: &product,
    })
    .await?;

    app.get(format!("/orders/{}", order.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_shipment_can_be_added_to_an_order(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;

    app.post(format!("/orders/{}/shipments", order.id))
        .acting_as(&user)
        .form([("carrier", "UPS"), ("tracking_number", "1Z999")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "shipments",
        json!({ "order_id": order.id, "carrier": "UPS", "tracking_number": "1Z999" }),
    )
    .await;

    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Shipped);

    Ok(())
}

#[laravel::test]
async fn cancelling_an_order_returns_stock(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;
    let product = create!(Product::factory() {
        organization: &organization,
        stock_quantity: 8,
    })
    .await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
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
        .form([("status", "cancelled")])
        .await
        .assert_redirect();

    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Cancelled);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_quantity, 10);

    Ok(())
}

#[laravel::test]
async fn deleting_an_order_returns_stock(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;
    let customer = create!(Customer::factory() { organization: &organization }).await?;
    let product = create!(Product::factory() {
        organization: &organization,
        stock_quantity: 8,
    })
    .await?;
    let order = create!(Order::factory() {
        organization: &organization,
        customer: &customer,
    })
    .await?;

    create!(OrderItem::factory() {
        order: &order,
        product: &product,
        quantity: 2,
    })
    .await?;

    app.delete(format!("/orders/{}", order.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(Order::find(order.id).await?.is_none());
    assert_eq!(Product::find_or_fail(product.id).await?.stock_quantity, 10);

    Ok(())
}
