use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::{messages, sessions};
use crate::models::User;

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(sessions::create)),
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(redirect!(sessions::create).with("status", "メールアドレスを確認できませんでした。"));
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(messages::index, ()))
}

async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if let Some(mut user) = linked {
        update!(user {
            avatar: &profile.avatar
        })
        .await?;
        return Ok(Some(user));
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };

    if let Some(mut user) = User::first_where(User::email.eq(email)).await? {
        // An unverified account may have been registered by someone else; drop its password before linking...
        if user.email_verified_at.is_none() {
            update!(user {
                password: None,
                email_verified_at: laravel::now()
            })
            .await?;
        }

        if user.provider.is_none() {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id,
                avatar: &profile.avatar,
            })
            .await?;
        }

        return Ok(Some(user));
    }

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(email),
        email,
        email_verified_at: laravel::now(),
        provider: &profile.provider,
        provider_id: &profile.id,
        avatar: &profile.avatar,
    })
    .await?;

    Ok(Some(user))
}
