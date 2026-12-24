use nabo::{NotNan, simple_point::SimplePoint};
use serde::{Deserialize, Serialize};

use crate::errors::KNNError;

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
    name: String,
    url: String,
    gauge: f32,
    row_gauge: f32,
    craft: Craft,
    pattern_attributes: Vec<Attribute>,
    pattern_sources: Option<PatternSources>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PatternSources {
    popularity: f32,
    price: f32,
    publication_date: String,
    author: String,
}

pub type PatternPoint = SimplePoint<336>;

impl PatternFullListItem {
    pub fn to_point(&self) -> Result<PatternPoint, KNNError> {
        let mut data = [NotNan::new(0.0f32).map_err(|e| KNNError::NaNUnwrap(0, e))?; 336];
        data[0] = NotNan::new(self.gauge).map_err(|e| KNNError::NaNUnwrap(0, e))?;
        data[1] = NotNan::new(self.row_gauge).map_err(|e| KNNError::NaNUnwrap(0, e))?;
        data[2] = NotNan::new(self.craft.id as f32)
            .map_err(|e: nabo::FloatIsNan| KNNError::NaNUnwrap(0, e))?;

        for atr in &self.pattern_attributes {
            data[atr.id as usize] =
                NotNan::new(1f32).map_err(|e| KNNError::NaNUnwrap(atr.id, e))?;
        }

        Ok(SimplePoint(data))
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

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Designer {
    id: u32,
    name: String,
}
