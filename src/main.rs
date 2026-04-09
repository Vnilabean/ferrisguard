#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    ferrisguard::run().await?;
    Ok(())
}
