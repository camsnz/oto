//! WebAssembly bindings for OTO
//!
//! This module provides JavaScript-friendly bindings for OTO's conversion functionality.

#![cfg(feature = "wasm")]

use wasm_bindgen::prelude::*;
use crate::converter::{convert, ConversionOptions};
use crate::formats::Format;
use std::str::FromStr;

/// Initialize panic hook for better error messages in the browser
#[wasm_bindgen(start)]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

/// Convert between formats (WASM version)
///
/// # Arguments
/// * `input` - The input data as a string
/// * `from_format` - Source format: "json", "yaml", or "xml"
/// * `to_format` - Target format: "json", "yaml", or "xml"
/// * `minify` - Whether to minify the output (default: false)
/// * `process_comments` - Whether to preserve comments (default: true)
///
/// # Returns
/// Object with `output` (converted data) and `warnings` (array of warning messages)
///
/// # Example (JavaScript)
/// ```javascript
/// import { convert } from 'oto';
///
/// const result = convert(
///   '{"name": "Alice"}',
///   'json',
///   'yaml',
///   false,
///   true
/// );
///
/// console.log(result.output);
/// console.log(result.warnings);
/// ```
#[wasm_bindgen]
pub fn oto_convert(
    input: &str,
    from_format: &str,
    to_format: &str,
    minify: bool,
    process_comments: bool,
) -> Result<JsValue, JsValue> {
    // Parse formats
    let from = Format::from_str(from_format)
        .map_err(|e| JsValue::from_str(&format!("Invalid source format '{}': {}", from_format, e)))?;
    
    let to = Format::from_str(to_format)
        .map_err(|e| JsValue::from_str(&format!("Invalid target format '{}': {}", to_format, e)))?;
    
    // Create conversion options
    let mut options = ConversionOptions::new(from, to);
    options.minify = minify;
    options.pretty = !minify;
    options.process_comments = process_comments;
    
    // Perform conversion
    let (output, warnings) = convert(input, options)
        .map_err(|e| JsValue::from_str(&format!("Conversion error: {}", e)))?;
    
    // Collect warnings
    let warning_messages: Vec<String> = warnings.warnings
        .iter()
        .map(|w| w.to_string())
        .collect();
    
    // Create result object
    let result = js_sys::Object::new();
    
    js_sys::Reflect::set(
        &result,
        &JsValue::from_str("output"),
        &JsValue::from_str(&output),
    )?;
    
    let warnings_array = js_sys::Array::new();
    for warning in warning_messages {
        warnings_array.push(&JsValue::from_str(&warning));
    }
    
    js_sys::Reflect::set(
        &result,
        &JsValue::from_str("warnings"),
        &warnings_array,
    )?;
    
    Ok(JsValue::from(result))
}

/// Simple conversion function (WASM version)
///
/// Simplified API that uses default options.
///
/// # Arguments
/// * `input` - The input data as a string
/// * `from_format` - Source format: "json", "yaml", or "xml"
/// * `to_format` - Target format: "json", "yaml", or "xml"
///
/// # Returns
/// The converted output string
///
/// # Example (JavaScript)
/// ```javascript
/// import { convertSimple } from 'oto';
///
/// const yaml = convertSimple('{"name": "Alice"}', 'json', 'yaml');
/// console.log(yaml);
/// ```
#[wasm_bindgen]
pub fn oto_convert_simple(
    input: &str,
    from_format: &str,
    to_format: &str,
) -> Result<String, JsValue> {
    // Parse formats
    let from = Format::from_str(from_format)
        .map_err(|e| JsValue::from_str(&format!("Invalid source format '{}': {}", from_format, e)))?;
    
    let to = Format::from_str(to_format)
        .map_err(|e| JsValue::from_str(&format!("Invalid target format '{}': {}", to_format, e)))?;
    
    // Create conversion options with defaults
    let options = ConversionOptions::new(from, to);
    
    // Perform conversion
    let (output, _warnings) = convert(input, options)
        .map_err(|e| JsValue::from_str(&format!("Conversion error: {}", e)))?;
    
    Ok(output)
}

/// Get the version of OTO
#[wasm_bindgen]
pub fn oto_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Validate if a string is valid JSON
#[wasm_bindgen]
pub fn oto_validate_json(input: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(input).is_ok()
}

/// Validate if a string is valid YAML
#[wasm_bindgen]
pub fn oto_validate_yaml(input: &str) -> bool {
    serde_yaml::from_str::<serde_json::Value>(input).is_ok()
}

/// Validate if a string is valid XML
#[wasm_bindgen]
pub fn oto_validate_xml(input: &str) -> bool {
    use crate::formats::xml;
    xml::deserialize_from_xml(input).is_ok()
}

