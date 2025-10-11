use anyhow::Result;
use std::collections::{HashMap, HashSet};

/// Represents a comment and its position relative to data
#[derive(Debug, Clone)]
pub struct Comment {
    pub text: Vec<String>, // Lines of comment text (after stripping ONE marker)
    pub position: CommentPosition,
}

impl Comment {
    /// Check if this is a multi-line comment based on content
    pub fn is_multiline(&self) -> bool {
        self.text.len() > 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CommentPosition {
    Before,  // Comment appears before the element
    After,   // Comment appears after/inline with the element
}

/// Stores comments associated with JSON paths
#[derive(Debug, Default, Clone)]
pub struct CommentMap {
    /// Maps JSON pointer paths to their comments
    /// Example: "/users/0/name" -> Comment
    comments: HashMap<String, Vec<Comment>>,
}

impl CommentMap {
    pub fn new() -> Self {
        Self {
            comments: HashMap::new(),
        }
    }

    pub fn add_comment(&mut self, path: String, comment: Comment) {
        self.comments.entry(path).or_insert_with(Vec::new).push(comment);
    }

    pub fn get_comments(&self, path: &str) -> Option<&Vec<Comment>> {
        self.comments.get(path)
    }

    pub fn all_paths(&self) -> Vec<&String> {
        self.comments.keys().collect()
    }
}

/// Extract comments from JSON5 source
pub fn extract_json5_comments(source: &str) -> Result<CommentMap> {
    let mut comment_map = CommentMap::new();
    
    // Track the path context and pending comments
    let mut pending_comments = Vec::new();
    let mut in_multiline_comment = false;
    let mut multiline_lines: Vec<String> = Vec::new();
    let mut path_stack: Vec<String> = vec![];
    let mut line_number = 0;
    
    for line in source.lines() {
        line_number += 1;
        let trimmed = line.trim();
        let original_line = line;
        
        // Handle multi-line comment continuation
        if in_multiline_comment {
            if let Some(end_pos) = trimmed.find("*/") {
                // End of multi-line comment
                let comment_part = trimmed[..end_pos].trim().trim_start_matches('*').trim();
                if !comment_part.is_empty() {
                    multiline_lines.push(comment_part.to_string());
                }
                
                if !multiline_lines.is_empty() {
                    pending_comments.push((Comment {
                        text: multiline_lines.clone(),
                        position: CommentPosition::Before,
                    }, line_number));
                }
                
                multiline_lines.clear();
                in_multiline_comment = false;
                continue;
            } else {
                // Continue accumulating multi-line comment
                let comment_part = trimmed.trim_start_matches('*').trim();
                if !comment_part.is_empty() {
                    multiline_lines.push(comment_part.to_string());
                }
                continue;
            }
        }
        
        // Check for start of multi-line comment
        if let Some(comment_start) = trimmed.find("/*") {
            if let Some(comment_end) = trimmed.find("*/") {
                // Single-line multi-line comment
                let comment_text = trimmed[comment_start + 2..comment_end].trim().to_string();
                if !comment_text.is_empty() {
                    pending_comments.push((Comment {
                        text: vec![comment_text],
                        position: CommentPosition::Before,
                    }, line_number));
                }
            } else {
                // Start of multi-line comment spanning multiple lines
                in_multiline_comment = true;
                let comment_part = trimmed[comment_start + 2..].trim();
                if !comment_part.is_empty() {
                    multiline_lines.push(comment_part.to_string());
                }
            }
            continue;
        }
        
        // Check for single-line comment
        if let Some(comment_start) = trimmed.find("//") {
            let comment_text = trimmed[comment_start + 2..].trim().to_string();
            if !comment_text.is_empty() {
                pending_comments.push((Comment {
                    text: vec![comment_text],
                    position: CommentPosition::Before,
                }, line_number));
            }
            continue;
        }
        
        // Look for a key (property name)
        let mut found_key_with_object = false;
        if trimmed.contains('"') {
            if let Some(key_start) = trimmed.find('"') {
                if let Some(key_end) = trimmed[key_start + 1..].find('"') {
                    let key = &trimmed[key_start + 1..key_start + 1 + key_end];
                    
                    // Check if this is actually a key (followed by colon)
                    let after_key = &trimmed[key_start + 1 + key_end + 1..];
                    if after_key.trim_start().starts_with(':') {
                        // Build full path
                        let full_path = if path_stack.is_empty() {
                            format!("/{}", key)
                        } else {
                            format!("{}/{}", path_stack.join(""), key)
                        };
                        
                        // Only associate comments that are immediately before this key
                        // (within the last 5 lines to allow for multi-line comments)
                        let mut comments_to_add = Vec::new();
                        let mut last_comment_line = 0;
                        pending_comments.retain(|(comment, comment_line)| {
                            // Add all consecutive comments within 5 lines
                            if line_number - comment_line <= 5 && 
                               (comments_to_add.is_empty() || *comment_line > last_comment_line - 2) {
                                comments_to_add.push(comment.clone());
                                last_comment_line = *comment_line;
                                false // Remove from pending
                            } else {
                                true // Keep in pending
                            }
                        });
                        
                        for comment in comments_to_add {
                            comment_map.add_comment(full_path.clone(), comment);
                        }
                        
                        // Check if this key's value is an object - update path stack BEFORE processing next line
                        if after_key.contains('{') {
                            // Count braces after the opening to see if object closes on same line
                            let opens = after_key.matches('{').count();
                            let closes = after_key.matches('}').count();
                            if opens > closes {
                                path_stack.push(format!("/{}", key));
                                found_key_with_object = true;
                            }
                        }
                    }
                }
            }
        }
        
        // Pop from stack when closing braces (but skip if we just pushed)
        if !found_key_with_object {
            let close_braces = original_line.matches('}').count();
            if close_braces > 0 && !path_stack.is_empty() {
                for _ in 0..close_braces.min(path_stack.len()) {
                    path_stack.pop();
                }
            }
        }
    }
    
    Ok(comment_map)
}

/// Extract comments from YAML source
pub fn extract_yaml_comments(source: &str) -> Result<CommentMap> {
    let mut comment_map = CommentMap::new();
    let mut pending_comments: Vec<String> = Vec::new();
    let mut path_stack: Vec<String> = Vec::new();
    let mut prev_indent = 0;
    
    for line in source.lines() {
        let trimmed = line.trim();
        
        // Check if this is a comment line
        if let Some(rest) = trimmed.strip_prefix('#') {
            // Strip ONE # (the marker), keep the rest (including additional # chars)
            // But trim leading/trailing whitespace for cleaner storage
            pending_comments.push(rest.trim().to_string());
            continue;
        }
        
        // Check if this line has a key (property name)
        if let Some(colon_pos) = trimmed.find(':') {
            let key = trimmed[..colon_pos].trim();
            
            // Skip if it's just a value or list marker
            if !key.is_empty() && !key.starts_with('-') && !key.starts_with('"') {
                // Track indentation to maintain path stack
                let indent = line.len() - line.trim_start().len();
                
                // Pop from stack if we've dedented
                while !path_stack.is_empty() && indent <= prev_indent && prev_indent > 0 {
                    path_stack.pop();
                    prev_indent = if path_stack.is_empty() { 0 } else { prev_indent - 2 };
                }
                
                // Build full path
                let path = if path_stack.is_empty() {
                    format!("/{}", key)
                } else {
                    format!("{}/{}", path_stack.join(""), key)
                };
                
                // Associate any pending comments with this key
                if !pending_comments.is_empty() {
                    comment_map.add_comment(
                        path.clone(),
                        Comment {
                            text: pending_comments.clone(),
                            position: CommentPosition::Before,
                        },
                    );
                    pending_comments.clear();
                }
                
                // Check if this key has nested content (no value on same line)
                let rest_of_line = trimmed[colon_pos + 1..].trim();
                if rest_of_line.is_empty() {
                    // This key likely has nested content
                    path_stack.push(format!("/{}", key));
                    prev_indent = indent;
                }
            }
        }
    }
    
    Ok(comment_map)
}

/// Extract comments from XML source
pub fn extract_xml_comments(source: &str) -> Result<CommentMap> {
    let mut comment_map = CommentMap::new();
    let mut pending_comments: Vec<Comment> = Vec::new();  // Changed to Vec<Comment>
    let mut in_comment = false;
    let mut comment_lines: Vec<String> = Vec::new();
    let mut path_stack: Vec<String> = Vec::new();
    
    for line in source.lines() {
        let trimmed = line.trim();
        
        // Handle multi-line XML comments
        if in_comment {
            if let Some(end_pos) = trimmed.find("-->") {
                // End of comment
                let comment_part = trimmed[..end_pos].trim().to_string();
                if !comment_part.is_empty() {
                    comment_lines.push(comment_part);
                }
                
                if !comment_lines.is_empty() {
                    // Multi-line XML comment becomes one Comment
                    pending_comments.push(Comment {
                        text: comment_lines.clone(),
                        position: CommentPosition::Before,
                    });
                    comment_lines.clear();
                }
                
                in_comment = false;
                continue;
            } else {
                // Continue accumulating comment
                if !trimmed.is_empty() {
                    comment_lines.push(trimmed.to_string());
                }
                continue;
            }
        }
        
        // Check for XML comment
        if let Some(comment_start) = trimmed.find("<!--") {
            if let Some(comment_end) = trimmed.find("-->") {
                // Single-line XML comment becomes its own Comment
                let comment_text = trimmed[comment_start + 4..comment_end].trim().to_string();
                if !comment_text.is_empty() {
                    pending_comments.push(Comment {
                        text: vec![comment_text],
                        position: CommentPosition::Before,
                    });
                }
            } else {
                // Start of multi-line comment
                in_comment = true;
                let comment_part = trimmed[comment_start + 4..].trim();
                if !comment_part.is_empty() {
                    comment_lines.push(comment_part.to_string());
                }
            }
            continue;
        }
        
        // Check for closing tag
        if trimmed.starts_with("</") {
            if let Some(end_pos) = trimmed.find('>') {
                let tag = &trimmed[2..end_pos];
                // Pop from path stack
                if !path_stack.is_empty() {
                    let last_tag = path_stack.last().map(|s| s.trim_start_matches('/')).unwrap_or("");
                    if last_tag == tag {
                        path_stack.pop();
                    }
                }
            }
            continue;
        }
        
        // Check for opening XML element
        if trimmed.starts_with('<') && !trimmed.starts_with("</") && !trimmed.starts_with("<?") {
            // Extract tag name
            let tag = if let Some(space_pos) = trimmed.find(' ') {
                &trimmed[1..space_pos]
            } else if let Some(end_pos) = trimmed.find('>') {
                &trimmed[1..end_pos]
            } else {
                continue;
            };
            
            // Skip root element
            if tag == "root" {
                continue;
            }
            
            // Build full path
            let path = if path_stack.is_empty() {
                format!("/{}", tag)
            } else {
                format!("{}/{}", path_stack.join(""), tag)
            };
            
            // Associate pending comments with this element
            if !pending_comments.is_empty() {
                for comment in pending_comments.drain(..) {
                    comment_map.add_comment(path.clone(), comment);
                }
            }
            
            // Check if this is a self-closing tag or has child elements
            if !trimmed.contains("/>") {
                // This element likely has children or content, add to stack
                // But only if it's not an inline element (has content on same line)
                let after_tag = if let Some(pos) = trimmed.find('>') {
                    trimmed[pos+1..].trim()
                } else {
                    ""
                };
                
                // If there's no content or closing tag on the same line, treat as parent
                if after_tag.is_empty() || !after_tag.contains(&format!("</{}>", tag)) {
                    path_stack.push(format!("/{}", tag));
                }
            }
        }
    }
    
    Ok(comment_map)
}

/// Generate YAML with comments
pub fn add_yaml_comments(yaml: &str, comments: &CommentMap) -> String {
    let mut result = String::new();
    let mut used_comments: HashSet<String> = HashSet::new();
    let mut yaml_path_stack: Vec<String> = vec![];
    let mut prev_indent = 0;
    
    for line in yaml.lines() {
        let trimmed = line.trim();
        let current_indent = line.len() - trimmed.len();
        
        // Update path stack based on indentation
        if current_indent < prev_indent {
            // Pop stack when dedenting
            let levels_to_pop = (prev_indent - current_indent) / 2;
            for _ in 0..levels_to_pop {
                if !yaml_path_stack.is_empty() {
                    yaml_path_stack.pop();
                }
            }
        }
        
        // Check if this line defines a key
        if let Some(colon_pos) = trimmed.find(':') {
            let key = trimmed[..colon_pos].trim().trim_start_matches('-').trim();
            
            // Skip if it's just a value or list marker
            if !key.is_empty() && !key.starts_with('"') {
                // Build current path
                let current_path = if yaml_path_stack.is_empty() {
                    format!("/{}", key)
                } else {
                    format!("{}/{}", yaml_path_stack.join(""), key)
                };
                
                // Check if we have comments for this path
                if let Some(comment_list) = comments.get_comments(&current_path) {
                    for comment in comment_list {
                        let comment_key = format!("{}:{}", current_path, comment.text.join("|"));
                        if !used_comments.contains(&comment_key) {
                            let indent = line.len() - line.trim_start().len();
                            
                            // Output each line of the comment
                            // Add ONE # to each line (strip-one-# rule in reverse)
                            for line_text in &comment.text {
                                result.push_str(&" ".repeat(indent));
                                result.push('#'); // Add ONE #
                                if !line_text.is_empty() && !line_text.starts_with(' ') {
                                    result.push(' '); // Add space for readability
                                }
                                result.push_str(line_text);
                                result.push('\n');
                            }
                            used_comments.insert(comment_key);
                        }
                    }
                }
                
                // Check if this key likely has nested content
                let rest_of_line = trimmed[colon_pos + 1..].trim();
                if rest_of_line.is_empty() || rest_of_line == "|" || rest_of_line == ">" {
                    // Update stack for next level - pop current level first if same indent
                    if current_indent == prev_indent && !yaml_path_stack.is_empty() {
                        yaml_path_stack.pop();
                    }
                    yaml_path_stack.push(format!("/{}", key));
                } else if current_indent == prev_indent && !yaml_path_stack.is_empty() {
                    // Same level key, replace top of stack
                    yaml_path_stack.pop();
                    yaml_path_stack.push(format!("/{}", key));
                }
            }
        }
        
        result.push_str(line);
        result.push('\n');
        prev_indent = current_indent;
    }
    
    result
}

/// Generate XML with comments
pub fn add_xml_comments(xml: &str, comments: &CommentMap) -> String {
    let mut result = String::new();
    let mut used_comments: std::collections::HashSet<String> = std::collections::HashSet::new();
    
    for line in xml.lines() {
        let trimmed = line.trim();
        
        // Check if this line contains an opening element we have comments for
        for path in comments.all_paths() {
            // Extract just the last part of the path for matching
            let key = path.split('/').last().unwrap_or(path);
            
            // Match opening tags: <key or <key type="..." etc
            if (trimmed.starts_with(&format!("<{}", key)) || 
                trimmed.contains(&format!("<{} ", key)) ||
                trimmed.contains(&format!("<{}\t", key))) && 
               !trimmed.starts_with(&format!("</{}", key)) {
                // Add comments before this line (but only if not already used)
                if let Some(comment_list) = comments.get_comments(path) {
                    for comment in comment_list {
                        let comment_key = format!("{}:{}", path, comment.text.join("|"));
                        if !used_comments.contains(&comment_key) {
                            let indent = line.len() - line.trim_start().len();
                            
                            // Format based on whether it's multi-line
                            if comment.is_multiline() {
                                // Multi-line: <!-- \n text \n text \n -->
                                result.push_str(&" ".repeat(indent));
                                result.push_str("<!--\n");
                                for line_text in &comment.text {
                                    result.push_str(&" ".repeat(indent));
                                    result.push_str(line_text);
                                    result.push('\n');
                                }
                                result.push_str(&" ".repeat(indent));
                                result.push_str("-->\n");
                            } else {
                                // Single-line: <!-- text -->
                                result.push_str(&" ".repeat(indent));
                                result.push_str(&format!("<!-- {} -->\n", comment.text[0]));
                            }
                            
                            used_comments.insert(comment_key);
                        }
                    }
                }
                break; // Only process first matching key per line
            }
        }
        result.push_str(line);
        result.push('\n');
    }
    
    result
}

/// Generate JSON5 with comments
pub fn add_json_comments(json: &str, comments: &CommentMap) -> String {
    let mut result = String::new();
    let mut used_comments: std::collections::HashSet<String> = std::collections::HashSet::new();
    
    for line in json.lines() {
        // Check if this line contains a key we have comments for
        for path in comments.all_paths() {
            // Extract just the last part of the path for matching
            let key = path.split('/').last().unwrap_or(path);
            
            if line.contains(&format!("\"{}\"", key)) {
                // Add comments before this line (but only if not already used)
                if let Some(comment_list) = comments.get_comments(path) {
                    for comment in comment_list {
                        let comment_key = format!("{}:{}", path, comment.text.join("|"));
                        if !used_comments.contains(&comment_key) {
                            let indent = line.len() - line.trim_start().len();
                            
                            // Always use /* */ format in JSON
                            result.push_str(&" ".repeat(indent));
                            if !comment.is_multiline() {
                                // Single line: /* text */
                                result.push_str(&format!("/* {} */\n", comment.text[0]));
                            } else {
                                // Multi-line: /* \n text \n text \n */
                                result.push_str("/*\n");
                                for line_text in &comment.text {
                                    result.push_str(&" ".repeat(indent));
                                    result.push_str(line_text);
                                    result.push('\n');
                                }
                                result.push_str(&" ".repeat(indent));
                                result.push_str("*/\n");
                            }
                            used_comments.insert(comment_key);
                        }
                    }
                }
            }
        }
        result.push_str(line);
        result.push('\n');
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_json5_single_line_comment() {
        let json5 = r#"{
  // This is a comment
  "name": "Alice"
}"#;
        
        let comments = extract_json5_comments(json5).unwrap();
        assert!(comments.all_paths().len() > 0);
    }

    #[test]
    fn test_extract_json5_multi_line_comment() {
        let json5 = r#"{
  /* This is a comment */
  "name": "Alice"
}"#;
        
        let comments = extract_json5_comments(json5).unwrap();
        assert!(comments.all_paths().len() > 0);
    }

    #[test]
    fn test_add_yaml_comments() {
        let yaml = "name: Alice\nage: 30\n";
        let mut comments = CommentMap::new();
        comments.add_comment(
            "/name".to_string(),
            Comment {
                text: vec!["User name".to_string()],
                position: CommentPosition::Before,
            },
        );
        
        let result = add_yaml_comments(yaml, &comments);
        assert!(result.contains("# User name"));
    }

    #[test]
    fn test_add_xml_comments() {
        let xml = "<root>\n  <name>Alice</name>\n</root>\n";
        let mut comments = CommentMap::new();
        comments.add_comment(
            "/name".to_string(),
            Comment {
                text: vec!["User name".to_string()],
                position: CommentPosition::Before,
            },
        );
        
        let result = add_xml_comments(xml, &comments);
        assert!(result.contains("<!-- User name -->"));
    }
}

