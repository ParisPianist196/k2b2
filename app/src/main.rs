pub mod errors;
pub mod helpers;
pub mod pattern;
pub mod ravelry_client;
pub mod transform;

use std::fs;

use nabo::KDTree;
use tokio;

use crate::{helpers::util::e_fn, pattern::PatternItem, transform::items_to_cloud};

#[tokio::main]
async fn main() -> Result<(), String> {
    // fetch_and_write_patterns().await?;
    let items: Vec<PatternItem> =
        serde_json::from_str(&fs::read_to_string("./src/data/final.json").unwrap()).unwrap();
    let cloud = items_to_cloud(&items).map_err(e_fn)?;
    let query_item = &items[20];
    let query = query_item.to_point().map_err(e_fn)?;

    let tree = KDTree::new(&cloud);
    let neighbour = tree.knn(4, &query);

    println!(
        "Querying against {:?}, https://www.ravelry.com/patterns/library/{:?}",
        query_item.data.name, query_item.data.permalink
    );

    for i in neighbour {
        println!(
            "{:?}, https://www.ravelry.com/patterns/library/{:?}",
            items[i.index as usize].data.name, items[i.index as usize].data.permalink
        );
    }
    Ok(())
}
