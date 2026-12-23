pub mod errors;
pub mod extract;
pub mod pattern;
pub mod transform;

use tokio;

use crate::{extract::RavelryClient, transform::get_pattern_full_list_from_file};

#[tokio::main]
async fn main() -> Result<(), String> {
    let r_client = match RavelryClient::build().await {
        Ok(v) => v,
        Err(error) => {
            eprintln!("Failed to read file: {}", error);
            return Err("oops".to_string());
        }
    };
    let list = match get_pattern_full_list_from_file() {
        Ok(s) => s,
        Err(e) => return Err("Couldn't get patterns 3: ".to_string() + &e.to_string()),
    };
    let items = r_client
        .parse_pattern_items(&list)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}
