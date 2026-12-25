pub mod clients;
pub mod helpers;
pub mod structs;

use tokio;

use crate::{clients::routes_client::RoutesClient, helpers::util::e_fn};

#[tokio::main]
async fn main() -> Result<(), String> {
    let client = RoutesClient::build().await.map_err(e_fn)?;
    let listener = tokio::net::TcpListener::bind(client.addr).await.unwrap();
    axum::serve(listener, client.app).await.unwrap();
    Ok(())
}
