use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Organization, Plan, Product, User};

const FREE_PLAN_PRODUCT_LIMIT: u64 = 5;

#[laravel::input]
#[validate(anyone)]
pub struct ChangePlan {
    pub plan: Plan,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ChangePlan>,
) -> laravel::Result<Redirect> {
    let mut organization = Organization::find_or_fail(user.organization_id).await?;

    if input.plan == Plan::Free {
        let products = Product::query()
            .filter(Product::organization_id.eq(user.organization_id))
            .count()
            .await?;

        if products > FREE_PLAN_PRODUCT_LIMIT {
            return Ok(Redirect::to("/settings").with(
                "error",
                "Remove products down to 5 before downgrading to the Free plan.",
            ));
        }
    }

    update!(organization { plan: input.plan }).await?;

    let message = match input.plan {
        Plan::Pro => "Workspace upgraded to Pro.",
        Plan::Free => "Workspace moved to the Free plan.",
    };

    Ok(Redirect::to("/settings").with("status", message))
}
