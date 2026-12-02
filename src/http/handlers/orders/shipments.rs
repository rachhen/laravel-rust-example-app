use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Order, OrderStatus, Shipment, ShipmentStatus, User};

#[laravel::input]
#[validate(anyone)]
pub struct StoreShipment {
    #[validate(required, max_length(255))]
    pub carrier: String,
    #[validate(max_length(255))]
    pub tracking_number: Option<String>,
}

#[laravel::input(fills = Shipment)]
#[validate(anyone)]
pub struct UpdateShipment {
    pub status: ShipmentStatus,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<StoreShipment>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;

    create!(Shipment {
        order: &order,
        carrier: input.carrier,
        tracking_number: input.tracking_number,
    })
    .await?;

    if matches!(
        order.status,
        OrderStatus::Pending | OrderStatus::Paid | OrderStatus::Fulfilling
    ) {
        update!(order {
            status: OrderStatus::Shipped
        })
        .await?;
    }

    Ok(Redirect::to(format!("/orders/{}", order.id)).with("status", "Shipment added."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut shipment: Shipment,
    Valid(input): Valid<UpdateShipment>,
) -> laravel::Result<Redirect> {
    let mut order = Order::find_or_fail(shipment.order_id).await?;
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;

    update!(shipment { ..input }).await?;

    if order.status != OrderStatus::Cancelled {
        match shipment.status {
            ShipmentStatus::Delivered => {
                update!(order {
                    status: OrderStatus::Delivered
                })
                .await?
            }
            ShipmentStatus::Shipped => {
                if matches!(
                    order.status,
                    OrderStatus::Pending | OrderStatus::Paid | OrderStatus::Fulfilling
                ) {
                    update!(order {
                        status: OrderStatus::Shipped
                    })
                    .await?;
                }
            }
            ShipmentStatus::Pending => {}
        }
    }

    Ok(Redirect::to(format!("/orders/{}", shipment.order_id)).with("status", "Shipment updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, shipment: Shipment) -> laravel::Result<Redirect> {
    let order = Order::find_or_fail(shipment.order_id).await?;
    laravel::abort_if(order.organization_id != user.organization_id, 404)?;

    let order_id = shipment.order_id;
    shipment.delete().await?;

    Ok(Redirect::to(format!("/orders/{order_id}")).with("status", "Shipment removed."))
}
