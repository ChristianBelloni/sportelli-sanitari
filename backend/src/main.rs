#[tokio::main]
async fn main() -> anyhow::Result<()> {
    backend::serve().await
}
