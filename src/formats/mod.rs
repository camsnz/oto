//! Format handling for JSON, YAML, and XML

pub mod detection;
pub mod json;
pub mod xml;
pub mod yaml;

use crate::error::Result;
use anyhow::Context;
use serde_json::Value;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    Json,
    Yaml,
    Xml,
}

impl std::str::FromStr for Format {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(Format::Json),
            "yaml" | "yml" => Ok(Format::Yaml),
            "xml" => Ok(Format::Xml),
            _ => Err(anyhow::anyhow!(
                "Unknown format: {}. Supported formats: json, yaml, xml",
                s
            )),
        }
    }
}

impl Format {
    pub fn from_extension(path: &Path) -> anyhow::Result<Self> {
        let ext = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| anyhow::anyhow!("File has no extension: {}", path.display()))?;

        ext.parse()
            .with_context(|| format!(
                "Unknown file extension '.{}' for file: {}\nSupported extensions: .json, .yaml, .yml, .xml",
                ext,
                path.display()
            ))
    }

    pub fn parse(&self, data: &str) -> Result<Value> {
        match self {
            Format::Json => json::parse(data),
            Format::Yaml => yaml::parse(data),
            Format::Xml => xml::parse(data),
        }
    }

    pub fn serialize(&self, value: &Value, pretty: bool) -> Result<String> {
        match self {
            Format::Json => json::serialize(value, pretty),
            Format::Yaml => yaml::serialize(value),
            Format::Xml => xml::serialize(value, pretty),
        }
    }
}
