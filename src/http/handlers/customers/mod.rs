use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Customer, User};

pub mod addresses;

#[laravel::query]
#[derive(Serialize)]
pub struct CustomerFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = Customer)]
#[validate(anyone)]
pub struct StoreCustomer {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, unique(Customer::email))]
    pub email: String,
    #[validate(max_length(50))]
    pub phone: Option<String>,
}

#[laravel::input(fills = Customer)]
#[validate(anyone)]
pub struct UpdateCustomer {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(max_length(50))]
    pub phone: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CustomerFilters>,
) -> laravel::Result<Page> {
    let mut query = Customer::query().filter(Customer::organization_id.eq(user.organization_id));

    if let Some(search) = filters.search.as_deref() {
        query = query.filter(Customer::name.contains(search) | Customer::email.contains(search));
    }

    let customers = query.order_by(Customer::name).paginate(15).await?.with_query_string();

    Ok(inertia::render("Customers/Index", props! { customers, filters }))
}

pub async fn create() -> Page {
    inertia::render("Customers/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCustomer>,
) -> laravel::Result<Redirect> {
    let customer = create!(Customer {
        organization_id: user.organization_id,
        ..input
    })
    .await?;

    Ok(Redirect::to(format!("/customers/{}", customer.id)).with("status", "Customer created."))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut customer: Customer) -> laravel::Result<Page> {
    laravel::abort_if(customer.organization_id != user.organization_id, 404)?;

    customer.load((Customer::addresses, Customer::orders)).await?;

    Ok(inertia::render("Customers/Show", props! { customer }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, customer: Customer) -> laravel::Result<Page> {
    laravel::abort_if(customer.organization_id != user.organization_id, 404)?;

    Ok(inertia::render("Customers/Edit", props! { customer }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut customer: Customer,
    Valid(input): Valid<UpdateCustomer>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(customer.organization_id != user.organization_id, 404)?;

    update!(customer { ..input }).await?;

    Ok(Redirect::to(format!("/customers/{}", customer.id)).with("status", "Customer updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, customer: Customer) -> laravel::Result<Redirect> {
    laravel::abort_if(customer.organization_id != user.organization_id, 404)?;

    customer.delete().await?;

    Ok(Redirect::to("/customers").with("status", "Customer deleted."))
}
