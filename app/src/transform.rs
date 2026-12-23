use std::fs;

use crate::errors::KNNError;
use crate::errors::RavelryError;
use crate::pattern::PatternFullListItem;
use crate::pattern::PatternPoint;
use nabo::KDTree;
use nabo::simple_point::*;

pub fn get_pattern_full_list_from_file() -> Result<String, RavelryError> {
    Ok(fs::read_to_string("./src/data/final.json")?)
}

pub fn test_stuff() -> () {
    let cloud = random_point_cloud::<2>(10000);
    let tree = KDTree::new(&cloud);
    let query = random_point();
    let neighbour = tree.knn(3, &query);

    println!("{:?}", neighbour);
}

pub fn items_to_cloud(items: &Vec<PatternFullListItem>) -> Result<Vec<PatternPoint>, KNNError> {
    items.iter().map(|i| Ok(i.to_point()?)).collect()
}
