use std::fs;

use serde::{Deserialize, Serialize};

use crate::helpers::util::e_fn;

#[derive(Debug, Deserialize, Serialize)]
pub struct AttributeWrapper {
    pub attribute_groups: Vec<AttributeGroup>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AttributeGroup {
    pub pattern_attributes: Vec<Attribute>,
    pub children: Vec<AttributeGroup>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Attribute {
    id: u32,
    name: String,
}

pub fn parse_attributes() -> Result<Vec<Attribute>, String> {
    let res = fs::read_to_string("./src/data/attributes.json").map_err(e_fn)?;
    let json_levels: AttributeWrapper = serde_json::from_str(&res).map_err(e_fn)?;

    let mut all_atrs: Vec<Attribute> = vec![];
    json_levels
        .attribute_groups
        .iter()
        .for_each(|g| recurse(g, &mut all_atrs));

    all_atrs.sort_by_key(|a| a.id);

    fs::write(
        "./src/data/all_atrs.json",
        serde_json::to_string_pretty(&all_atrs).unwrap(),
    )
    .map_err(|e| {
        println!("{}", serde_json::to_string_pretty(&all_atrs).unwrap());
        e.to_string()
    })?;
    Ok(all_atrs)
}

fn recurse(grp: &AttributeGroup, all_atrs: &mut Vec<Attribute>) {
    all_atrs.extend(grp.pattern_attributes.iter().cloned());
    for child in &grp.children {
        recurse(child, all_atrs);
    }
}
