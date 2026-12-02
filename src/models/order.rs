use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, OrderItem, Organization, Shipment};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Paid,
    Fulfilling,
    Shipped,
    Delivered,
    Cancelled,
}

#[model]
pub struct Order {
    pub id: i64,
    pub organization_id: i64,
    pub customer_id: i64,
    #[default]
    pub status: OrderStatus,
    pub total: Decimal,
    pub placed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[has_many]
    pub items: HasMany<OrderItem>,
    #[has_many]
    pub shipments: HasMany<Shipment>,
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            organization: Organization::factory(),
            customer: Customer::factory(),
            total: fake.decimal(10..=5000, 2),
            placed_at: laravel::now(),
        })
    }
}
