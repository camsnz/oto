use anyhow::{Context, Result};
use clap::Parser;
use serde_json::Value;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

mod xml;
mod comments;
mod warnings;
mod feature_detection;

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

    /// Minify output (compact, no whitespace, no comments). Default is pretty-printed.
    #[arg(long = "minify")]
    minify: bool,

    /// Exclude comments from output (still pretty-printed unless --minify)
    #[arg(long = "no-comments")]
    no_comments: bool,
    
    /// [DEPRECATED] Pretty print output. This is now the default behavior.
    #[arg(short = 'p', long = "pretty", hide = true)]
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
    fn from_extension(path: &PathBuf) -> Result<Self> {
        let ext = path.extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| anyhow::anyhow!("File has no extension: {}", path.display()))?;
        
        ext.parse()
            .with_context(|| format!(
                "Unknown file extension '.{}' for file: {}\nSupported extensions: .json, .yaml, .yml, .xml",
                ext,
                path.display()
            ))
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Check if we have input (file or stdin will be checked later)
    // If no input and no output, and reading from stdin, we need format specified
    if args.input.is_none() && args.from_format.is_none() {
        // Reading from stdin without format specification - show usage
        return Err(anyhow::anyhow!(
            "Input format must be specified when reading from stdin.\n\
             Use -f/--from to specify format (json, yaml, xml)\n\
             Or provide an input file with -i/--input\n\n\
             Examples:\n\
             oto -f json -t yaml < input.json\n\
             oto -i input.json -o output.yaml\n\n\
             Run 'oto --help' for more information."
        ));
    }

    // Read input
    let input_data = read_input(&args.input)?;

    // Determine input format
    let from_format = determine_input_format(&args, &input_data)?;

    // Determine output format
    let to_format = determine_output_format(&args)?;

    // Determine if we should process comments
    let process_comments = !args.no_comments && !args.minify;
    
    // Extract comments from input (if enabled)
    let comment_map = if process_comments {
        extract_comments(&input_data, from_format)?
    } else {
        comments::CommentMap::new()
    };

    // Detect unsupported features when converting to JSON
    let warnings = if to_format == Format::Json {
        match from_format {
            Format::Yaml => feature_detection::detect_yaml_unsupported_features(&input_data),
            Format::Xml => feature_detection::detect_xml_unsupported_features(&input_data),
            Format::Json => warnings::WarningCollector::new(), // JSON to JSON has no unsupported features
        }
    } else {
        warnings::WarningCollector::new()
    };

    // Parse input to intermediate JSON Value
    let value = parse_input(&input_data, from_format)?;

    // Determine if output should be pretty (default unless --minify)
    let pretty_print = !args.minify || args.pretty; // pretty overrides minify for backward compat

    // Convert to output format
    let mut output_data = format_output(&value, to_format, pretty_print)?;

    // Add comments to output (if enabled and any were found)
    if process_comments {
        output_data = add_comments_to_output(&output_data, &comment_map, to_format)?;
    }

    // Write output
    write_output(&args.output, &output_data)?;

    // Print warnings to stderr
    warnings.print_warnings();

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

    // Try to detect from input file extension (required for file input)
    if let Some(ref path) = args.input {
        return Format::from_extension(path);
    }

    // If reading from stdin without -f flag, we already errored in main()
    // This shouldn't be reached, but as a fallback, try auto-detect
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
        return Format::from_extension(path);
    }

    // Writing to stdout requires -t flag
    return Err(anyhow::anyhow!(
        "Output format must be specified when writing to stdout.\n\
         Use -t/--to to specify format (json, yaml, xml)\n\
         Or provide an output file with -o/--output\n\n\
         Examples:\n\
         oto -i input.json -t yaml\n\
         oto -i input.json -o output.yaml\n\n\
         Run 'oto --help' for more information."
    ));
}

fn parse_input(data: &str, format: Format) -> Result<Value> {
    match format {
        Format::Json => {
            // Try json5 first (supports comments), fall back to strict JSON
            match json5::from_str(data) {
                Ok(value) => Ok(value),
                Err(_) => {
                    // If json5 fails, try standard JSON for better error messages
                    serde_json::from_str(data).context("Failed to parse JSON input")
                }
            }
        }
        Format::Yaml => {
            serde_yaml::from_str(data).context("Failed to parse YAML input")
        }
        Format::Xml => {
            // XML parsing with type attribute support
            xml::deserialize_from_xml(data)
                .context("Failed to parse XML input")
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
            // Use custom XML serializer with type attributes and proper array handling
            xml::serialize_to_xml(value, None)
                .context("Failed to serialize to XML")
        }
    }
}

fn extract_comments(data: &str, format: Format) -> Result<comments::CommentMap> {
    match format {
        Format::Json => {
            // Extract JSON/JSON5 comments
            comments::extract_json5_comments(data)
                .or_else(|_| Ok(comments::CommentMap::new()))
        }
        Format::Yaml => {
            // Extract YAML comments
            comments::extract_yaml_comments(data)
                .or_else(|_| Ok(comments::CommentMap::new()))
        }
        Format::Xml => {
            // Extract XML comments
            comments::extract_xml_comments(data)
                .or_else(|_| Ok(comments::CommentMap::new()))
        }
    }
}

fn add_comments_to_output(
    output: &str,
    comment_map: &comments::CommentMap,
    format: Format,
) -> Result<String> {
    // Only add comments if we actually found any
    if comment_map.all_paths().is_empty() {
        return Ok(output.to_string());
    }

    let result = match format {
        Format::Json => comments::add_json_comments(output, comment_map),
        Format::Yaml => comments::add_yaml_comments(output, comment_map),
        Format::Xml => comments::add_xml_comments(output, comment_map),
    };

    Ok(result)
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
