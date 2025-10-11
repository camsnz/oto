//! Convert command implementation

use crate::cli::ConvertArgs;
use crate::converter::{convert, ConversionOptions};
use crate::error::Result;
use crate::formats::{Format, detection};
use anyhow::Context;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

pub fn execute_convert(args: ConvertArgs) -> Result<()> {
    // Check if we have input (file or stdin will be checked later)
    // If no input and no output, and reading from stdin, we need format specified
    if args.input.is_none() && args.from_format.is_none() {
        // Reading from stdin without format specification - show usage
        return Err(crate::error::OtoError::Other(
            "Input format must be specified when reading from stdin.\n\
             Use -f/--from to specify format (json, yaml, xml)\n\
             Or provide an input file with -i/--input\n\n\
             Examples:\n\
             oto convert -f json -t yaml < input.json\n\
             oto convert -i input.json -o output.yaml\n\n\
             Run 'oto convert --help' for more information.".to_string()
        ));
    }

    // Read input
    let input_data = read_input(&args.input)?;

    // Determine input format
    let from_format = determine_input_format(&args, &input_data)?;

    // Determine output format
    let to_format = determine_output_format(&args)?;

    // Build conversion options
    let mut options = ConversionOptions::new(from_format, to_format);
    
    if args.minify {
        options = options.minify();
    } else {
        options.pretty = true;
    }
    
    if args.no_comments || args.minify {
        options = options.no_comments();
    }

    // Perform conversion
    let (output_data, warnings) = convert(&input_data, options)?;

    // Write output
    write_output(&args.output, &output_data)?;

    // Print warnings to stderr
    warnings.print_warnings();

    Ok(())
}

fn read_input(input: &Option<PathBuf>) -> Result<String> {
    match input {
        Some(path) => fs::read_to_string(path)
            .with_context(|| format!("Failed to read input file: {}", path.display()))
            .map_err(|e| crate::error::OtoError::IoError(
                std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
            )),
        None => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .context("Failed to read from stdin")
                .map_err(|e| crate::error::OtoError::IoError(
                    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                ))?;
            Ok(buffer)
        }
    }
}

fn determine_input_format(args: &ConvertArgs, input_data: &str) -> Result<Format> {
    if let Some(format) = args.from_format {
        return Ok(format);
    }

    // Try to detect from input file extension
    if let Some(ref path) = args.input {
        return Format::from_extension(path)
            .map_err(|e| crate::error::OtoError::FormatDetectionError(e.to_string()));
    }

    // If reading from stdin without -f flag, we already errored
    // This shouldn't be reached, but as a fallback, try auto-detect
    Ok(detection::detect_from_content(input_data))
}

fn determine_output_format(args: &ConvertArgs) -> Result<Format> {
    if let Some(format) = args.to_format {
        return Ok(format);
    }

    // Try to detect from output file extension
    if let Some(ref path) = args.output {
        return Format::from_extension(path)
            .map_err(|e| crate::error::OtoError::FormatDetectionError(e.to_string()));
    }

    // Writing to stdout requires -t flag
    Err(crate::error::OtoError::Other(
        "Output format must be specified when writing to stdout.\n\
         Use -t/--to to specify format (json, yaml, xml)\n\
         Or provide an output file with -o/--output\n\n\
         Examples:\n\
         oto convert -i input.json -t yaml\n\
         oto convert -i input.json -o output.yaml\n\n\
         Run 'oto convert --help' for more information.".to_string()
    ))
}

fn write_output(output: &Option<PathBuf>, data: &str) -> Result<()> {
    match output {
        Some(path) => fs::write(path, data)
            .with_context(|| format!("Failed to write output file: {}", path.display()))
            .map_err(|e| crate::error::OtoError::IoError(
                std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
            )),
        None => {
            io::stdout()
                .write_all(data.as_bytes())
                .context("Failed to write to stdout")
                .map_err(|e| crate::error::OtoError::IoError(
                    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                ))
        }
    }
}

