use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Customer;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AddressKind {
    Shipping,
    Billing,
}

#[model]
pub struct Address {
    pub id: i64,
    pub customer_id: i64,
    pub kind: AddressKind,
    pub line_1: String,
    pub line_2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postcode: String,
    pub country: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
}

#[factory(Address)]
pub struct AddressFactory;

impl AddressFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Address> {
        create!(Address {
            customer: Customer::factory(),
            kind: AddressKind::Shipping,
            line_1: fake.street_address(),
            city: fake.city(),
            state: fake.state(),
            postcode: fake.postal_code(),
            country: fake.country(),
        })
    }
}
