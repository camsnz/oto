//! JSON format handling

use crate::error::{OtoError, Result};
use serde_json::Value;

/// Parse JSON input (supports JSON5)
pub fn parse(data: &str) -> Result<Value> {
    // Try json5 first (supports comments), fall back to strict JSON
    match json5::from_str(data) {
        Ok(value) => Ok(value),
        Err(_) => {
            // If json5 fails, try standard JSON for better error messages
            serde_json::from_str(data).map_err(|e| OtoError::ParseError {
                format: "JSON".to_string(),
                message: e.to_string(),
            })
        }
    }
}

/// Serialize to JSON
pub fn serialize(value: &Value, pretty: bool) -> Result<String> {
    let result = if pretty {
        serde_json::to_string_pretty(value)
    } else {
        serde_json::to_string(value)
    };
    
    result.map_err(|e| OtoError::SerializeError {
        format: "JSON".to_string(),
        message: e.to_string(),
    })
}

