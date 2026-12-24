use std::fs;

use crate::{extract::RavelryClient, helpers::util::e_fn};

pub async fn get_patterns_from_api_and_save_to_file() -> Result<(), String> {
    let r_client = RavelryClient::build().await.map_err(e_fn)?;
    let list = r_client.get_patterns().await.map_err(e_fn)?;
    let items = r_client.parse_pattern_items(list).await.map_err(e_fn)?;

    fs::write(
        "./src/data/final.json",
        serde_json::to_string_pretty(&items).map_err(e_fn)?,
    )
    .unwrap();
    Ok(())
}
