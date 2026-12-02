use app::models::Organization;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_renders_for_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = create!(User::factory() { organization: &organization }).await?;

    app.get("/dashboard").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_open_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}
