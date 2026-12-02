use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Organization, User};

#[laravel::input(fills = Organization)]
#[validate(anyone)]
pub struct UpdateOrganization {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<UpdateOrganization>,
) -> laravel::Result<Redirect> {
    let mut organization = Organization::find_or_fail(user.organization_id).await?;

    update!(organization { ..input }).await?;

    Ok(Redirect::to("/settings").with("status", "Workspace renamed."))
}
