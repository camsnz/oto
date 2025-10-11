use anyhow::{Context, Result};
use clap::Parser;
use serde_json::Value;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "oto")]
#[command(about = "One To One - Convert between YAML, JSON, and XML formats", long_about = None)]
struct Args {
    /// Input format (yaml, json, xml). If not specified, auto-detect from input file extension
    #[arg(short = 'f', long = "from")]
    from_format: Option<Format>,

    /// Output format (yaml, json, xml). If not specified, use output file extension or default to json
    #[arg(short = 't', long = "to")]
    to_format: Option<Format>,

    /// Input file. If not specified, read from stdin
    #[arg(short = 'i', long = "input")]
    input: Option<PathBuf>,

    /// Output file. If not specified, write to stdout
    #[arg(short = 'o', long = "output")]
    output: Option<PathBuf>,

    /// Pretty print output (for JSON and XML)
    #[arg(short = 'p', long = "pretty")]
    pretty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Json,
    Yaml,
    Xml,
}

impl std::str::FromStr for Format {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(Format::Json),
            "yaml" | "yml" => Ok(Format::Yaml),
            "xml" => Ok(Format::Xml),
            _ => Err(anyhow::anyhow!("Unknown format: {}. Supported formats: json, yaml, xml", s)),
        }
    }
}

impl Format {
    fn from_extension(path: &PathBuf) -> Option<Self> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(|ext| ext.parse().ok())
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Read input
    let input_data = read_input(&args.input)?;

    // Determine input format
    let from_format = determine_input_format(&args, &input_data)?;

    // Determine output format
    let to_format = determine_output_format(&args)?;

    // Parse input to intermediate JSON Value
    let value = parse_input(&input_data, from_format)?;

    // Convert to output format
    let output_data = format_output(&value, to_format, args.pretty)?;

    // Write output
    write_output(&args.output, &output_data)?;

    Ok(())
}

fn read_input(input: &Option<PathBuf>) -> Result<String> {
    match input {
        Some(path) => fs::read_to_string(path)
            .with_context(|| format!("Failed to read input file: {}", path.display())),
        None => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .context("Failed to read from stdin")?;
            Ok(buffer)
        }
    }
}

fn determine_input_format(args: &Args, input_data: &str) -> Result<Format> {
    if let Some(format) = args.from_format {
        return Ok(format);
    }

    // Try to detect from input file extension
    if let Some(ref path) = args.input {
        if let Some(format) = Format::from_extension(path) {
            return Ok(format);
        }
    }

    // Try to auto-detect from content
    let trimmed = input_data.trim();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        Ok(Format::Json)
    } else if trimmed.starts_with('<') {
        Ok(Format::Xml)
    } else {
        // Default to YAML as it's more flexible
        Ok(Format::Yaml)
    }
}

fn determine_output_format(args: &Args) -> Result<Format> {
    if let Some(format) = args.to_format {
        return Ok(format);
    }

    // Try to detect from output file extension
    if let Some(ref path) = args.output {
        if let Some(format) = Format::from_extension(path) {
            return Ok(format);
        }
    }

    // Default to JSON
    Ok(Format::Json)
}

fn parse_input(data: &str, format: Format) -> Result<Value> {
    match format {
        Format::Json => {
            serde_json::from_str(data).context("Failed to parse JSON input")
        }
        Format::Yaml => {
            serde_yaml::from_str(data).context("Failed to parse YAML input")
        }
        Format::Xml => {
            // XML parsing using serde-xml-rs which handles JSON-like structures better
            serde_xml_rs::from_str(data).context("Failed to parse XML input")
        }
    }
}

fn format_output(value: &Value, format: Format, pretty: bool) -> Result<String> {
    match format {
        Format::Json => {
            if pretty {
                serde_json::to_string_pretty(value)
            } else {
                serde_json::to_string(value)
            }
            .context("Failed to serialize to JSON")
        }
        Format::Yaml => {
            serde_yaml::to_string(value).context("Failed to serialize to YAML")
        }
        Format::Xml => {
            // For XML output, we need to ensure there's a root element
            // If the value is an object with a single key, use it as-is
            // Otherwise, wrap it in a <root> element
            let wrapped_value = match value {
                Value::Object(map) if map.len() == 1 => value.clone(),
                _ => {
                    let mut root = serde_json::Map::new();
                    root.insert("root".to_string(), value.clone());
                    Value::Object(root)
                }
            };

            let output = serde_xml_rs::to_string(&wrapped_value)
                .context("Failed to serialize to XML")?;

            Ok(output)
        }
    }
}

fn write_output(output: &Option<PathBuf>, data: &str) -> Result<()> {
    match output {
        Some(path) => {
            fs::write(path, data)
                .with_context(|| format!("Failed to write to output file: {}", path.display()))
        }
        None => {
            io::stdout()
                .write_all(data.as_bytes())
                .context("Failed to write to stdout")?;
            // Add newline if writing to stdout
            println!();
            Ok(())
        }
    }
}
