use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::models::{Customer, Order, OrderItem, OrderStatus, Product, User};

pub mod order_items;
pub mod shipments;

#[laravel::query]
#[derive(Serialize)]
pub struct OrderFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub status: Option<OrderStatus>,
}

#[laravel::input]
#[validate(anyone)]
pub struct OrderLineInput {
    #[validate(required, exists(Product::id))]
    pub product_id: i64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreOrder {
    #[validate(required, exists(Customer::id))]
    pub customer_id: i64,
    #[validate(required, min_items(1))]
    pub items: Vec<OrderLineInput>,
}

#[laravel::input(fills = Order)]
#[validate(anyone)]
pub struct UpdateOrder {
    pub status: OrderStatus,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Page> {
    let mut query = Order::query().filter(Order::organization_id.eq(user.organization_id));

    if let Some(status) = filters.status {
        query = query.filter(Order::status.eq(status));
    }

    if let Some(search) = filters.search.as_deref() {
        let matching_customers = Customer::query()
            .filter(Customer::organization_id.eq(user.organization_id))
            .filter(Customer::name.contains(search) | Customer::email.contains(search))
            .select_column(Customer::id);

        query = query.filter(Order::customer_id.is_in(matching_customers));
    }

    let orders = query
        .with(Order::customer)
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .paginate(15)
        .await?
        .with_query_string();

    Ok(inertia::render("Orders/Index", props! { orders, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let customers = Customer::query()
        .filter(Customer::organization_id.eq(user.organization_id))
        .order_by(Customer::name)
        .get()
        .await?;

    let products = Product::query()
        .filter(Product::organization_id.eq(user.organization_id))
        .order_by(Product::name)
        .get()
        .await?;

    Ok(inertia::render("Orders/Create", props! { customers, products }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreOrder>,
) -> laravel::Result<Redirect> {
    let organization_id = user.organization_id;

    let order = db::transaction_with_attempts(3, async |_| {
        let customer = Customer::find_or_fail(form.customer_id).await?;
        laravel::abort_if(customer.organization_id != organization_id, 404)?;

        let mut total = Decimal::default();
        let mut lines = Vec::with_capacity(form.items.len());

        for line in &form.items {
            let product = Product::find_or_fail(line.product_id).await?;
            laravel::abort_if(product.organization_id != organization_id, 404)?;
            laravel::abort_if(product.stock_quantity < line.quantity, 422)?;

            total += &product.price * Decimal::from(line.quantity);
            lines.push((product, line.quantity));
        }

        let order = create!(Order {
            organization_id,
            customer: &customer,
            total,
            placed_at: laravel::now(),
        })
        .await?;

        for (mut product, quantity) in lines {
            create!(OrderItem {
                order: &order,
                product: &product,
                quantity,
                unit_price: product.price.clone(),
            })
            .await?;

            update!(product { stock_quantity -= quantity }).await?;
        }

        Ok::<_, laravel::Error>(order)
    })
    .await?;

    Ok(Redirect::to(format!("/orders/{}", order.id)).with("status", "Order placed."))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut order: Order) -> laravel::Result<Page> {
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;

    order
        .load((Order::customer, Order::items.with(OrderItem::product), Order::shipments))
        .await?;

    let products = Product::query()
        .filter(Product::organization_id.eq(user.organization_id))
        .order_by(Product::name)
        .get()
        .await?;

    Ok(inertia::render("Orders/Show", props! { order, products }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<UpdateOrder>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;

    let was_cancelled = order.status == OrderStatus::Cancelled;

    db::transaction(async |_| {
        update!(order { ..input }).await?;

        if !was_cancelled && order.status == OrderStatus::Cancelled {
            actions::orders::restock(&order).await?;
        }

        if was_cancelled && order.status != OrderStatus::Cancelled {
            actions::orders::reserve(&order).await?;
        }

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(Redirect::to(format!("/orders/{}", order.id)).with("status", "Order updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, order: Order) -> laravel::Result<Redirect> {
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;

    db::transaction(async |_| {
        if order.status != OrderStatus::Cancelled {
            actions::orders::restock(&order).await?;
        }

        order.clone().delete().await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(Redirect::to("/orders").with("status", "Order deleted."))
}
