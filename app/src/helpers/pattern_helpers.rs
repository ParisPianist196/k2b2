use std::fs;

use crate::pattern::{ApiPatternData, ApiPatternWrapper, PatternWrapper};

pub fn parse_patterns_json_to_pattern_item() -> Vec<ApiPatternData> {
    serde_json::from_str::<PatternWrapper>(&fs::read_to_string("./src/data/patterns.json").unwrap())
        .unwrap()
        .patterns
}
