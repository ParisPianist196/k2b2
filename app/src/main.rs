pub mod clients;
pub mod helpers;
pub mod structs;
use crate::structs::pattern::{PatternItem, PatternPoint};
use std::fs;

use nabo::KDTree;
use tokio;

use crate::helpers::util::e_fn;

#[tokio::main]
async fn main() -> Result<(), String> {
    // fetch_and_write_patterns().await?;
    let items: Vec<PatternItem> =
        serde_json::from_str(&fs::read_to_string("./src/data/final.json").unwrap()).unwrap();

    let cloud: Vec<PatternPoint> = items
        .iter()
        .map(|i| i.to_point())
        .collect::<Result<Vec<_>, _>>()
        .map_err(e_fn)?;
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
