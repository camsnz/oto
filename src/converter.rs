//! Core conversion logic

use crate::error::Result;
use crate::formats::Format;
use crate::comments::{self, CommentMap};
use crate::warnings::{self, WarningCollector};

/// Options for conversion
#[derive(Debug, Clone)]
pub struct ConversionOptions {
    pub from_format: Format,
    pub to_format: Format,
    pub pretty: bool,
    pub minify: bool,
    pub process_comments: bool,
}

impl ConversionOptions {
    pub fn new(from: Format, to: Format) -> Self {
        Self {
            from_format: from,
            to_format: to,
            pretty: true,
            minify: false,
            process_comments: true,
        }
    }
    
    pub fn minify(mut self) -> Self {
        self.minify = true;
        self.pretty = false;
        self
    }
    
    pub fn no_comments(mut self) -> Self {
        self.process_comments = false;
        self
    }
}

/// Convert between formats
///
/// Returns the converted output and any warnings generated during conversion.
pub fn convert(input: &str, options: ConversionOptions) -> Result<(String, WarningCollector)> {
    // Extract comments from input (if enabled)
    let comment_map = if options.process_comments {
        extract_comments(input, options.from_format)?
    } else {
        CommentMap::new()
    };

    // Detect unsupported features when converting to JSON
    let warnings = if options.to_format == Format::Json {
        match options.from_format {
            Format::Yaml => warnings::detect_yaml_unsupported_features(input),
            Format::Xml => warnings::detect_xml_unsupported_features(input),
            Format::Json => WarningCollector::new(), // JSON to JSON has no unsupported features
        }
    } else {
        WarningCollector::new()
    };

    // Parse input to intermediate JSON Value
    let value = options.from_format.parse(input)?;

    // Determine if output should be pretty (default unless --minify)
    let pretty_print = options.pretty;

    // Convert to output format
    let mut output = options.to_format.serialize(&value, pretty_print)?;

    // Add comments to output (if enabled and any were found)
    if options.process_comments {
        output = add_comments_to_output(&output, &comment_map, options.to_format)?;
    }

    Ok((output, warnings))
}

fn extract_comments(data: &str, format: Format) -> anyhow::Result<CommentMap> {
    match format {
        Format::Json => {
            // Extract JSON/JSON5 comments
            comments::extract_json5_comments(data)
                .or_else(|_| Ok(CommentMap::new()))
        }
        Format::Yaml => {
            // Extract YAML comments
            comments::extract_yaml_comments(data)
                .or_else(|_| Ok(CommentMap::new()))
        }
        Format::Xml => {
            // Extract XML comments
            comments::extract_xml_comments(data)
                .or_else(|_| Ok(CommentMap::new()))
        }
    }
}

fn add_comments_to_output(
    output: &str,
    comment_map: &CommentMap,
    format: Format,
) -> anyhow::Result<String> {
    Ok(match format {
        Format::Json => comments::add_json_comments(output, comment_map),
        Format::Yaml => comments::add_yaml_comments(output, comment_map),
        Format::Xml => comments::add_xml_comments(output, comment_map),
    })
}

