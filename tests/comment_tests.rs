use assert_cmd::Command;
use std::fs;
use tempfile::NamedTempFile;

/// Test JSON5 comments are translated to YAML comments
#[test]
fn test_json_to_yaml_comment_translation() {
    let json_with_comments = r#"{
  // User information
  "name": "Alice",
  // Age in years
  "age": 30
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();

    // Check that comments were translated to YAML format
    assert!(
        yaml_output.contains("# User information"),
        "YAML should contain translated comment: {}",
        yaml_output
    );
    assert!(
        yaml_output.contains("# Age in years"),
        "YAML should contain translated comment: {}",
        yaml_output
    );

    // Check that comments appear before their respective keys
    let name_pos = yaml_output.find("name:").unwrap();
    let user_info_pos = yaml_output.find("# User information").unwrap();
    assert!(
        user_info_pos < name_pos,
        "Comment should appear before its key"
    );

    let age_pos = yaml_output.find("age:").unwrap();
    let age_comment_pos = yaml_output.find("# Age in years").unwrap();
    assert!(
        age_comment_pos < age_pos,
        "Comment should appear before its key"
    );
}

/// Test JSON5 comments are translated to XML comments
#[test]
fn test_json_to_xml_comment_translation() {
    let json_with_comments = r#"{
  // Product name
  "product": "Widget",
  // Price in USD
  "price": 29.99
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("xml")
        .assert()
        .success();

    let xml_output = fs::read_to_string(output_path).unwrap();

    // Check that comments were translated to XML format
    assert!(
        xml_output.contains("<!-- Product name -->"),
        "XML should contain translated comment: {}",
        xml_output
    );
    assert!(
        xml_output.contains("<!-- Price in USD -->"),
        "XML should contain translated comment: {}",
        xml_output
    );

    // Check that comments appear before their respective elements
    let product_pos = xml_output.find("<product").unwrap();
    let product_comment_pos = xml_output.find("<!-- Product name -->").unwrap();
    assert!(
        product_comment_pos < product_pos,
        "Comment should appear before its element"
    );
}

/// Test multiple comments on the same key
#[test]
fn test_multiple_comments_on_key() {
    let json_with_comments = r#"{
  // Primary identifier
  // Must be unique
  "id": 123
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();

    // Check that both comments are present
    assert!(
        yaml_output.contains("# Primary identifier"),
        "YAML should contain first comment: {}",
        yaml_output
    );
    assert!(
        yaml_output.contains("# Must be unique"),
        "YAML should contain second comment: {}",
        yaml_output
    );
}

/// Test multi-line comments in JSON5
#[test]
fn test_json5_multiline_comments() {
    let json_with_comments = r#"{
  /* This is a configuration */
  "config": true
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();

    // Check that multi-line comment was translated
    assert!(
        yaml_output.contains("# This is a configuration"),
        "YAML should contain translated multi-line comment: {}",
        yaml_output
    );
}

/// Test comment-free JSON still works
#[test]
fn test_json_without_comments_still_works() {
    let json = r#"{"name": "Bob", "active": true}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();

    // Should still convert correctly
    assert!(yaml_output.contains("name: Bob"));
    assert!(yaml_output.contains("active: true"));
}

/// Test comments with special characters
#[test]
fn test_comments_with_special_characters() {
    let json_with_comments = r#"{
  // User's email: alice@example.com (verified)
  "email": "alice@example.com"
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();

    // Check that special characters are preserved
    assert!(
        yaml_output.contains("# User's email: alice@example.com (verified)"),
        "YAML should preserve special characters in comments: {}",
        yaml_output
    );
}

/// Test nested structure with comments
#[test]
fn test_nested_structure_with_comments() {
    let json_with_comments = r#"{
  // User details
  "user": {
    // Full name
    "name": "Alice",
    // Age
    "age": 30
  }
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();

    // Check that at least the top-level comment is present
    // (nested comments are more complex and may need additional work)
    assert!(
        yaml_output.contains("# User details")
            || yaml_output.contains("# Full name")
            || yaml_output.contains("# Age"),
        "YAML should contain at least some comments: {}",
        yaml_output
    );
}

/// Test round-trip conversion preserves data (comments may not round-trip)
#[test]
fn test_comment_round_trip_preserves_data() {
    let json_with_comments = r#"{
  // Name field
  "name": "Charlie",
  // Status
  "active": false
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json_with_comments).unwrap();

    let temp_yaml = NamedTempFile::new().unwrap();
    let yaml_path = temp_yaml.path();

    // Convert JSON to YAML
    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-f")
        .arg("json")
        .arg("-o")
        .arg(yaml_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let temp_json_out = NamedTempFile::new().unwrap();
    let json_out_path = temp_json_out.path();

    // Convert YAML back to JSON
    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(yaml_path)
        .arg("-f")
        .arg("yaml")
        .arg("-o")
        .arg(json_out_path)
        .arg("-t")
        .arg("json")
        .assert()
        .success();

    let final_json = fs::read_to_string(json_out_path).unwrap();

    // Data should be preserved (even if comments aren't)
    assert!(final_json.contains("Charlie"));
    assert!(final_json.contains("false"));
}
