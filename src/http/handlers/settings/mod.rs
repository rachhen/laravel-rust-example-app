use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Membership, Organization, User};

pub mod members;
pub mod organization;
pub mod plan;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let organization = Organization::find_or_fail(user.organization_id).await?;

    let members = User::query()
        .filter(User::organization_id.eq(user.organization_id))
        .order_by(User::name)
        .get()
        .await?;

    let workspace_ids = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::organization_id)
        .await?;

    let workspaces = if workspace_ids.is_empty() {
        vec![organization.clone()]
    } else {
        Organization::query()
            .filter(Organization::id.is_in(workspace_ids))
            .order_by(Organization::name)
            .get()
            .await?
    };

    Ok(inertia::render(
        "Settings/Show",
        props! { organization, members, workspaces },
    ))
}
