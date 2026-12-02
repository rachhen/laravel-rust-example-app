use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions;
use crate::models::{Order, OrderItem, OrderStatus, Product, User};

#[laravel::input]
#[validate(anyone)]
pub struct NewOrderItem {
    #[validate(required, exists(Product::id))]
    pub product_id: i64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(form): Valid<NewOrderItem>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;
    laravel::abort_if(order.status == OrderStatus::Cancelled, 422)?;

    db::transaction(async |_| {
        let mut product = Product::find_or_fail(form.product_id).await?;
        laravel::abort_if(product.organization_id != user.organization_id, 404)?;
        laravel::abort_if(product.stock_quantity < form.quantity, 422)?;

        create!(OrderItem {
            order: &order,
            product: &product,
            quantity: form.quantity,
            unit_price: product.price.clone(),
        })
        .await?;

        update!(product { stock_quantity -= form.quantity }).await?;

        let total = actions::orders::recalculate_total(&order).await?;
        update!(order { total }).await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(Redirect::to(format!("/orders/{}", order.id)).with("status", "Line item added."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    order_item: OrderItem,
) -> laravel::Result<Redirect> {
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;
    laravel::abort_if(order_item.order_id != order.id, 404)?;
    laravel::abort_if(order.status == OrderStatus::Cancelled, 422)?;

    db::transaction(async |_| {
        let mut product = Product::find_or_fail(order_item.product_id).await?;
        update!(product { stock_quantity += order_item.quantity }).await?;

        order_item.delete().await?;

        let total = actions::orders::recalculate_total(&order).await?;
        update!(order { total }).await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(Redirect::to(format!("/orders/{}", order.id)).with("status", "Line item removed."))
}
