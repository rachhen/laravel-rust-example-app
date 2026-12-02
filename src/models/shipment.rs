use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Order;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShipmentStatus {
    Pending,
    Shipped,
    Delivered,
}

#[model]
pub struct Shipment {
    pub id: i64,
    pub order_id: i64,
    pub carrier: String,
    pub tracking_number: Option<String>,
    #[default]
    pub status: ShipmentStatus,
    pub shipped_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,
}

#[factory(Shipment)]
pub struct ShipmentFactory;

impl ShipmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Shipment> {
        create!(Shipment {
            order: Order::factory(),
            carrier: fake.company(),
        })
    }
}
