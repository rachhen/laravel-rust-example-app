use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Membership, User};

#[laravel::input]
#[validate(anyone)]
pub struct InviteMember {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<InviteMember>,
) -> laravel::Result<Redirect> {
    let teammate = create!(User {
        organization_id: user.organization_id,
        name: &input.name,
        email: &input.email,
        password: &input.password,
    })
    .await?;

    create!(Membership {
        user_id: teammate.id,
        organization_id: user.organization_id,
    })
    .await?;

    Ok(Redirect::to("/settings").with("status", "Teammate added. Share their sign-in details with them."))
}

pub async fn destroy(Authenticated(current): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    laravel::abort_if(user.organization_id != current.organization_id, 404)?;
    laravel::abort_if(user.id == current.id, 422)?;

    user.delete().await?;

    Ok(Redirect::to("/settings").with("status", "Teammate removed."))
}
