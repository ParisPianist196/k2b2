pub mod extract;
pub mod pattern;
use tokio;

#[tokio::main]
async fn main() -> Result<(), String> {
    // extract::fetch_patterns().await?;
    Ok(())
}
