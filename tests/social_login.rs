use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn people_can_sign_up_with_google(app: Application) {
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Taylor Otwell")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();

    social.assert_redirected(Provider::GOOGLE);

    let response = app.get("/auth/google/callback").await;

    response.assert_redirect_to("/messages").assert_authenticated();

    app.get("/messages").with_cookies_from(&response).await.assert_ok();

    app.assert_database_has(
        "users",
        json!({ "email": "taylor@example.com", "provider": "google", "provider_id": "google-123" }),
    )
    .await;
}

#[laravel::test]
async fn returning_users_are_found_by_their_google_id(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: "old@example.com",
        provider: Provider::GOOGLE,
        provider_id: "google-123",
    })
    .await?;

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("new@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/messages")
        .assert_authenticated_as(&user);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_existing_unverified_account_is_linked_and_its_password_cleared(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().unverified() { email: "taylor@example.com" }).await?;

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("taylor@example.com"),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;

    assert!(user.password.is_none());
    assert!(user.email_verified_at.is_some());
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));

    Ok(())
}

#[laravel::test]
async fn an_unverified_google_email_is_refused(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").unverified_email("taylor@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn cancelling_on_google_returns_to_the_login_page(app: Application) {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
