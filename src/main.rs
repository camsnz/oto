//! OTO - One To One format converter
//!
//! CLI entry point

use clap::Parser;
use oto::cli::{OtoArgs, Commands};
use oto::error::Result;

fn main() -> Result<()> {
    let args = OtoArgs::parse();

    match args.command {
        Commands::Convert(convert_args) => {
            oto::cli::execute_convert(convert_args)
        }
    }
}
