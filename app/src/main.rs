pub mod errors;
pub mod extract;
pub mod pattern;
pub mod transform;

use tokio;

use crate::{
    extract::RavelryClient,
    transform::{get_pattern_full_list_from_file, test_stuff},
};

#[tokio::main]
async fn main() -> Result<(), String> {
    // let r_client = RavelryClient::build().await.map_err(|e| e.to_string())?;
    // let list = get_pattern_full_list_from_file().map_err(|e| e.to_string())?;
    // let items = r_client
    //     .parse_pattern_items(&list)
    //     .await
    //     .map_err(|e| e.to_string())?;

    test_stuff();
    Ok(())
}
