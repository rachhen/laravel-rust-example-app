use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/orders").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/orders").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_are_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn registration_creates_an_organization_and_logs_in(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("organization_name", "New Co"),
            ("name", "Owner"),
            ("email", "owner@new.test"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await;

    response.assert_redirect_to("/dashboard");

    app.assert_database_has("organizations", json!({ "name": "New Co", "plan": "free" }))
        .await;
    app.assert_database_has("users", json!({ "email": "owner@new.test" }))
        .await;

    app.get("/orders").with_cookies_from(&response).await.assert_ok();

    Ok(())
}
