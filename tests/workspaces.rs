use app::models::{Membership, Organization, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_workspace_can_be_created_and_becomes_active(app: Application) -> laravel::Result<()> {
    let original = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &original }).await?;

    app.post("/workspaces")
        .acting_as(&user)
        .form([("name", "Second Workspace")])
        .await
        .assert_redirect_to("/dashboard");

    let second = Organization::query()
        .filter(Organization::name.eq("Second Workspace"))
        .first_or_fail()
        .await?;
    let updated = User::find_or_fail(user.id).await?;

    assert_eq!(updated.organization_id, second.id);
    assert!(
        Membership::query()
            .filter(Membership::user_id.eq(user.id))
            .filter(Membership::organization_id.eq(second.id))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn a_user_can_switch_between_their_workspaces(app: Application) -> laravel::Result<()> {
    let first = Organization::factory().create().await?;
    let second = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &first }).await?;

    create!(Membership {
        user_id: user.id,
        organization_id: first.id,
    })
    .await?;
    create!(Membership {
        user_id: user.id,
        organization_id: second.id,
    })
    .await?;

    app.put("/workspace")
        .acting_as(&user)
        .form([("organization_id", second.id.to_string())])
        .await
        .assert_redirect_to("/dashboard");

    assert_eq!(User::find_or_fail(user.id).await?.organization_id, second.id);

    Ok(())
}

#[laravel::test]
async fn users_cannot_switch_to_a_workspace_they_do_not_belong_to(app: Application) -> laravel::Result<()> {
    let own = Organization::factory().create().await?;
    let other = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &own }).await?;

    create!(Membership {
        user_id: user.id,
        organization_id: own.id,
    })
    .await?;

    app.put("/workspace")
        .acting_as(&user)
        .form([("organization_id", other.id.to_string())])
        .await
        .assert_status(404);

    assert_eq!(User::find_or_fail(user.id).await?.organization_id, own.id);

    Ok(())
}
