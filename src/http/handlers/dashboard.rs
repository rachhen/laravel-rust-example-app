use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;

use crate::models::{Customer, Order, OrderStatus, Product, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let organization_id = user.organization_id;

    let orders_count = Order::query()
        .filter(Order::organization_id.eq(organization_id))
        .count()
        .await?;

    let open_orders = Order::query()
        .filter(Order::organization_id.eq(organization_id))
        .filter(Order::status.is_in([OrderStatus::Pending, OrderStatus::Paid, OrderStatus::Fulfilling]))
        .count()
        .await?;

    let revenue: Option<Decimal> = Order::query()
        .filter(Order::organization_id.eq(organization_id))
        .filter(!Order::status.eq(OrderStatus::Cancelled))
        .sum(Order::total)
        .await?;

    let customers_count = Customer::query()
        .filter(Customer::organization_id.eq(organization_id))
        .count()
        .await?;

    let products_count = Product::query()
        .filter(Product::organization_id.eq(organization_id))
        .count()
        .await?;

    let recent_orders = Order::query()
        .filter(Order::organization_id.eq(organization_id))
        .with(Order::customer)
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard/Index",
        props! {
            ordersCount => orders_count,
            openOrders => open_orders,
            revenue => revenue,
            customersCount => customers_count,
            productsCount => products_count,
            recentOrders => recent_orders,
        },
    ))
}
