use std::time::Duration;

use axum::Router;
use axum_login::{AuthManagerLayerBuilder, tower_sessions::*};
use axum_messages::MessagesManagerLayer;
use sqlx::PgPool;
use tokio::{net::TcpListener, signal::unix::SignalKind, task::AbortHandle};
use tower_http::trace::TraceLayer;
use tower_sessions_sqlx_store::PostgresStore;

use crate::app::auth::Backend;

mod auth;
mod pratica;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

pub async fn run() -> anyhow::Result<()> {
    let connection_str = std::env::var("CONNECTION_STR")
        .unwrap_or(String::from("postgres://ss:ss@localhost/sportelli_db"));
    let superuser_password = std::env::var("SUPERUSER_PASSW").unwrap_or("superuser".into());
    let db = crate::db::pool(&connection_str, &superuser_password).await?;

    let session_store = PostgresStore::new(db.clone());
    session_store.migrate().await?;
    let deletion_task = tokio::task::spawn(
        session_store
            .clone()
            .continuously_delete_expired(Duration::from_secs(60)),
    );

    let session_layer = SessionManagerLayer::new(session_store).with_expiry(Expiry::OnInactivity(
        axum_login::tower_sessions::cookie::time::Duration::seconds(30),
    ));

    let backend = Backend::new(db.clone());

    let auth_layer = AuthManagerLayerBuilder::new(backend, session_layer).build();

    let trace_layer = TraceLayer::new_for_http();

    let app = pratica::routes()
        .merge(auth::routes())
        .layer(MessagesManagerLayer)
        .layer(auth_layer)
        .layer(trace_layer)
        .with_state(AppState { pool: db });

    let listener = TcpListener::bind("[::]:3000").await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(deletion_task.abort_handle()))
        .await?;
    deletion_task.await??;
    Ok(())
}

async fn shutdown_signal(deletion_task: AbortHandle) {
    let ctrl_c = tokio::signal::ctrl_c();

    let mut terminate = tokio::signal::unix::signal(SignalKind::terminate()).unwrap();
    let terminate = terminate.recv();

    tokio::select! {
        _ = ctrl_c => { deletion_task.abort(); },
        _ = terminate => { deletion_task.abort(); }
    };
}
