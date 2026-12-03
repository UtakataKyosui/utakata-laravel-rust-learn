use app::events::MessageSent;
use app::models::{Message, User};
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/messages").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_chat_lists_recent_messages_without_emails(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let author = User::factory().create().await?;
    create!(Message::factory() { user: &author, body: "こんにちは" }).await?;

    app.get("/messages")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("chat/Index")
        .has_count("messages", 1)
        .first("messages", |message| {
            message
                .equals("body", "こんにちは")
                .equals("user.name", &author.name)
                .missing("user.email")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn users_can_send_a_message(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();

    app.post("/messages")
        .acting_as(&user)
        .form([("body", "はじめまして")])
        .await
        .assert_redirect_to("/messages");

    app.assert_database_has("messages", json!({ "user_id": user.id, "body": "はじめまして" }))
        .await;

    broadcasts.assert_broadcasted_where::<MessageSent>(|event| event.channels == ["private-chat"]);

    Ok(())
}

#[laravel::test]
async fn an_empty_message_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();

    app.post("/messages")
        .acting_as(&user)
        .form([("body", "")])
        .await
        .assert_invalid(&["body"]);

    app.assert_database_count("messages", 0).await;
    broadcasts.assert_nothing_broadcasted();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_subscribe_to_the_chat_channel(app: Application) {
    app.post("/broadcasting/auth")
        .form([("socket_id", "1234.5678"), ("channel_name", "private-chat")])
        .await
        .assert_forbidden();
}
