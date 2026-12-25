use crate::errors::KNNError;
use crate::pattern::PatternItem;
use crate::pattern::PatternPoint;

pub fn items_to_cloud(items: &Vec<PatternItem>) -> Result<Vec<PatternPoint>, KNNError> {
    items.iter().map(|i| Ok(i.to_point()?)).collect()
}
