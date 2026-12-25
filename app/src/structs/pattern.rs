use qdrant_client::qdrant::PointStruct;
use serde::{Deserialize, Serialize};

use crate::structs::errors::PatternError;

pub const VECTOR_SIZE: usize = 336;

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

impl PatternItem {
    pub fn get_vec(&self) -> Result<Vec<f32>, PatternError> {
        let mut data = vec![0.0f32; VECTOR_SIZE];
        data[0] = self.data.gauge.unwrap_or(0f32);
        data[1] = self.data.row_gauge.unwrap_or(0f32);
        data[2] = self.data.craft.id as f32;

        for atr in &self.data.pattern_attributes {
            data[atr.id as usize] = 1f32
        }

        Ok(data)
    }

    pub fn to_qdrant_point(&self) -> Result<PointStruct, PatternError> {
        Ok(PointStruct::new(
            self.data.id as u64,
            self.get_vec()?,
            [("name", self.data.name.clone().into())],
        ))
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
