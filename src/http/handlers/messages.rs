use laravel::broadcast::{self, Channel};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::events::MessageSent;
use crate::models::{Message, User};

const HISTORY_LIMIT: u64 = 100;

#[laravel::input(fills = Message)]
#[validate(authenticated)]
pub struct NewMessage {
    #[validate(required, max_length(2000))]
    pub body: String,
}

#[laravel::auth::page(home)]
pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "chat/Index",
        props! {
            messages => inertia::lazy(async || recent_messages().await)
                .live(inertia::on_channel::<MessageSent>(Channel::private("chat")?)),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewMessage>,
) -> laravel::Result<Redirect> {
    let message = create!(Message { user: &user, ..input }).await?;

    broadcast::event(MessageSent { message_id: message.id })
        .to_others()
        .await?;

    Ok(redirect!(index))
}

async fn recent_messages() -> laravel::Result<Vec<Value>> {
    let mut messages = Message::query()
        .with(Message::user)
        .order_by(Message::id.desc())
        .limit(HISTORY_LIMIT)
        .get()
        .await?;

    messages.reverse();

    Ok(messages
        .iter()
        .map(|message| {
            json!({
                "id": message.id,
                "body": message.body,
                "created_at": message.created_at,
                "user": {
                    "id": message.user.id,
                    "name": message.user.name,
                    "avatar": message.user.avatar,
                },
            })
        })
        .collect())
}
