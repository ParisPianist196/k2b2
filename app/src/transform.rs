use std::fs;

use crate::errors::RavelryError;

pub fn get_pattern_full_list_from_file() -> Result<String, RavelryError> {
    Ok(fs::read_to_string("./src/final.json").map_err(|e| RavelryError::FileError(e))?)
}
