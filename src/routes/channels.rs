use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("chat", chat);
}

async fn chat(_user: Authenticated<User>) -> bool {
    true
}
