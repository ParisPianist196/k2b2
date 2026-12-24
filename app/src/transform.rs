use crate::errors::KNNError;
use crate::pattern::ApiPatternData;
use crate::pattern::PatternItem;
use crate::pattern::PatternPoint;
use nabo::KDTree;
use nabo::simple_point::*;

pub fn test_stuff() -> () {
    let cloud = random_point_cloud::<2>(10000);
    let tree = KDTree::new(&cloud);
    let query = random_point();
    let neighbour = tree.knn(3, &query);

    println!("{:?}", neighbour);
}

pub fn items_to_cloud(items: &Vec<PatternItem>) -> Result<Vec<PatternPoint>, KNNError> {
    items.iter().map(|i| Ok(i.to_point()?)).collect()
}
