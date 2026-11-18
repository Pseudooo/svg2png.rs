use std::path::PathBuf;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct CliArgs {
    #[arg(
        short,
        long,
        required = true,
        help = "The json config path to be read from"
    )]
    pub json_config_file: PathBuf,
}

impl CliArgs {
    pub fn validate(&self) -> Result<(), String> {
        if !self.json_config_file.exists() {
            return Err("JSON config file provided does not exist".to_string());
        }

        if !self.json_config_file.is_file() {
            return Err("JSON config file path provided is not a file".to_string());
        }

        Ok(())
    }
}
