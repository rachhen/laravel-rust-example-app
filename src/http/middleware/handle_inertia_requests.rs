use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Organization, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let organization = match &user {
            Some(user) => Organization::find(user.organization_id).await?,
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            error => request.session().ok().and_then(|session| session.get::<String>("error")),
            user => user,
            organization => organization,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
