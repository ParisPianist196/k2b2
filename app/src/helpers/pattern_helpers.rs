use std::fs;

use crate::{
    clients::ravelry_client::RavelryClient,
    helpers::util::e_fn,
    structs::pattern::{ApiPatternData, PatternItem, PatternWrapper},
};

pub fn get_patterns_from_final() -> Vec<PatternItem> {
    serde_json::from_str(&fs::read_to_string("./src/data/final.json").unwrap()).unwrap()
}

pub fn parse_patterns_json_to_pattern_item() -> Vec<ApiPatternData> {
    serde_json::from_str::<PatternWrapper>(&fs::read_to_string("./src/data/patterns.json").unwrap())
        .unwrap()
        .patterns
}

async fn fetch_n_most_popular_patterns_from_api(
    n: usize,
    r_client: &RavelryClient,
) -> Result<Vec<PatternItem>, String> {
    let pattern_list = r_client.get_patterns(n).await.map_err(e_fn)?;
    r_client
        .get_patterns_by_id_from_api(pattern_list)
        .await
        .map_err(e_fn)
}

pub fn write_patterns_to_final_json(items: Vec<PatternItem>) {
    fs::write(
        "./src/data/final.json",
        &&serde_json::to_string_pretty(&items).unwrap(),
    )
    .unwrap();
}

pub async fn fetch_and_write_patterns() -> Result<(), String> {
    let ravelry_client = RavelryClient::build().await.map_err(e_fn)?;
    let patterns = fetch_n_most_popular_patterns_from_api(100, &ravelry_client).await?;
    write_patterns_to_final_json(patterns);
    Ok(())
}
