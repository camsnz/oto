//! YAML format handling

use crate::error::{OtoError, Result};
use serde_json::Value;

/// Parse YAML input
pub fn parse(data: &str) -> Result<Value> {
    serde_yaml::from_str(data).map_err(|e| OtoError::ParseError {
        format: "YAML".to_string(),
        message: e.to_string(),
    })
}

/// Serialize to YAML
pub fn serialize(value: &Value) -> Result<String> {
    serde_yaml::to_string(value).map_err(|e| OtoError::SerializeError {
        format: "YAML".to_string(),
        message: e.to_string(),
    })
}

