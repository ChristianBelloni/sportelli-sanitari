mod app;
mod db;

pub async fn serve() -> Result<(), anyhow::Error> {
    tracing_subscriber::fmt().init();
    app::run().await
}
