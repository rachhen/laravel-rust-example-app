use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Address, AddressKind, Customer, User};

#[laravel::input]
#[validate(anyone)]
pub struct StoreAddress {
    pub kind: AddressKind,
    #[validate(required, max_length(255))]
    pub line_1: String,
    #[validate(max_length(255))]
    pub line_2: Option<String>,
    #[validate(required, max_length(255))]
    pub city: String,
    #[validate(max_length(255))]
    pub state: Option<String>,
    #[validate(required, max_length(32))]
    pub postcode: String,
    #[validate(required, max_length(255))]
    pub country: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    customer: Customer,
    Valid(input): Valid<StoreAddress>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(customer.organization_id != user.organization_id, 404)?;

    create!(Address {
        customer: &customer,
        kind: input.kind,
        line_1: input.line_1,
        line_2: input.line_2,
        city: input.city,
        state: input.state,
        postcode: input.postcode,
        country: input.country,
    })
    .await?;

    Ok(Redirect::to(format!("/customers/{}", customer.id)).with("status", "Address added."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    customer: Customer,
    address: Address,
) -> laravel::Result<Redirect> {
    laravel::abort_if(customer.organization_id != user.organization_id, 404)?;
    laravel::abort_if(address.customer_id != customer.id, 404)?;

    address.delete().await?;

    Ok(Redirect::to(format!("/customers/{}", customer.id)).with("status", "Address removed."))
}
