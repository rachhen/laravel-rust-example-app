use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Organization, Plan, Product, User};

const FREE_PLAN_PRODUCT_LIMIT: u64 = 5;

#[laravel::query]
#[derive(Serialize)]
pub struct ProductFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct StoreProduct {
    #[validate(required, max_length(255), unique(Product::sku))]
    pub sku: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub price: Decimal,
    #[validate(min_value(0))]
    pub stock_quantity: i64,
    #[validate(min_value(0))]
    pub low_stock_threshold: i64,
}

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct UpdateProduct {
    #[validate(required, max_length(255))]
    pub sku: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub price: Decimal,
    #[validate(min_value(0))]
    pub stock_quantity: i64,
    #[validate(min_value(0))]
    pub low_stock_threshold: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ProductFilters>,
) -> laravel::Result<Page> {
    let mut query = Product::query().filter(Product::organization_id.eq(user.organization_id));

    if let Some(search) = filters.search.as_deref() {
        query = query.filter(Product::name.contains(search) | Product::sku.contains(search));
    }

    let products = query.order_by(Product::name).paginate(15).await?.with_query_string();

    Ok(inertia::render("Products/Index", props! { products, filters }))
}

pub async fn create() -> Page {
    inertia::render("Products/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreProduct>,
) -> laravel::Result<Redirect> {
    let organization = Organization::find_or_fail(user.organization_id).await?;

    if organization.plan == Plan::Free {
        let count = Product::query()
            .filter(Product::organization_id.eq(user.organization_id))
            .count()
            .await?;

        if count >= FREE_PLAN_PRODUCT_LIMIT {
            return Ok(Redirect::to("/products/create").with(
                "error",
                "The Free plan is limited to 5 products. Upgrade to Pro to add more.",
            ));
        }
    }

    create!(Product {
        organization_id: user.organization_id,
        ..input
    })
    .await?;

    Ok(Redirect::to("/products").with("status", "Product created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Page> {
    laravel::abort_if(product.organization_id != user.organization_id, 404)?;

    Ok(inertia::render("Products/Edit", props! { product }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
    Valid(input): Valid<UpdateProduct>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(product.organization_id != user.organization_id, 404)?;

    update!(product { ..input }).await?;

    Ok(Redirect::to("/products").with("status", "Product updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Redirect> {
    laravel::abort_if(product.organization_id != user.organization_id, 404)?;

    product.delete().await?;

    Ok(Redirect::to("/products").with("status", "Product deleted."))
}
