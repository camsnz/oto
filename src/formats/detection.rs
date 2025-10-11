//! Format auto-detection

use super::Format;
use std::path::Path;

/// Detect format from file content
pub fn detect_from_content(data: &str) -> Format {
    let trimmed = data.trim();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        Format::Json
    } else if trimmed.starts_with('<') {
        Format::Xml
    } else {
        // Default to YAML as it's more flexible
        Format::Yaml
    }
}

/// Detect format from file extension
pub fn detect_from_path(path: &Path) -> Option<Format> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(|ext| {
            match ext.to_lowercase().as_str() {
                "json" => Some(Format::Json),
                "yaml" | "yml" => Some(Format::Yaml),
                "xml" => Some(Format::Xml),
                _ => None,
            }
        })
}

