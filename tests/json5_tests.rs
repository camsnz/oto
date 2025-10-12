use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

/// Helper to create a test command with convert subcommand
fn oto_cmd() -> Command {
    let mut cmd = Command::cargo_bin("oto").unwrap();
    cmd.arg("convert");
    cmd
}

#[test]
fn test_json5_single_line_comments() {
    let json5_input = r#"{
        // This is a comment
        "name": "Alice",
        "age": 30
    }"#;

    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("name: Alice"))
        .stdout(predicate::str::contains("age: 30"));
}

#[test]
fn test_json5_multi_line_comments() {
    let json5_input = r#"{
        /* This is a
           multi-line
           comment */
        "name": "Bob",
        "active": true
    }"#;

    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("json");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"name\": \"Bob\""))
        .stdout(predicate::str::contains("\"active\": true"));
}

#[test]
fn test_json5_trailing_commas() {
    let json5_input = r#"{
        "items": [1, 2, 3,],
        "config": {
            "enabled": true,
        },
    }"#;

    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("items:"))
        .stdout(predicate::str::contains("config:"));
}

#[test]
fn test_json5_mixed_comments_and_trailing_commas() {
    let json5_input = r#"{
        // User configuration
        "user": {
            "name": "Charlie",  // Full name
            "age": 35,
        },
        /* Database settings */
        "database": {
            "host": "localhost",
            "port": 5432,  // PostgreSQL default
        },
    }"#;

    let temp_dir = TempDir::new().unwrap();
    let output_path = temp_dir.path().join("output.yaml");

    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml")
        .arg("-o")
        .arg(&output_path);

    cmd.assert().success();

    let output = fs::read_to_string(&output_path).unwrap();
    assert!(output.contains("user:"));
    assert!(output.contains("name: Charlie"));
    assert!(output.contains("database:"));
    assert!(output.contains("host: localhost"));
}

#[test]
fn test_json5_to_xml_preserves_data() {
    let json5_input = r#"{
        // Configuration
        "config": {
            "name": "test",  // Name field
            "enabled": true,
        }
    }"#;

    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("xml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("<config>"))
        .stdout(predicate::str::contains("<name>test</name>")) // String auto-detects
        .stdout(predicate::str::contains(
            "<enabled type=\"bool\">true</enabled>",
        )); // Bool needs type
}

#[test]
fn test_json5_unquoted_keys() {
    // JSON5 allows unquoted keys
    let json5_input = r#"{
        name: "David",
        age: 40,
        active: true
    }"#;

    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("json");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"name\": \"David\""));
}

#[test]
fn test_json5_file_extension_detection() {
    let temp_dir = TempDir::new().unwrap();
    let json5_path = temp_dir.path().join("config.json");
    let yaml_path = temp_dir.path().join("config.yaml");

    let json5_content = r#"{
        // Config file
        "setting": "value"
    }"#;

    fs::write(&json5_path, json5_content).unwrap();

    let mut cmd = oto_cmd();
    cmd.arg("-i").arg(&json5_path).arg("-o").arg(&yaml_path);

    cmd.assert().success();

    let output = fs::read_to_string(&yaml_path).unwrap();
    assert!(output.contains("setting: value"));
}

#[test]
fn test_fallback_to_strict_json() {
    // Standard JSON should still work
    let json_input = r#"{"name": "Eve", "age": 25}"#;

    let mut cmd = oto_cmd();
    cmd.write_stdin(json_input)
        .arg("-f")
        .arg("json")
        .arg("-t")
        .arg("yaml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("name: Eve"));
}

#[test]
fn test_json5_complex_nested_with_comments() {
    let json5_input = r#"{
        // Application metadata
        "app": {
            "name": "MyApp",
            "version": "1.0.0",
            // Features enabled
            "features": ["auth", "logging"],
        },
        /* Server configuration
           Contains host and port */
        "server": {
            "host": "0.0.0.0",
            "port": 8080,
        }
    }"#;

    let temp_dir = TempDir::new().unwrap();
    let yaml_path = temp_dir.path().join("nested.yaml");
    let json_back_path = temp_dir.path().join("nested_back.json");

    // JSON5 -> YAML
    let mut cmd = oto_cmd();
    cmd.write_stdin(json5_input)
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

    let final_json = fs::read_to_string(&json_back_path).unwrap();
    // Use json5 to parse since output includes comments
    let parsed: serde_json::Value = json5::from_str(&final_json).unwrap();

    assert_eq!(parsed["app"]["name"], "MyApp");
    assert_eq!(parsed["server"]["port"], 8080);
}
