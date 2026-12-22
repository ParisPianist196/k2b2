pub mod extract;
use tokio;

#[tokio::main]
async fn main() {
    println!("Hello, world!");
    extract::fetch_patterns().await;
}
