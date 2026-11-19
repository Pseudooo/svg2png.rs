use std::path::PathBuf;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct JsonConfigFile {
    pub images: Vec<InputImageReference>
}

#[derive(Deserialize)]
pub struct InputImageReference {
    pub source_path: PathBuf,
    pub target_width: i32,
    pub target_height: i32,
}
