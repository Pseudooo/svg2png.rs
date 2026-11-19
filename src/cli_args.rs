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

    #[arg(
        short,
        long,
        required = true,
        help = "Output path to write too"
    )]
    pub output_path: PathBuf,
}

impl CliArgs {
    pub fn validate(&self) -> Result<(), String> {
        if !self.json_config_file.exists() {
            return Err("JSON config file provided does not exist".to_string());
        }

        if !self.json_config_file.is_file() {
            return Err("JSON config file path provided is not a file".to_string());
        }

        if !self.output_path.exists() {
            return Err("Output path provided does not exist".to_string());
        }

        if !self.output_path.is_dir() {
            return Err("Output path provided is not a directory".to_string());
        }

        Ok(())
    }
}
