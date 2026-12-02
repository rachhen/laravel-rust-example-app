use laravel::model::update;
use laravel::numeric::Decimal;

use crate::models::{Order, OrderItem, Product};

/// Returns every reserved unit on the order to its product's stock.
pub async fn restock(order: &Order) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;

    for item in items {
        let mut product = Product::find_or_fail(item.product_id).await?;
        update!(product { stock_quantity += item.quantity }).await?;
    }

    Ok(())
}

/// Reserves stock for every item on the order, for example when re-opening a cancelled order.
pub async fn reserve(order: &Order) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;

    for item in items {
        let mut product = Product::find_or_fail(item.product_id).await?;
        laravel::abort_if(product.stock_quantity < item.quantity, 422)?;
        update!(product { stock_quantity -= item.quantity }).await?;
    }

    Ok(())
}

/// The sum of every line on the order.
pub async fn recalculate_total(order: &Order) -> laravel::Result<Decimal> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;

    Ok(items
        .iter()
        .map(|item| &item.unit_price * Decimal::from(item.quantity))
        .sum())
}
