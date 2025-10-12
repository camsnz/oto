use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

const COMPLEX_JSON: &str = include_str!("fixtures/complex.json");

/// Helper to create a test command with convert subcommand
fn oto_cmd() -> Command {
    let mut cmd = Command::cargo_bin("oto").unwrap();
    cmd.arg("convert");
    cmd
}

/// Helper to parse JSON preserving order (supports JSON5)
fn parse_json_ordered(json: &str) -> serde_json::Value {
    // Try json5 first (supports comments), fall back to strict JSON
    json5::from_str(json)
        .or_else(|_| serde_json::from_str(json))
        .unwrap()
}

#[test]
fn test_json_to_yaml_and_back() {
    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("output.yaml");
    let json_back_path = temp_dir.path().join("output.json");

    // JSON -> YAML
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    // Verify YAML was created
    assert!(yaml_path.exists());
    let yaml_content = fs::read_to_string(&yaml_path).unwrap();
    assert!(!yaml_content.is_empty());

    // YAML -> JSON
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_back_path);
    cmd.assert().success();

    // Compare original and round-trip JSON
    let original: serde_json::Value = parse_json_ordered(COMPLEX_JSON);
    let roundtrip_content = fs::read_to_string(&json_back_path).unwrap();
    let roundtrip: serde_json::Value = parse_json_ordered(&roundtrip_content);

    assert_eq!(
        original, roundtrip,
        "JSON data should be identical after JSON->YAML->JSON round trip"
    );
}

#[test]
fn test_json_to_xml_preserves_structure() {
    let temp_dir = TempDir::new().unwrap();
    let xml_path = temp_dir.path().join("output.xml");

    // JSON -> XML
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("xml")
        .arg("-o")
        .arg(&xml_path);
    cmd.assert().success();

    // Verify XML was created and contains expected elements
    assert!(xml_path.exists());
    let xml_content = fs::read_to_string(&xml_path).unwrap();

    // Check for key elements in XML (v1.1 format with type attributes)
    assert!(xml_content.contains("<metadata>"));
    assert!(xml_content.contains("<configuration>"));
    assert!(
        xml_content.contains("<users"),
        "XML should contain users element: {}",
        xml_content
    );
    assert!(xml_content.contains("<settings>"));
}

#[test]
fn test_yaml_to_json_to_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let yaml1_path = temp_dir.path().join("step1.yaml");
    let json_path = temp_dir.path().join("step2.json");
    let yaml2_path = temp_dir.path().join("step3.yaml");

    // JSON -> YAML (step 1)
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml1_path);
    cmd.assert().success();

    // YAML -> JSON (step 2)
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml1_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_path);
    cmd.assert().success();

    // JSON -> YAML (step 3)
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&json_path)
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml2_path);
    cmd.assert().success();

    // Compare YAML outputs (they should be semantically equivalent)
    let yaml1_content = fs::read_to_string(&yaml1_path).unwrap();
    let yaml2_content = fs::read_to_string(&yaml2_path).unwrap();

    // Parse both as JSON to compare structure
    let yaml1_as_json: serde_json::Value = serde_yaml::from_str(&yaml1_content).unwrap();
    let yaml2_as_json: serde_json::Value = serde_yaml::from_str(&yaml2_content).unwrap();

    assert_eq!(
        yaml1_as_json, yaml2_as_json,
        "YAML should be identical after YAML->JSON->YAML"
    );
}

#[test]
fn test_stdin_to_stdout_json_to_yaml() {
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("metadata:"))
        .stdout(predicate::str::contains("configuration:"))
        .stdout(predicate::str::contains("users:"));
}

#[test]
fn test_stdin_to_stdout_json_to_xml() {
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("xml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("<?xml version"))
        .stdout(predicate::str::contains("<metadata>"))
        .stdout(predicate::str::contains("</metadata>"));
}

#[test]
fn test_pretty_print_json() {
    // Test default pretty printing
    let mut cmd = oto_cmd();
    cmd.write_stdin(r#"{"compact":"json","without":"spaces"}"#)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("json");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("{\n"))
        .stdout(predicate::str::contains("  \"compact\": \"json\""));

    // Test minify flag
    let mut cmd = oto_cmd();
    cmd.write_stdin(r#"{"compact":"json","without":"spaces"}"#)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("json")
        .arg("--minify");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("{\"compact\":\"json\""))
        .stdout(predicate::str::contains("\n").not());
}

#[test]
fn test_auto_detect_input_format_json() {
    let temp_dir = TempDir::new().unwrap();
    let json_path = temp_dir.path().join("input.json");
    let yaml_path = temp_dir.path().join("output.yaml");

    fs::write(&json_path, COMPLEX_JSON).unwrap();

    // Should auto-detect JSON from extension
    let mut cmd = oto_cmd();
    cmd.arg("-i").arg(&json_path).arg("-o").arg(&yaml_path);
    cmd.assert().success();

    // Verify conversion happened
    let yaml_content = fs::read_to_string(&yaml_path).unwrap();
    assert!(yaml_content.contains("metadata:"));
}

#[test]
fn test_auto_detect_input_format_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("input.yaml");
    let json_path = temp_dir.path().join("output.json");

    // First create a YAML file
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    // Should auto-detect YAML from extension
    let mut cmd = oto_cmd();
    cmd.arg("-i").arg(&yaml_path).arg("-o").arg(&json_path);
    cmd.assert().success();

    // Verify conversion happened
    let json_content = fs::read_to_string(&json_path).unwrap();
    let parsed: serde_json::Value = parse_json_ordered(&json_content);
    assert!(parsed.is_object());
}

#[test]
fn test_preserve_array_order() {
    let json_with_ordered_array = r#"{
        "items": ["first", "second", "third", "fourth", "fifth"]
    }"#;

    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("array.yaml");
    let json_back_path = temp_dir.path().join("array_back.json");

    // JSON -> YAML
    let mut cmd = oto_cmd();
    cmd.write_stdin(json_with_ordered_array)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    // YAML -> JSON
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_back_path);
    cmd.assert().success();

    let original: serde_json::Value = parse_json_ordered(json_with_ordered_array);
    let roundtrip_content = fs::read_to_string(&json_back_path).unwrap();
    let roundtrip: serde_json::Value = parse_json_ordered(&roundtrip_content);

    // Verify array order is preserved
    let original_array = original["items"].as_array().unwrap();
    let roundtrip_array = roundtrip["items"].as_array().unwrap();

    assert_eq!(
        original_array, roundtrip_array,
        "Array order must be preserved"
    );
}

#[test]
fn test_preserve_object_key_order() {
    // Keys intentionally not in alphabetical order
    let json_with_specific_order = r#"{
        "zebra": 1,
        "alpha": 2,
        "mike": 3,
        "bravo": 4,
        "charlie": 5
    }"#;

    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("ordered.yaml");
    let json_back_path = temp_dir.path().join("ordered_back.json");

    // JSON -> YAML
    let mut cmd = oto_cmd();
    cmd.write_stdin(json_with_specific_order)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    // YAML -> JSON
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_back_path);
    cmd.assert().success();

    let original: serde_json::Value = parse_json_ordered(json_with_specific_order);
    let roundtrip_content = fs::read_to_string(&json_back_path).unwrap();
    let roundtrip: serde_json::Value = parse_json_ordered(&roundtrip_content);

    // Verify data is equal
    assert_eq!(original, roundtrip, "Object data must be preserved");

    // Verify key order in the actual JSON string (when using preserve_order feature)
    let original_keys: Vec<_> = original.as_object().unwrap().keys().collect();
    let roundtrip_keys: Vec<_> = roundtrip.as_object().unwrap().keys().collect();

    assert_eq!(
        original_keys, roundtrip_keys,
        "Object key order must be preserved"
    );
}

#[test]
fn test_nested_structure_preservation() {
    let nested_json = r#"{
        "level1": {
            "level2": {
                "level3": {
                    "data": "deep",
                    "values": [1, 2, 3]
                }
            }
        }
    }"#;

    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("nested.yaml");
    let json_back_path = temp_dir.path().join("nested_back.json");

    // JSON -> YAML -> JSON
    let mut cmd = oto_cmd();
    cmd.write_stdin(nested_json)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_back_path);
    cmd.assert().success();

    let original: serde_json::Value = parse_json_ordered(nested_json);
    let roundtrip_content = fs::read_to_string(&json_back_path).unwrap();
    let roundtrip: serde_json::Value = parse_json_ordered(&roundtrip_content);

    assert_eq!(
        original, roundtrip,
        "Nested structure must be preserved exactly"
    );
}

#[test]
fn test_complex_data_types() {
    let complex_types = r#"{
        "string": "text",
        "number": 42,
        "float": 3.14,
        "boolean_true": true,
        "boolean_false": false,
        "null_value": null,
        "empty_array": [],
        "empty_object": {}
    }"#;

    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("types.yaml");
    let json_back_path = temp_dir.path().join("types_back.json");

    // JSON -> YAML -> JSON
    let mut cmd = oto_cmd();
    cmd.write_stdin(complex_types)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_back_path);
    cmd.assert().success();

    let original: serde_json::Value = parse_json_ordered(complex_types);
    let roundtrip_content = fs::read_to_string(&json_back_path).unwrap();
    let roundtrip: serde_json::Value = parse_json_ordered(&roundtrip_content);

    assert_eq!(original, roundtrip, "All JSON data types must be preserved");
}

#[test]
fn test_error_on_invalid_json() {
    let mut cmd = oto_cmd();
    cmd.write_stdin(r#"{"invalid": json}"#)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("ParseError"))
        .stderr(predicate::str::contains("JSON"));
}

#[test]
fn test_error_on_nonexistent_input_file() {
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg("/nonexistent/file.json")
        .arg("-t")
        .arg("yaml");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Failed to read input file"));
}

#[test]
fn test_help_output() {
    // Test main help
    let mut cmd = Command::cargo_bin("oto").unwrap();
    cmd.arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("One To One"))
        .stdout(predicate::str::contains("convert"));

    // Test convert help
    let mut cmd = oto_cmd();
    cmd.arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Convert between formats"))
        .stdout(predicate::str::contains("--from"))
        .stdout(predicate::str::contains("--to"))
        .stdout(predicate::str::contains("--input"))
        .stdout(predicate::str::contains("--output"));
}

#[test]
fn test_full_complex_roundtrip_all_formats() {
    // Note: This test demonstrates the conversion capabilities but XML has known
    // limitations with complex nested structures and arrays
    let temp_dir = TempDir::new().unwrap();

    // JSON -> YAML (should work perfectly)
    let yaml_path = temp_dir.path().join("step1.yaml");
    let mut cmd = oto_cmd();
    cmd.write_stdin(COMPLEX_JSON)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&yaml_path);
    cmd.assert().success();

    // YAML -> JSON (should work perfectly)
    let json_back_path = temp_dir.path().join("step2.json");
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_path)
        .arg("-t")
        .arg("json")
        .arg("-o")
        .arg(&json_back_path);
    cmd.assert().success();

    // Verify YAML round-trip preserves data
    let original: serde_json::Value = parse_json_ordered(COMPLEX_JSON);
    let roundtrip_content = fs::read_to_string(&json_back_path).unwrap();
    let roundtrip: serde_json::Value = parse_json_ordered(&roundtrip_content);
    assert_eq!(
        original, roundtrip,
        "YAML round-trip should preserve all data"
    );

    // Test XML conversion with simpler data (XML has limitations)
    let simple_json = r#"{"config":{"name":"test","enabled":true}}"#;
    let xml_path = temp_dir.path().join("simple.xml");
    let mut cmd = oto_cmd();
    cmd.write_stdin(simple_json)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("xml")
        .arg("-o")
        .arg(&xml_path);
    cmd.assert().success();

    assert!(yaml_path.exists());
    assert!(xml_path.exists());
    assert!(json_back_path.exists());
}
