use crate::{
    app::AppState,
    db::{group::DBGroup, user::DBUser},
};
use axum::{
    Form, Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::post,
};
use axum_login::{AuthSession, AuthUser, AuthnBackend, AuthzBackend};
use shared::credentials::{Credentials, NewUser, User};
use sqlx::PgPool;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/register", post(register))
}

async fn register(
    State(state): State<AppState>,
    session: AuthSession<Backend>,
    Form(creds): Form<NewUser>,
) -> impl IntoResponse {
    let Some(user) = session.user else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let Ok(su_group) = DBGroup::get_superuser_group(&state.pool).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    if user.group_id != su_group.group_id {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let Ok(Some(destination_group)) = DBGroup::get_by_name(&creds.group_name, &state.pool).await
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let username = creds.username.clone();

    if DBUser::insert_user(
        destination_group.group_id,
        creds.username,
        password_auth::generate_hash(creds.password),
        &state.pool,
    )
    .await
    .is_err()
    {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    Json(User {
        username,
        group_name: destination_group.name,
    })
    .into_response()
}

async fn login(
    State(state): State<AppState>,
    mut session: AuthSession<Backend>,
    Form(creds): Form<Credentials>,
) -> impl IntoResponse {
    let user = match session.authenticate(creds.clone()).await {
        Ok(Some(user)) => user,
        _ => return StatusCode::UNAUTHORIZED.into_response(),
    };
    if session.login(&user).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let Ok(Some(group)) = DBGroup::get_by_id(user.group_id, &state.pool).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    Json(User {
        username: user.username,
        group_name: group.name,
    })
    .into_response()
}

async fn logout(mut session: AuthSession<Backend>) -> Result<StatusCode, StatusCode> {
    session
        .logout()
        .await
        .map(|_| StatusCode::OK)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

impl AuthUser for DBUser {
    type Id = i32;

    fn id(&self) -> Self::Id {
        self.user_id
    }

    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }
}

#[derive(Debug, Clone)]
pub struct Backend {
    db: PgPool,
}

impl Backend {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error(transparent)]
    TaskJoin(#[from] tokio::task::JoinError),
}

impl AuthnBackend for Backend {
    type User = DBUser;

    type Credentials = Credentials;

    type Error = Error;

    async fn authenticate(
        &self,
        creds: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {
        let user = DBUser::get_by_username(&creds.username, &self.db).await?;

        tokio::task::spawn_blocking(move || {
            Ok(user.filter(|user| {
                password_auth::verify_password(creds.password, &user.password_hash).is_ok()
            }))
        })
        .await?
    }

    async fn get_user(
        &self,
        user_id: &axum_login::UserId<Self>,
    ) -> Result<Option<Self::User>, Self::Error> {
        Ok(DBUser::get_by_id(*user_id, &self.db).await?)
    }
}

impl AuthzBackend for Backend {
    type Permission = u64;
}
