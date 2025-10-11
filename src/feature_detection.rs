use crate::warnings::{Warning, WarningCollector};

/// Detect unsupported YAML features in the input
pub fn detect_yaml_unsupported_features(input: &str) -> WarningCollector {
    let mut warnings = WarningCollector::new();
    
    for (line_num, line) in input.lines().enumerate() {
        let line_number = line_num + 1;
        let trimmed = line.trim();
        
        // Detect anchors (&anchor)
        if let Some(anchor_pos) = trimmed.find(" &") {
            if let Some(rest) = trimmed.get(anchor_pos + 2..) {
                if let Some(anchor_name) = rest.split_whitespace().next() {
                    warnings.add(
                        Warning::new(
                            "YAML anchor",
                            "JSON does not support anchors; this reference will be expanded inline"
                        )
                        .with_line(line_number)
                        .with_element(format!("&{}", anchor_name))
                    );
                }
            }
        }
        
        // Detect aliases (*alias)
        if let Some(alias_pos) = trimmed.find(" *") {
            if let Some(rest) = trimmed.get(alias_pos + 2..) {
                if let Some(alias_name) = rest.split_whitespace().next() {
                    warnings.add(
                        Warning::new(
                            "YAML alias",
                            "JSON does not support aliases; this will be expanded inline"
                        )
                        .with_line(line_number)
                        .with_element(format!("*{}", alias_name))
                    );
                }
            }
        }
        
        // Detect merge keys (<<)
        if trimmed.contains("<<:") {
            warnings.add(
                Warning::new(
                    "YAML merge key",
                    "JSON does not support merge keys; properties will be expanded"
                )
                .with_line(line_number)
                .with_element("<<:")
            );
        }
        
        // Detect explicit tags (!!type)
        if let Some(tag_pos) = trimmed.find("!!") {
            if let Some(rest) = trimmed.get(tag_pos + 2..) {
                if let Some(tag_name) = rest.split_whitespace().next() {
                    warnings.add(
                        Warning::new(
                            format!("YAML tag '!!{}'", tag_name),
                            "JSON does not support type tags; value will be converted to nearest JSON type"
                        )
                        .with_line(line_number)
                        .with_element(format!("!!{}", tag_name))
                    );
                }
            }
        }
        
        // Detect document markers
        if trimmed == "---" || trimmed == "..." {
            warnings.add(
                Warning::new(
                    "YAML document marker",
                    "JSON does not support multiple documents; only the first document will be converted"
                )
                .with_line(line_number)
                .with_element(trimmed)
            );
        }
        
        // Detect complex keys (? key : value)
        if trimmed.starts_with("?") && trimmed.len() > 1 {
            warnings.add(
                Warning::new(
                    "YAML complex key",
                    "JSON only supports string keys; complex keys will be stringified"
                )
                .with_line(line_number)
                .with_element("? key")
            );
        }
    }
    
    warnings
}

/// Detect unsupported XML features in the input
pub fn detect_xml_unsupported_features(input: &str) -> WarningCollector {
    let mut warnings = WarningCollector::new();
    let mut in_cdata = false;
    let mut in_doctype = false;
    
    for (line_num, line) in input.lines().enumerate() {
        let line_number = line_num + 1;
        let trimmed = line.trim();
        
        // Track DOCTYPE
        if trimmed.contains("<!DOCTYPE") {
            in_doctype = true;
        }
        if in_doctype {
            if trimmed.contains("]>") || trimmed.ends_with(">") {
                in_doctype = false;
            }
            warnings.add(
                Warning::new(
                    "XML DOCTYPE declaration",
                    "JSON does not support DOCTYPE; declaration will be ignored"
                )
                .with_line(line_number)
                .with_element("<!DOCTYPE>")
            );
            continue;
        }
        
        // Detect entity references (&entity;)
        if let Some(entity_start) = trimmed.find('&') {
            if let Some(entity_end) = trimmed[entity_start..].find(';') {
                let entity = &trimmed[entity_start..entity_start + entity_end + 1];
                // Skip standard XML entities
                if !["&lt;", "&gt;", "&amp;", "&quot;", "&apos;"].contains(&entity) {
                    warnings.add(
                        Warning::new(
                            format!("XML entity reference '{}'", entity),
                            "JSON does not support entity references; entity will be expanded if defined"
                        )
                        .with_line(line_number)
                        .with_element(entity)
                    );
                }
            }
        }
        
        // Detect CDATA sections
        if trimmed.contains("<![CDATA[") {
            in_cdata = true;
            warnings.add(
                Warning::new(
                    "XML CDATA section",
                    "JSON does not support CDATA; content will be treated as regular text"
                )
                .with_line(line_number)
                .with_element("<![CDATA[")
            );
        }
        if in_cdata && trimmed.contains("]]>") {
            in_cdata = false;
        }
        
        // Detect processing instructions (<?instruction?>)
        if let Some(pi_start) = trimmed.find("<?") {
            if let Some(pi_end) = trimmed[pi_start..].find("?>") {
                let pi = &trimmed[pi_start + 2..pi_start + pi_end];
                let pi_name = pi.split_whitespace().next().unwrap_or("unknown");
                // Skip XML declaration
                if pi_name != "xml" {
                    warnings.add(
                        Warning::new(
                            format!("XML processing instruction '<?{}?>'", pi_name),
                            "JSON does not support processing instructions; instruction will be ignored"
                        )
                        .with_line(line_number)
                        .with_element(format!("<?{}?>", pi_name))
                    );
                }
            }
        }
        
        // Detect attributes (simplified detection)
        if let Some(tag_start) = trimmed.find('<') {
            if let Some(tag_end) = trimmed[tag_start..].find('>') {
                let tag = &trimmed[tag_start..tag_start + tag_end];
                // Check if tag has attributes (contains '=' before '>')
                if tag.contains('=') && !tag.starts_with("<?") && !tag.starts_with("<!") {
                    // Extract element name
                    let element_name = tag[1..].split_whitespace().next().unwrap_or("element");
                    // Skip our type attributes
                    let has_non_type_attr = tag.split_whitespace().any(|part| {
                        part.starts_with(|c: char| c != 't' && c != 'T') && part.contains('=')
                    });
                    
                    if has_non_type_attr && !element_name.starts_with('/') {
                        warnings.add(
                            Warning::new(
                                format!("XML attributes on '<{}'", element_name),
                                "JSON does not support attributes; only 'type' and 't' attributes are preserved, others will be ignored"
                            )
                            .with_line(line_number)
                            .with_element(element_name)
                        );
                    }
                }
            }
        }
        
        // Detect namespaces (xmlns:)
        if trimmed.contains("xmlns:") || trimmed.contains("xmlns=") {
            warnings.add(
                Warning::new(
                    "XML namespace declaration",
                    "JSON does not support namespaces; namespace prefixes will be preserved in element names"
                )
                .with_line(line_number)
                .with_element("xmlns")
            );
        }
    }
    
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_detect_yaml_anchors() {
        let yaml = r#"
defaults: &default_person
  role: employee
person1:
  <<: *default_person
  name: Alice
"#;
        
        let warnings = detect_yaml_unsupported_features(yaml);
        assert!(warnings.has_warnings());
        assert!(warnings.count() >= 2); // anchor and alias
    }
    
    #[test]
    fn test_detect_yaml_tags() {
        let yaml = r#"
name: !!str Alice
age: !!int 30
"#;
        
        let warnings = detect_yaml_unsupported_features(yaml);
        assert!(warnings.has_warnings());
        assert!(warnings.count() >= 2); // two tags
    }
    
    #[test]
    fn test_detect_xml_cdata() {
        let xml = r#"
<root>
  <script><![CDATA[x < 10 && y > 5]]></script>
</root>
"#;
        
        let warnings = detect_xml_unsupported_features(xml);
        assert!(warnings.has_warnings());
    }
    
    #[test]
    fn test_detect_xml_attributes() {
        let xml = r#"
<root>
  <person id="123" role="admin">Alice</person>
</root>
"#;
        
        let warnings = detect_xml_unsupported_features(xml);
        assert!(warnings.has_warnings());
    }
}

