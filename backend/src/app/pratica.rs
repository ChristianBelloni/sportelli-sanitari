use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use axum_login::AuthSession;
use shared::credentials::User;

use crate::{
    app::{AppState, auth::Backend},
    db::group::DBGroup,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/me", post(me))
        .route("/open_pratica", post(open_pratica))
}

async fn me(session: AuthSession<Backend>, State(state): State<AppState>) -> impl IntoResponse {
    match session.user {
        Some(user) => {
            let Ok(Some(group)) = DBGroup::get_by_id(user.group_id, &state.pool).await else {
                return StatusCode::UNAUTHORIZED.into_response();
            };
            Json(User {
                username: user.username,
                group_name: group.name,
            })
            .into_response()
        }
        None => StatusCode::UNAUTHORIZED.into_response(),
    }
}

async fn open_pratica(State(state): State<AppState>) {}
