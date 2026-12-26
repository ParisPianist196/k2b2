use qdrant_client::qdrant::PointStruct;
use serde::{Deserialize, Serialize};

use crate::structs::errors::PatternError;

pub const ATTRS_SIZE: usize = 333;
pub const VECTOR_SIZE: usize = 342;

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

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct ApiPatternData {
    pub id: u64,
    pub name: String,
    pub permalink: String,
    pub craft: Option<Craft>,
    pub pattern_attributes: Vec<Attribute>,

    pub gauge: Option<f32>,
    pub row_gauge: Option<f32>,
    pub difficulty_average: Option<f32>,
    pub published: Option<String>,
    pub rating_average: Option<f32>,
    pub yardage: Option<f32>,
    pub yarn_weight: Option<YarnWeight>,
}

impl ApiPatternData {
    pub fn get_yarn_weight_val_or_default_as_f32(
        &self,
        val: YarnWeightVals,
    ) -> Result<f32, PatternError> {
        let default_yarn_weight = YarnWeight {
            id: 0,
            name: "".to_string(),
            ply: None,
            wpi: None,
        };

        let yw = self.yarn_weight.as_ref().unwrap_or(&default_yarn_weight);

        Ok(match val {
            YarnWeightVals::Ply => yw.ply.clone().unwrap_or("0.0".to_string()).parse::<f32>()?,
            YarnWeightVals::Wpi => {
                let wpi = yw.wpi.clone().unwrap_or("0.0".to_string());

                let values: Vec<f32> =
                    wpi.split("-")
                        .map(|w| w.parse::<f32>())
                        .collect::<Result<Vec<f32>, _>>()?;

                values.iter().sum::<f32>() / values.len() as f32
            }
        })
    }

    pub fn get_vec(&self) -> Result<Vec<f32>, PatternError> {
        let mut data = vec![0.0f32; VECTOR_SIZE];

        for atr in &self.pattern_attributes {
            data[atr.id as usize] = 1f32
        }

        let data_vec = vec![
            self.gauge.unwrap_or(0f32),
            self.row_gauge.unwrap_or(0f32),
            self.craft.as_ref().unwrap().id as f32,
            self.difficulty_average.unwrap_or(0f32),
            // NaiveDateTime::parse_from_str(
            //     &self
            //
            //         .published
            //         .clone()
            //         .unwrap_or("1970/01/01".to_string()),
            //     "%Y/%m/%d",
            // )?
            // .and_utc()
            // .timestamp() as f32,
            self.rating_average.unwrap_or(0f32),
            self.yardage.unwrap_or(0f32),
            self.get_yarn_weight_val_or_default_as_f32(YarnWeightVals::Ply)?,
            self.get_yarn_weight_val_or_default_as_f32(YarnWeightVals::Wpi)?,
        ];
        for (i, d) in data_vec.iter().enumerate() {
            data[i + ATTRS_SIZE] = *d;
        }

        Ok(data)
    }

    pub fn to_qdrant_point(&self) -> Result<PointStruct, PatternError> {
        Ok(PointStruct::new(
            self.id as u64,
            self.get_vec()?,
            [
                ("name", self.name.clone().into()),
                ("permalink", self.permalink.clone().into()),
                ("id", self.id.clone().to_string().into()),
            ],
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

pub enum YarnWeightVals {
    Ply,
    Wpi,
}
