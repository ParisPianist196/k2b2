use nabo::{NotNan, simple_point::SimplePoint};
use serde::{Deserialize, Serialize};

use crate::errors::{KNNError, RavelryError};

#[derive(Debug, Deserialize)]
pub struct PatternList {
    pub patterns: Vec<PatternListItem>,
}

#[derive(Debug, Deserialize)]
pub struct PatternListItem {
    pub id: u32,
}

#[derive(Debug, Deserialize)]
pub struct PatternFullItem {
    pub pattern: PatternFullListItem,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PatternFullListItem {
    id: u32,
    gauge: f32,
    row_gauge: f32,
    craft: Craft,
    pattern_attributes: Vec<Attribute>,
}

pub type PatternPoint = SimplePoint<3>;

impl PatternFullListItem {
    pub fn to_point(&self) -> Result<PatternPoint, KNNError> {
        Ok(SimplePoint([
            NotNan::new(self.gauge).map_err(|e| KNNError::NaNUnwrap(self.id, e))?,
            NotNan::new(self.row_gauge).map_err(|e| KNNError::NaNUnwrap(self.id, e))?,
            NotNan::new(self.craft.id as f32).map_err(|e| KNNError::NaNUnwrap(self.id, e))?,
        ]))
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Craft {
    id: u32,
    name: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Attribute {
    id: u32,
    permalink: String,
}
