use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Membership, Organization, Plan, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreWorkspace {
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchWorkspace {
    #[validate(required, exists(Organization::id))]
    pub organization_id: i64,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StoreWorkspace>) -> laravel::Result<Redirect> {
    let organization = create!(Organization {
        name: &input.name,
        plan: Plan::Free,
    })
    .await?;

    create!(Membership {
        user_id: user.id,
        organization_id: organization.id,
    })
    .await?;

    let mut record = User::find_or_fail(user.id).await?;
    update!(record {
        organization: &organization
    })
    .await?;

    Ok(Redirect::to("/dashboard").with("status", format!("Created {}.", organization.name)))
}

pub async fn switch(user: Authenticated<User>, Valid(input): Valid<SwitchWorkspace>) -> laravel::Result<Redirect> {
    let member = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .filter(Membership::organization_id.eq(input.organization_id))
        .exists()
        .await?;

    laravel::abort_if(!member, 404)?;

    let organization = Organization::find_or_fail(input.organization_id).await?;
    let mut record = User::find_or_fail(user.id).await?;
    update!(record {
        organization: &organization
    })
    .await?;

    Ok(Redirect::to("/dashboard").with("status", format!("Switched to {}.", organization.name)))
}
