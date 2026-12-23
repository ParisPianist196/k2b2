use serde::{Deserialize, Serialize};
use std::fmt::Display;

#[derive(Debug, Deserialize)]
pub struct PatternList {
    pub patterns: Vec<PatternListItem>,
}

#[derive(Debug, Deserialize)]
pub struct PatternListItem {
    pub id: u32,
    free: bool,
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
