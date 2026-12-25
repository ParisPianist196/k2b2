use nabo::{NotNan, simple_point::SimplePoint};
use serde::{Deserialize, Serialize};

use crate::structs::errors::KNNError;

#[derive(Debug, Deserialize)]
pub struct ApiPatternWrapper {
    pub patterns: Vec<ApiPatternItem>,
}

#[derive(Debug, Deserialize)]
pub struct ApiPatternItem {
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PatternSources {
    popularity: Option<f32>,
    price: Option<f32>,
    publication_date: String,
    author: String,
    url: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiPatternItemWrapper {
    pub pattern: ApiPatternData,
}

#[derive(Debug, Deserialize)]
pub struct PatternWrapper {
    pub patterns: Vec<ApiPatternData>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ApiPatternData {
    id: u32,
    pub name: String,
    pub permalink: String,
    craft: Craft,
    pattern_attributes: Vec<Attribute>,

    gauge: Option<f32>,
    row_gauge: Option<f32>,
    difficulty_average: Option<f32>,
    published: Option<String>,
    rating_average: Option<f32>,
    yardage: Option<f32>,
    yarn_weight: Option<YarnWeight>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PatternItem {
    pub data: ApiPatternData,
}

pub type PatternPoint = SimplePoint<336>;

impl PatternItem {
    pub fn to_point(&self) -> Result<PatternPoint, KNNError> {
        let mut data = [NotNan::new(0.0f32).map_err(|e| KNNError::NaNUnwrap(0, e))?; 336];
        data[0] =
            NotNan::new(self.data.gauge.unwrap_or(0f32)).map_err(|e| KNNError::NaNUnwrap(0, e))?;
        data[1] = NotNan::new(self.data.row_gauge.unwrap_or(0f32))
            .map_err(|e| KNNError::NaNUnwrap(0, e))?;
        data[2] = NotNan::new(self.data.craft.id as f32)
            .map_err(|e: nabo::FloatIsNan| KNNError::NaNUnwrap(0, e))?;

        for atr in &self.data.pattern_attributes {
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

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct YarnWeight {
    id: u32,
    name: String,
    ply: Option<String>,
    wpi: Option<String>,
}
