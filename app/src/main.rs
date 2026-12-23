pub mod errors;
pub mod extract;
pub mod pattern;
pub mod transform;

use nabo::KDTree;
use tokio;

use crate::{
    extract::RavelryClient,
    transform::{get_pattern_full_list_from_file, items_to_cloud, test_stuff},
};

fn e_fn<T: ToString>(value: T) -> String {
    value.to_string()
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let r_client = RavelryClient::build().await.map_err(e_fn)?;
    let list = get_pattern_full_list_from_file().map_err(e_fn)?;
    let items = r_client.parse_pattern_items(&list).await.map_err(e_fn)?;

    let cloud = items_to_cloud(&items).map_err(e_fn)?;
    let query = items[0].to_point().map_err(e_fn)?;

    let tree = KDTree::new(&cloud);
    let neighbour = tree.knn(3, &query);
    println!("{:?}", neighbour);

    Ok(())
}
