//! XML format handling

use crate::error::OtoError;
use anyhow::bail;
use quick_xml::events::Event;
use quick_xml::Reader;
use serde_json::{Map, Value};

/// Parse XML input
pub fn parse(data: &str) -> crate::error::Result<Value> {
    deserialize_from_xml(data).map_err(|e| OtoError::ParseError {
        format: "XML".to_string(),
        message: e.to_string(),
    })
}

/// Serialize to XML
pub fn serialize(value: &Value, pretty: bool) -> crate::error::Result<String> {
    serialize_to_xml(value, None, pretty).map_err(|e| OtoError::SerializeError {
        format: "XML".to_string(),
        message: e.to_string(),
    })
}

/// Serialize a JSON value to XML with type attributes
pub fn serialize_to_xml(
    value: &Value,
    root_name: Option<&str>,
    pretty: bool,
) -> anyhow::Result<String> {
    let nl = if pretty { "\n" } else { "" };
    let mut output = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}", nl);

    // Determine root element based on content
    if let Value::Object(map) = value {
        if map.len() == 1 && root_name.is_none() {
            // Single top-level key: use it as root element
            let (key, val) = map.iter().next().unwrap();
            output.push_str(&serialize_element(key, val, 0, pretty)?);
        } else if map.is_empty() {
            // Empty object: use <xml type="root"/>
            output.push_str(&format!("<xml type=\"root\"/>{}", nl));
        } else {
            // Multiple top-level keys or explicit root_name: use <xml type="root"> wrapper
            let root = root_name.unwrap_or("xml");
            output.push_str(&format!("<{} type=\"root\">{}", root, nl));
            for (key, val) in map {
                output.push_str(&serialize_element(key, val, 1, pretty)?);
            }
            output.push_str(&format!("</{}>{}", root, nl));
        }
    } else {
        // Non-object value: wrap in <xml type="root"><value>...</value></xml>
        let root = root_name.unwrap_or("xml");
        output.push_str(&format!("<{} type=\"root\">{}", root, nl));
        output.push_str(&serialize_element("value", value, 1, pretty)?);
        output.push_str(&format!("</{}>{}", root, nl));
    }

    Ok(output)
}

/// Serialize a single XML element with proper type attributes
fn serialize_element(
    name: &str,
    value: &Value,
    indent: usize,
    pretty: bool,
) -> anyhow::Result<String> {
    let indent_str = if pretty {
        "  ".repeat(indent)
    } else {
        String::new()
    };
    let nl = if pretty { "\n" } else { "" };

    match value {
        Value::Null => {
            // Null needs type (else "null" is a string)
            Ok(format!(
                "{}<{} type=\"null\">null</{}>{}",
                indent_str, name, name, nl
            ))
        }
        Value::Bool(b) => {
            // Bool needs type (else "true"/"false" are strings)
            Ok(format!(
                "{}<{} type=\"bool\">{}</{}>{}",
                indent_str, name, b, name, nl
            ))
        }
        Value::Number(n) => {
            // Numbers auto-detect, no type needed
            Ok(format!("{}<{}>{}</{}>{}", indent_str, name, n, name, nl))
        }
        Value::String(s) => {
            let escaped = escape_xml(s);
            // Check if string looks like a number - needs t="s" to prevent auto-detection
            let looks_like_number = s.parse::<f64>().is_ok();
            if looks_like_number {
                Ok(format!(
                    "{}<{} t=\"s\">{}</{}>{}",
                    indent_str, name, escaped, name, nl
                ))
            } else {
                // Normal strings auto-detect
                Ok(format!(
                    "{}<{}>{}</{}>{}",
                    indent_str, name, escaped, name, nl
                ))
            }
        }
        Value::Array(arr) => serialize_array(name, arr, indent, pretty),
        Value::Object(map) => serialize_object(name, map, indent, pretty),
    }
}

/// Serialize an array using standard XML repeated elements
/// e.g., ["a", "b", "c"] becomes <name>a</name><name>b</name><name>c</name>
fn serialize_array(
    name: &str,
    arr: &[Value],
    indent: usize,
    pretty: bool,
) -> anyhow::Result<String> {
    let indent_str = if pretty {
        "  ".repeat(indent)
    } else {
        String::new()
    };
    let nl = if pretty { "\n" } else { "" };

    if arr.is_empty() {
        // Empty array - use self-closing tag
        return Ok(format!("{}<{}/>{}", indent_str, name, nl));
    }

    // Standard XML: repeat the element for each item
    let mut output = String::new();

    for item in arr {
        match item {
            Value::Null => {
                // Null values: empty element with type="null" attribute
                output.push_str(&format!("{}<{} type=\"null\"/>{}", indent_str, name, nl));
            }
            Value::Bool(b) => {
                // Boolean: element with type="bool" attribute
                output.push_str(&format!(
                    "{}<{} type=\"bool\">{}</{}>{}",
                    indent_str, name, b, name, nl
                ));
            }
            Value::Number(n) => {
                // Number: plain element (auto-detectable)
                output.push_str(&format!("{}<{}>{}</{}>{}", indent_str, name, n, name, nl));
            }
            Value::String(s) => {
                let escaped = escape_xml(s);
                // String: plain element
                output.push_str(&format!(
                    "{}<{}>{}</{}>{}",
                    indent_str, name, escaped, name, nl
                ));
            }
            Value::Array(inner_arr) => {
                // Nested array: repeat elements for nested array
                output.push_str(&serialize_array(name, inner_arr, indent, pretty)?);
            }
            Value::Object(map) => {
                // Object: element with child elements
                output.push_str(&format!("{}<{}>{}", indent_str, name, nl));
                for (key, val) in map {
                    output.push_str(&serialize_element(key, val, indent + 1, pretty)?);
                }
                output.push_str(&format!("{}</{}>{}", indent_str, name, nl));
            }
        }
    }

    Ok(output)
}

/// Serialize an object
fn serialize_object(
    name: &str,
    map: &serde_json::Map<String, Value>,
    indent: usize,
    pretty: bool,
) -> anyhow::Result<String> {
    let indent_str = if pretty {
        "  ".repeat(indent)
    } else {
        String::new()
    };
    let nl = if pretty { "\n" } else { "" };

    if map.is_empty() {
        // Empty object - no type needed, structure is clear
        return Ok(format!("{}<{}/>{}", indent_str, name, nl));
    }

    // Objects don't need type attribute - structure (child elements) implies it
    let mut output = format!("{}<{}>{}", indent_str, name, nl);

    for (key, value) in map {
        output.push_str(&serialize_element(key, value, indent + 1, pretty)?);
    }

    output.push_str(&format!("{}</{}>{}", indent_str, name, nl));
    Ok(output)
}

/// Escape XML special characters
fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Parse XML with two-mode support: oto-xml-lists and standard XML arrays
pub fn deserialize_from_xml(xml: &str) -> anyhow::Result<Value> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut buf = Vec::new();

    // Helper to detect if a name is an oto-xml-list type element
    fn is_oto_type_element(name: &str) -> bool {
        matches!(name, "s" | "n" | "b" | "u" | "o" | "l")
    }

    // Stack: (element_name, content, type_attr)
    enum Content {
        Object(Map<String, Value>),
        Array(Vec<Value>),
        Text(String),
    }

    let mut stack: Vec<(String, Content, Option<String>)> = Vec::new();
    let mut root_obj = Map::new();
    let mut document_root_name: Option<String> = None;
    let mut skip_document_root = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();

                // Read type attribute if present
                let mut elem_type: Option<String> = None;
                for attr in e.attributes().flatten() {
                    let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                    let value = String::from_utf8_lossy(&attr.value).to_string();
                    if key == "type" {
                        elem_type = Some(value);
                    }
                }

                // Handle document root element
                if document_root_name.is_none() {
                    document_root_name = Some(name.clone());
                    // If document root has type="root", skip it (unwrap its children)
                    if elem_type.as_deref() == Some("root") {
                        skip_document_root = true;
                        buf.clear();
                        continue;
                    }
                }

                // Determine content type
                let content = match elem_type.as_deref() {
                    Some("list") | Some("l") => Content::Array(Vec::new()),
                    _ => Content::Object(Map::new()),
                };

                stack.push((name, content, elem_type));
            }

            Ok(Event::Empty(e)) => {
                // Self-closing tag
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();

                let mut elem_type: Option<String> = None;
                for attr in e.attributes().flatten() {
                    let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                    let value = String::from_utf8_lossy(&attr.value).to_string();
                    if key == "type" {
                        elem_type = Some(value);
                    }
                }

                // Handle document root element
                if document_root_name.is_none() {
                    document_root_name = Some(name.clone());
                    // If document root has type="root", it's empty, return empty object
                    if elem_type.as_deref() == Some("root") {
                        return Ok(Value::Object(Map::new()));
                    }
                }

                let value = match elem_type.as_deref() {
                    Some("null") => Value::Null,
                    Some("list") => Value::Array(vec![]),
                    _ => Value::Object(Map::new()),
                };

                // Insert into current parent or root
                if let Some((_, content, _)) = stack.last_mut() {
                    match content {
                        Content::Object(ref mut parent_map) => {
                            parent_map.insert(name, value);
                        }
                        Content::Array(ref mut arr) => {
                            arr.push(value);
                        }
                        _ => {}
                    }
                } else {
                    root_obj.insert(name, value);
                }
            }

            Ok(Event::Text(e)) => {
                let text = String::from_utf8_lossy(&e.into_inner()).trim().to_string();
                if text.is_empty() {
                    continue;
                }

                // Mark the top element as having text content
                if let Some((_, content, _)) = stack.last_mut() {
                    *content = Content::Text(text);
                }
            }

            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();

                // Check if we're closing the document root element
                if Some(&name) == document_root_name.as_ref() && stack.len() == 1 {
                    // Closing document root
                    if skip_document_root {
                        // Document root had type="root", we've been collecting into root_obj
                        break;
                    }
                    // Otherwise, continue to wrap the document root content
                }

                // Pop and process based on whether it had text or children
                if let Some((elem_name, content, type_attr)) = stack.pop() {
                    if elem_name != name {
                        // Name mismatch, skip
                        continue;
                    }

                    let value = match content {
                        Content::Text(text) => {
                            // Check if element name itself indicates type (oto-xml-list format)
                            let effective_type = if is_oto_type_element(&elem_name) {
                                Some(elem_name.as_str())
                            } else {
                                type_attr.as_deref()
                            };

                            // Primitive value
                            match effective_type {
                                Some("n") => {
                                    // Number type (oto-xml-list format)
                                    if let Ok(num) = text.parse::<i64>() {
                                        Value::Number(num.into())
                                    } else if let Ok(num) = text.parse::<f64>() {
                                        Value::Number(
                                            serde_json::Number::from_f64(num).unwrap_or(0.into()),
                                        )
                                    } else {
                                        Value::String(text)
                                    }
                                }
                                Some("b") => {
                                    // Boolean type (oto-xml-list format)
                                    Value::Bool(text == "true")
                                }
                                Some("u") => {
                                    // Null/undefined type (oto-xml-list format)
                                    Value::Null
                                }
                                Some("s") => {
                                    // String type (oto-xml-list format)
                                    Value::String(text)
                                }
                                Some("null") => {
                                    // Explicit null type attribute
                                    Value::Null
                                }
                                Some("bool") => {
                                    // Explicit bool type attribute
                                    Value::Bool(text == "true")
                                }
                                Some("list") => {
                                    // Array type (shouldn't have text content, but handle gracefully)
                                    Value::String(text)
                                }
                                None => {
                                    // Auto-detect: try number first, else string
                                    if let Ok(num) = text.parse::<i64>() {
                                        Value::Number(num.into())
                                    } else if let Ok(num) = text.parse::<f64>() {
                                        Value::Number(
                                            serde_json::Number::from_f64(num).unwrap_or(0.into()),
                                        )
                                    } else {
                                        // Everything else is a string (including "true", "false", "null")
                                        Value::String(text)
                                    }
                                }
                                _ => Value::String(text),
                            }
                        }
                        Content::Object(map) => {
                            // Object with children
                            // For oto-xml-list <o> elements, this is just an object value in the array
                            Value::Object(map)
                        }
                        Content::Array(arr) => {
                            // Array with items
                            // For oto-xml-list <l> elements, this is a nested array value
                            Value::Array(arr)
                        }
                    };

                    // Insert into parent or root
                    if let Some((_, content, _)) = stack.last_mut() {
                        match content {
                            Content::Object(ref mut parent_map) => {
                                // Handle repeated element names (standard XML arrays)
                                if let Some(existing) = parent_map.get_mut(&elem_name) {
                                    // Key already exists - convert to array or append
                                    match existing {
                                        Value::Array(ref mut arr) => {
                                            // Already an array, just append
                                            arr.push(value);
                                        }
                                        _ => {
                                            // Convert single value to array
                                            let old_value = existing.clone();
                                            *existing = Value::Array(vec![old_value, value]);
                                        }
                                    }
                                } else {
                                    // First occurrence of this key
                                    parent_map.insert(elem_name, value);
                                }
                            }
                            Content::Array(ref mut arr) => {
                                arr.push(value);
                            }
                            _ => {}
                        }
                    } else {
                        // Inserting into root - handle repeated names here too
                        if let Some(existing) = root_obj.get_mut(&elem_name) {
                            match existing {
                                Value::Array(ref mut arr) => {
                                    arr.push(value);
                                }
                                _ => {
                                    let old_value = existing.clone();
                                    *existing = Value::Array(vec![old_value, value]);
                                }
                            }
                        } else {
                            root_obj.insert(elem_name, value);
                        }
                    }
                }
            }

            Ok(Event::Eof) => break,
            Err(e) => bail!(
                "Error parsing XML at position {}: {:?}",
                reader.buffer_position(),
                e
            ),
            _ => {}
        }

        buf.clear();
    }

    // Return result based on document root handling
    // When skip_document_root is false, the document root element was processed
    // normally and inserted into root_obj, so just return root_obj
    Ok(Value::Object(root_obj))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_serialize_simple_types() {
        let val = json!({"name": "Alice", "age": 30, "active": true});
        let xml = serialize_to_xml(&val, None, true).unwrap();

        assert!(xml.contains("<?xml version=\"1.0\""));
        assert!(xml.contains("<name>Alice</name>")); // String auto-detects
        assert!(xml.contains("<age>30</age>")); // Number auto-detects
        assert!(xml.contains("<active type=\"bool\">true</active>")); // Bool needs type
    }

    #[test]
    fn test_serialize_homogeneous_array() {
        let val = json!({"numbers": [1, 2, 3]});
        let xml = serialize_to_xml(&val, None, true).unwrap();

        // Standard XML: repeated elements
        assert!(xml.contains("<numbers>1</numbers>"));
        assert!(xml.contains("<numbers>2</numbers>"));
        assert!(xml.contains("<numbers>3</numbers>"));
    }

    #[test]
    fn test_serialize_mixed_array() {
        let val = json!({"mixed": [1, "two", true, null]});
        let xml = serialize_to_xml(&val, None, true).unwrap();

        // Standard XML: repeated elements with type attributes where needed
        assert!(xml.contains("<mixed>1</mixed>")); // Number (auto-detect)
        assert!(xml.contains("<mixed>two</mixed>")); // String (auto-detect)
        assert!(xml.contains("<mixed type=\"bool\">true</mixed>")); // Bool needs type
        assert!(xml.contains("<mixed type=\"null\"/>")); // Null needs type
    }
}
