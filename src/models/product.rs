use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{OrderItem, Organization};

#[model]
pub struct Product {
    pub id: i64,
    pub organization_id: i64,
    pub sku: String,
    pub name: String,
    pub price: Decimal,
    #[default]
    pub stock_quantity: i64,
    #[default]
    pub low_stock_threshold: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub order_items: HasMany<OrderItem>,
}

impl Product {
    pub fn is_low_stock(&self) -> bool {
        self.stock_quantity <= self.low_stock_threshold
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            organization: Organization::factory(),
            sku: fake.unique().alphanumeric(8),
            name: fake.words(3),
            price: fake.decimal(1..=999, 2),
            stock_quantity: fake.number(0..=100),
            low_stock_threshold: 5,
        })
    }
}
