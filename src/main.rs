use clap::Parser;
use crate::cli_args::CliArgs;

mod cli_args;

fn main() {
    let args = CliArgs::parse();
    if let Err(e) = args.validate() {
        eprintln!("Invalid Arguments: {}", e);
        return;
    }


}
