use anyhow::{Context, Result};
use serde_json::Value;

/// Detect the type of a JSON value for XML type attributes
pub fn detect_value_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "num",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "obj",
    }
}

/// Convert shorthand type to full type name
pub fn expand_type_shorthand(shorthand: &str) -> String {
    match shorthand {
        "n" => "num".to_string(),
        "s" => "str".to_string(),
        "b" => "bool".to_string(),
        "x" => "null".to_string(),
        "o" => "obj".to_string(),
        "l" => "list".to_string(),
        _ => shorthand.to_string(), // Return as-is if not recognized
    }
}

/// Check if an array is homogeneous (all elements same type)
pub fn is_homogeneous_array(arr: &[Value]) -> Option<&'static str> {
    if arr.is_empty() {
        return Some("str"); // Default for empty arrays
    }
    
    // Get the type of the first element
    let first_type = match &arr[0] {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "num",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "obj",
    };
    
    // Check if all elements have the same type
    let all_same = arr.iter().all(|v| {
        let v_type = match v {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Number(_) => "num",
            Value::String(_) => "str",
            Value::Array(_) => "list",
            Value::Object(_) => "obj",
        };
        v_type == first_type
    });
    
    if all_same {
        Some(first_type)
    } else {
        None // Mixed types
    }
}

/// Serialize a JSON value to XML with type attributes
pub fn serialize_to_xml(value: &Value, root_name: Option<&str>) -> Result<String> {
    let mut output = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    
    // Determine root element name
    let root = root_name.unwrap_or("root");
    
    // If value is an object with single key, use that as root
    if let Value::Object(map) = value {
        if map.len() == 1 {
            let (key, val) = map.iter().next().unwrap();
            output.push_str(&serialize_element(key, val, 0)?);
            return Ok(output);
        }
    }
    
    // Otherwise wrap in root element
    output.push_str(&serialize_element(root, value, 0)?);
    Ok(output)
}

/// Serialize a single XML element with proper type attributes
fn serialize_element(name: &str, value: &Value, indent: usize) -> Result<String> {
    let indent_str = "  ".repeat(indent);
    
    match value {
        Value::Null => {
            Ok(format!("{}<{} type=\"null\"/>\n", indent_str, name))
        }
        Value::Bool(b) => {
            Ok(format!("{}<{} type=\"bool\">{}</{}>\n", indent_str, name, b, name))
        }
        Value::Number(n) => {
            Ok(format!("{}<{} type=\"num\">{}</{}>\n", indent_str, name, n, name))
        }
        Value::String(s) => {
            let escaped = escape_xml(s);
            Ok(format!("{}<{} type=\"str\">{}</{}>\n", indent_str, name, escaped, name))
        }
        Value::Array(arr) => {
            serialize_array(name, arr, indent)
        }
        Value::Object(map) => {
            serialize_object(name, map, indent)
        }
    }
}

/// Serialize an array with proper list attributes
fn serialize_array(name: &str, arr: &[Value], indent: usize) -> Result<String> {
    let indent_str = "  ".repeat(indent);
    let child_indent_str = "  ".repeat(indent + 1);
    
    if arr.is_empty() {
        return Ok(format!("{}<{} list=\"true\"/>\n", indent_str, name));
    }
    
    // Check if array is homogeneous
    if let Some(elem_type) = is_homogeneous_array(arr) {
        // Homogeneous array: use list="true" and type for elements
        let mut output = format!("{}<{} list=\"true\" type=\"{}\">\n", 
                                indent_str, name, elem_type);
        
        for item in arr {
            // For homogeneous arrays, items don't need type attributes
            match item {
                Value::Null => {
                    output.push_str(&format!("{}<i/>\n", child_indent_str));
                }
                Value::Bool(b) => {
                    output.push_str(&format!("{}<i>{}</i>\n", child_indent_str, b));
                }
                Value::Number(n) => {
                    output.push_str(&format!("{}<i>{}</i>\n", child_indent_str, n));
                }
                Value::String(s) => {
                    let escaped = escape_xml(s);
                    output.push_str(&format!("{}<i>{}</i>\n", child_indent_str, escaped));
                }
                Value::Array(inner_arr) => {
                    // Nested array
                    output.push_str(&serialize_array("i", inner_arr, indent + 1)?);
                }
                Value::Object(map) => {
                    // Object in array
                    output.push_str(&serialize_object("i", map, indent + 1)?);
                }
            }
        }
        
        output.push_str(&format!("{}</{}>\n", indent_str, name));
        Ok(output)
    } else {
        // Heterogeneous array: use type="list" with shorthand per-item types
        let mut output = format!("{}<{} type=\"list\">\n", indent_str, name);
        
        for item in arr {
            match item {
                Value::Null => {
                    output.push_str(&format!("{}<i t=\"x\"/>\n", child_indent_str));
                }
                Value::Bool(b) => {
                    output.push_str(&format!("{}<i t=\"b\">{}</i>\n", child_indent_str, b));
                }
                Value::Number(n) => {
                    output.push_str(&format!("{}<i t=\"n\">{}</i>\n", child_indent_str, n));
                }
                Value::String(s) => {
                    let escaped = escape_xml(s);
                    output.push_str(&format!("{}<i t=\"s\">{}</i>\n", child_indent_str, escaped));
                }
                Value::Array(inner_arr) => {
                    output.push_str(&format!("{}<i t=\"l\">\n", child_indent_str));
                    output.push_str(&serialize_array_items(inner_arr, indent + 2)?);
                    output.push_str(&format!("{}</i>\n", child_indent_str));
                }
                Value::Object(map) => {
                    output.push_str(&format!("{}<i t=\"o\">\n", child_indent_str));
                    for (key, val) in map {
                        output.push_str(&serialize_element(key, val, indent + 2)?);
                    }
                    output.push_str(&format!("{}</i>\n", child_indent_str));
                }
            }
        }
        
        output.push_str(&format!("{}</{}>\n", indent_str, name));
        Ok(output)
    }
}

/// Helper to serialize array items without wrapper
fn serialize_array_items(arr: &[Value], indent: usize) -> Result<String> {
    let child_indent_str = "  ".repeat(indent);
    let mut output = String::new();
    
    for item in arr {
        match item {
            Value::Null => {
                output.push_str(&format!("{}<i/>\n", child_indent_str));
            }
            val => {
                let content = match val {
                    Value::Bool(b) => b.to_string(),
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => escape_xml(s),
                    _ => String::new(),
                };
                if !content.is_empty() {
                    output.push_str(&format!("{}<i>{}</i>\n", child_indent_str, content));
                }
            }
        }
    }
    
    Ok(output)
}

/// Serialize an object
fn serialize_object(name: &str, map: &serde_json::Map<String, Value>, indent: usize) -> Result<String> {
    let indent_str = "  ".repeat(indent);
    
    if map.is_empty() {
        return Ok(format!("{}<{} type=\"obj\"/>\n", indent_str, name));
    }
    
    let mut output = format!("{}<{}>\n", indent_str, name);
    
    for (key, value) in map {
        output.push_str(&serialize_element(key, value, indent + 1)?);
    }
    
    output.push_str(&format!("{}</{}>\n", indent_str, name));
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

/// Parse XML with type attribute support (basic implementation)
pub fn deserialize_from_xml(xml: &str) -> Result<Value> {
    // For now, use serde-xml-rs as fallback
    // TODO: Implement custom parser that respects type attributes
    serde_xml_rs::from_str(xml).context("Failed to parse XML input")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    
    #[test]
    fn test_detect_value_type() {
        assert_eq!(detect_value_type(&json!(null)), "null");
        assert_eq!(detect_value_type(&json!(true)), "bool");
        assert_eq!(detect_value_type(&json!(42)), "num");
        assert_eq!(detect_value_type(&json!("hello")), "str");
        assert_eq!(detect_value_type(&json!([])), "list");
        assert_eq!(detect_value_type(&json!({})), "obj");
    }
    
    #[test]
    fn test_expand_type_shorthand() {
        assert_eq!(expand_type_shorthand("n"), "num".to_string());
        assert_eq!(expand_type_shorthand("s"), "str".to_string());
        assert_eq!(expand_type_shorthand("b"), "bool".to_string());
        assert_eq!(expand_type_shorthand("x"), "null".to_string());
        assert_eq!(expand_type_shorthand("o"), "obj".to_string());
        assert_eq!(expand_type_shorthand("l"), "list".to_string());
    }
    
    #[test]
    fn test_is_homogeneous_array() {
        let nums = vec![json!(1), json!(2), json!(3)];
        assert_eq!(is_homogeneous_array(&nums), Some("num"));
        
        let strs = vec![json!("a"), json!("b")];
        assert_eq!(is_homogeneous_array(&strs), Some("str"));
        
        let mixed = vec![json!(1), json!("two")];
        assert_eq!(is_homogeneous_array(&mixed), None);
        
        let empty: Vec<Value> = vec![];
        assert_eq!(is_homogeneous_array(&empty), Some("str"));
    }
    
    #[test]
    fn test_serialize_simple_types() {
        let val = json!({"name": "Alice", "age": 30, "active": true});
        let xml = serialize_to_xml(&val, None).unwrap();
        
        assert!(xml.contains("<?xml version=\"1.0\""));
        assert!(xml.contains("<name type=\"str\">Alice</name>"));
        assert!(xml.contains("<age type=\"num\">30</age>"));
        assert!(xml.contains("<active type=\"bool\">true</active>"));
    }
    
    #[test]
    fn test_serialize_homogeneous_array() {
        let val = json!({"numbers": [1, 2, 3]});
        let xml = serialize_to_xml(&val, None).unwrap();
        
        assert!(xml.contains("<numbers list=\"true\" type=\"num\">"));
        assert!(xml.contains("<i>1</i>"));
        assert!(xml.contains("<i>2</i>"));
        assert!(xml.contains("<i>3</i>"));
    }
    
    #[test]
    fn test_serialize_mixed_array() {
        let val = json!({"mixed": [1, "two", true]});
        let xml = serialize_to_xml(&val, None).unwrap();
        
        assert!(xml.contains("<mixed type=\"list\">"));
        assert!(xml.contains("<i t=\"n\">1</i>"));
        assert!(xml.contains("<i t=\"s\">two</i>"));
        assert!(xml.contains("<i t=\"b\">true</i>"));
    }
}

