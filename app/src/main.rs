pub mod errors;
pub mod extract;
pub mod helpers;
pub mod pattern;
pub mod transform;

use nabo::KDTree;
use tokio;

use crate::{
    extract::RavelryClient,
    helpers::{pattern_helpers::get_patterns_from_api_and_save_to_file, util::e_fn},
    pattern::PatternList,
    transform::{get_pattern_full_list_from_file, items_to_cloud},
};

#[tokio::main]
async fn main() -> Result<(), String> {
    get_patterns_from_api_and_save_to_file().await?;

    let r_client = RavelryClient::build().await.map_err(e_fn)?;
    let list = get_pattern_full_list_from_file().map_err(e_fn)?;
    let pattern_item_list: PatternList = serde_json::from_str(&list).map_err(e_fn)?;
    let items = r_client
        .parse_pattern_items(pattern_item_list)
        .await
        .map_err(e_fn)?;

    let cloud = items_to_cloud(&items).map_err(e_fn)?;
    let query = items[0].to_point().map_err(e_fn)?;

    let tree = KDTree::new(&cloud);
    let neighbour = tree.knn(3, &query);
    println!("{:?}", items[neighbour[0].index as usize]);
    // r_client.get_attributes().await.map_err(e_fn)?;
    // parse_attributes().map_err(e_fn)?;
    Ok(())
}
