use std::path::PathBuf;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct JsonConfigFile {
    pub images: Vec<InputImageReference>
}

#[derive(Deserialize)]
pub struct InputImageReference {
    pub source_path: PathBuf,
    pub target_width: u32,
    pub target_height: u32,
    pub respect_aspect_ratio: Option<bool>
}

impl InputImageReference {
    pub fn validate_source_path(&self) -> Result<(), String> {
        if !self.source_path.exists() {
            return Err(format!("Target SVG path does not exists: `{}`", self.source_path.display()));
        }

        if !self.source_path.is_file() {
            return Err(format!("Target SVG path is not a file: `{}`", self.source_path.display()));
        }

        Ok(())
    }
}
