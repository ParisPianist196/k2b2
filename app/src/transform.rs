use std::fs;

use crate::errors::RavelryError;
use nabo::KDTree;
use nabo::simple_point::*;

pub fn get_pattern_full_list_from_file() -> Result<String, RavelryError> {
    Ok(fs::read_to_string("./src/final.json").map_err(|e| RavelryError::FileError(e))?)
}

pub fn test_stuff() -> () {
    let cloud = random_point_cloud::<2>(10000);
    let tree = KDTree::new(&cloud);
    let query = random_point();
    let neighbour = tree.knn(3, &query);

    println!("{:?}", neighbour);
}
