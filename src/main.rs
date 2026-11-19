use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::time::Duration;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use crate::cli_args::CliArgs;
use crate::input_config::{InputImageReference, JsonConfigFile};

mod cli_args;
mod input_config;

fn main() {
    let args = CliArgs::parse();
    if let Err(e) = args.validate() {
        eprintln!("Invalid Arguments: {}", e);
        return;
    }

    let config = match read_input_config(args.json_config_file) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Failed to read input config file: {}", e);
            return;
        }
    };

    let file_loading_progress_bar = ProgressBar::new(config.images.len() as u64);
    file_loading_progress_bar.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] {spinner:.green} Transforming Files [{bar:40.cyan/blue}] {pos}/{len} ({percent}% | ETA: {eta}")
            .unwrap()
            .progress_chars("#>-"),
    );
}

fn read_input_config(path: PathBuf) -> Result<JsonConfigFile, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let config = serde_json::from_reader(reader)?;
    Ok(config)
}
