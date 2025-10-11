use anyhow::{Result, bail};
use serde_json::{Value, Map};
use quick_xml::events::Event;
use quick_xml::Reader;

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
    
    // Always wrap in root element
    output.push_str(&format!("<{}>\n", root));
    
    // Serialize the object contents
    if let Value::Object(map) = value {
        for (key, val) in map {
            output.push_str(&serialize_element(key, val, 1)?);
        }
    } else {
        // For non-object values, serialize as a single element
        output.push_str(&serialize_element("value", value, 1)?);
    }
    
    output.push_str(&format!("</{}>\n", root));
    Ok(output)
}

/// Serialize a single XML element with proper type attributes
fn serialize_element(name: &str, value: &Value, indent: usize) -> Result<String> {
    let indent_str = "  ".repeat(indent);
    
    match value {
        Value::Null => {
            // Null needs type (else "null" is a string)
            Ok(format!("{}<{} type=\"null\">null</{}>\n", indent_str, name, name))
        }
        Value::Bool(b) => {
            // Bool needs type (else "true"/"false" are strings)
            Ok(format!("{}<{} type=\"bool\">{}</{}>\n", indent_str, name, b, name))
        }
        Value::Number(n) => {
            // Numbers auto-detect, no type needed
            Ok(format!("{}<{}>{}</{}>\n", indent_str, name, n, name))
        }
        Value::String(s) => {
            let escaped = escape_xml(s);
            // Check if string looks like a number - needs t="s" to prevent auto-detection
            let looks_like_number = s.parse::<f64>().is_ok();
            if looks_like_number {
                Ok(format!("{}<{} t=\"s\">{}</{}>\n", indent_str, name, escaped, name))
            } else {
                // Normal strings auto-detect
                Ok(format!("{}<{}>{}</{}>\n", indent_str, name, escaped, name))
            }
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
        return Ok(format!("{}<{} type=\"list\"/>\n", indent_str, name));
    }
    
    // All arrays use type="list" consistently
    let mut output = format!("{}<{} type=\"list\">\n", indent_str, name);
    
    for item in arr {
        match item {
            Value::Null => {
                // Null needs t="u" (undefined/null)
                output.push_str(&format!("{}<i t=\"u\">null</i>\n", child_indent_str));
            }
            Value::Bool(b) => {
                // Bool needs t="b" (else "true"/"false" are strings)
                output.push_str(&format!("{}<i t=\"b\">{}</i>\n", child_indent_str, b));
            }
            Value::Number(n) => {
                // Numbers auto-detect, no type needed
                output.push_str(&format!("{}<i>{}</i>\n", child_indent_str, n));
            }
            Value::String(s) => {
                let escaped = escape_xml(s);
                // Strings need t="s" to prevent auto-detection as numbers
                output.push_str(&format!("{}<i t=\"s\">{}</i>\n", child_indent_str, escaped));
            }
            Value::Array(inner_arr) => {
                // Nested array
                output.push_str(&serialize_array("i", inner_arr, indent + 1)?);
            }
            Value::Object(map) => {
                // Object in array (structure implies type)
                output.push_str(&format!("{}<i>\n", child_indent_str));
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
        // Empty object - no type needed, structure is clear
        return Ok(format!("{}<{}/>\n", indent_str, name));
    }
    
    // Objects don't need type attribute - structure (child elements) implies it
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

/// Parse XML with type attribute support (structure-based)
pub fn deserialize_from_xml(xml: &str) -> Result<Value> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    
    let mut buf = Vec::new();
    // Stack: (element_name, content, type_attr)
    enum Content {
        Object(Map<String, Value>),
        Array(Vec<Value>),
        Text(String),
    }
    let mut stack: Vec<(String, Content, Option<String>)> = Vec::new();
    let mut root_obj = Map::new();
    
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                
                // Skip root element
                if name == "root" {
                    buf.clear();
                    continue;
                }
                
                // Read type attribute if present (type="..." or t="...")
                let mut elem_type: Option<String> = None;
                for attr_result in e.attributes() {
                    if let Ok(attr) = attr_result {
                        let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                        let value = String::from_utf8_lossy(&attr.value).to_string();
                        if key == "type" || key == "t" {
                            elem_type = Some(value);
                        }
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
                if name == "root" {
                    continue;
                }
                
                let mut elem_type: Option<String> = None;
                for attr_result in e.attributes() {
                    if let Ok(attr) = attr_result {
                        let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                        let value = String::from_utf8_lossy(&attr.value).to_string();
                        if key == "type" || key == "t" {
                            elem_type = Some(value);
                        }
                    }
                }
                
                let value = match elem_type.as_deref() {
                    Some("null") | Some("u") | Some("x") => Value::Null,
                    Some("list") | Some("l") => Value::Array(vec![]),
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
                
                if name == "root" {
                    break;
                }
                
                // Pop and process based on whether it had text or children
                if let Some((elem_name, content, type_attr)) = stack.pop() {
                    if elem_name != name {
                        // Name mismatch, skip
                        continue;
                    }
                    
                    let value = match content {
                        Content::Text(text) => {
                            // Primitive value
                            match type_attr.as_deref() {
                                Some("num") | Some("n") => {
                                    // Explicit number type
                                    if let Ok(num) = text.parse::<i64>() {
                                        Value::Number(num.into())
                                    } else if let Ok(num) = text.parse::<f64>() {
                                        Value::Number(serde_json::Number::from_f64(num).unwrap_or(0.into()))
                                    } else {
                                        Value::String(text)
                                    }
                                }
                                Some("bool") | Some("b") => {
                                    // Explicit bool type (required since "true"/"false" are strings otherwise)
                                    Value::Bool(text == "true")
                                }
                                Some("null") | Some("u") | Some("x") => {
                                    // Explicit null/undefined type
                                    Value::Null
                                }
                                Some("str") | Some("s") => {
                                    // Explicit string type
                                    Value::String(text)
                                }
                                Some("list") | Some("l") => {
                                    // Array type (shouldn't have text content, but handle gracefully)
                                    Value::String(text)
                                }
                                None => {
                                    // Auto-detect: try number first, else string
                                    if let Ok(num) = text.parse::<i64>() {
                                        Value::Number(num.into())
                                    } else if let Ok(num) = text.parse::<f64>() {
                                        Value::Number(serde_json::Number::from_f64(num).unwrap_or(0.into()))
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
                            Value::Object(map)
                        }
                        Content::Array(arr) => {
                            // Array with items
                            Value::Array(arr)
                        }
                    };
                    
                    // Insert into parent or root
                    if let Some((_, content, _)) = stack.last_mut() {
                        match content {
                            Content::Object(ref mut parent_map) => {
                                parent_map.insert(elem_name, value);
                            }
                            Content::Array(ref mut arr) => {
                                arr.push(value);
                            }
                            _ => {}
                        }
                    } else {
                        root_obj.insert(elem_name, value);
                    }
                }
            }
            
            Ok(Event::Eof) => break,
            Err(e) => bail!("Error parsing XML at position {}: {:?}", reader.buffer_position(), e),
            _ => {}
        }
        
        buf.clear();
    }
    
    Ok(Value::Object(root_obj))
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
        assert!(xml.contains("<name>Alice</name>"));  // String auto-detects
        assert!(xml.contains("<age>30</age>"));  // Number auto-detects
        assert!(xml.contains("<active type=\"bool\">true</active>"));  // Bool needs type
    }
    
    #[test]
    fn test_serialize_homogeneous_array() {
        let val = json!({"numbers": [1, 2, 3]});
        let xml = serialize_to_xml(&val, None).unwrap();
        
        // All arrays use type="list", numbers auto-detect (no type needed)
        assert!(xml.contains("<numbers type=\"list\">"));
        assert!(xml.contains("<i>1</i>"));
        assert!(xml.contains("<i>2</i>"));
        assert!(xml.contains("<i>3</i>"));
    }
    
    #[test]
    fn test_serialize_mixed_array() {
        let val = json!({"mixed": [1, "two", true, null]});
        let xml = serialize_to_xml(&val, None).unwrap();
        
        // Mixed arrays: type="list" with per-item type hints
        assert!(xml.contains("<mixed type=\"list\">"));
        assert!(xml.contains("<i>1</i>"));  // Number auto-detects
        assert!(xml.contains("<i t=\"s\">two</i>"));  // String needs t="s"
        assert!(xml.contains("<i t=\"b\">true</i>"));  // Bool needs t="b"
        assert!(xml.contains("<i t=\"u\">null</i>"));  // Null needs t="u"
    }
}

