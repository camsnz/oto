//! CLI argument definitions

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use crate::formats::Format;

#[derive(Parser, Debug)]
#[command(name = "oto")]
#[command(about = "One To One - Convert between YAML, JSON, and XML formats")]
#[command(version)]
pub struct OtoArgs {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Convert between formats (YAML, JSON, XML)
    Convert(ConvertArgs),
    
    // Future: Explain command
    // /// Explain the structure of a file
    // Explain(ExplainArgs),
}

#[derive(Parser, Debug)]
pub struct ConvertArgs {
    /// Input format (yaml, json, xml). If not specified, auto-detect from input file extension
    #[arg(short = 'f', long = "from")]
    pub from_format: Option<Format>,

    /// Output format (yaml, json, xml). If not specified, use output file extension or default to json
    #[arg(short = 't', long = "to")]
    pub to_format: Option<Format>,

    /// Input file. If not specified, read from stdin
    #[arg(short = 'i', long = "input")]
    pub input: Option<PathBuf>,

    /// Output file. If not specified, write to stdout
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,

    /// Minify output (compact, no whitespace, no comments). Default is pretty-printed.
    #[arg(long = "minify")]
    pub minify: bool,

    /// Exclude comments from output (still pretty-printed unless --minify)
    #[arg(long = "no-comments")]
    pub no_comments: bool,
}

