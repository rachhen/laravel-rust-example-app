use app::models::{Organization, Plan, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_settings_page_renders(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.get("/settings").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_workspace_can_be_renamed(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.put("/settings/organization")
        .acting_as(&user)
        .form([("name", "Renamed Workspace")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "organizations",
        json!({ "id": organization.id, "name": "Renamed Workspace" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_workspace_can_upgrade_to_pro(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.post("/settings/plan")
        .acting_as(&user)
        .form([("plan", "pro")])
        .await
        .assert_redirect();

    assert_eq!(Organization::find_or_fail(organization.id).await?.plan, Plan::Pro);

    Ok(())
}

#[laravel::test]
async fn downgrading_is_blocked_when_over_the_free_product_limit(app: Application) -> laravel::Result<()> {
    let organization = create!(Organization::factory() { plan: Plan::Pro }).await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    for _ in 0..6 {
        create!(Product::factory() { organization: &organization }).await?;
    }

    app.post("/settings/plan")
        .acting_as(&user)
        .form([("plan", "free")])
        .await
        .assert_redirect_to("/settings");

    assert_eq!(Organization::find_or_fail(organization.id).await?.plan, Plan::Pro);

    Ok(())
}

#[laravel::test]
async fn a_teammate_can_be_added_to_the_workspace(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.post("/settings/members")
        .acting_as(&user)
        .form([
            ("name", "New Teammate"),
            ("email", "teammate@acme.test"),
            ("password", "password"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "users",
        json!({ "email": "teammate@acme.test", "organization_id": organization.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_teammate_can_be_removed_but_not_yourself(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let owner = create!(User::factory() { organization: &organization }).await?;
    let other = create!(User::factory() { organization: &organization }).await?;

    app.delete(format!("/settings/members/{}", other.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert!(User::find(other.id).await?.is_none());

    app.delete(format!("/settings/members/{}", owner.id))
        .acting_as(&owner)
        .await
        .assert_status(422);

    Ok(())
}
