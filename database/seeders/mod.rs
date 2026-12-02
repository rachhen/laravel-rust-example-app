use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::{Address, Customer, Membership, Order, OrderItem, Organization, Plan, Product, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let acme = create!(Organization {
        name: "Acme OMS",
        plan: Plan::Pro,
    })
    .await?;

    let globex = create!(Organization {
        name: "Globex",
        plan: Plan::Free,
    })
    .await?;

    let acme_admin = create!(User::factory() {
        organization: &acme,
        name: "Acme Admin",
        email: "admin@oms.test",
        email_verified_at: laravel::now(),
        password: "password",
    })
    .await?;

    create!(Membership {
        user_id: acme_admin.id,
        organization_id: acme.id,
    })
    .await?;

    let globex_admin = create!(User::factory() {
        organization: &globex,
        name: "Globex Admin",
        email: "admin@globex.test",
        email_verified_at: laravel::now(),
        password: "password",
    })
    .await?;

    create!(Membership {
        user_id: globex_admin.id,
        organization_id: globex.id,
    })
    .await?;

    seed_orders(&acme, 5).await?;
    seed_orders(&globex, 3).await?;

    Ok(())
}

async fn seed_orders(organization: &Organization, customers: usize) -> laravel::Result<()> {
    let customers = Customer::factory()
        .count(customers)
        .for_(Customer::organization, organization)
        .create()
        .await?;

    let product_limit = if organization.plan == Plan::Free { 4 } else { 6 };
    let products = Product::factory()
        .count(product_limit)
        .for_(Product::organization, organization)
        .create()
        .await?;

    for customer in &customers {
        Address::factory()
            .count(2)
            .for_(Address::customer, customer)
            .create()
            .await?;
    }

    for (index, customer) in customers.iter().enumerate() {
        let quantity = index as i64 % 3 + 1;
        let picks = [
            &products[index % products.len()],
            &products[(index + 2) % products.len()],
        ];

        let mut total = Decimal::default();
        for product in picks {
            total += &product.price * Decimal::from(quantity);
        }

        let order = create!(Order::factory() {
            organization,
            customer,
            total,
        })
        .await?;

        for product in picks {
            create!(OrderItem::factory() {
                order: &order,
                product,
                quantity,
                unit_price: product.price.clone(),
            })
            .await?;
        }
    }

    Ok(())
}
