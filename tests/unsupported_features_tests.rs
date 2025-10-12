use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

/// Test that YAML anchors generate warnings
#[test]
fn test_yaml_anchors_warning() {
    let yaml = r#"
defaults: &default_person
  role: employee
  
person1:
  <<: *default_person
  name: Alice
"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.yaml");
    fs::write(&input_file, yaml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("YAML anchor"))
        .stderr(predicate::str::contains("YAML alias"))
        .stderr(predicate::str::contains("YAML merge key"))
        .stderr(predicate::str::contains("warning(s) generated"));
}

/// Test that YAML tags generate warnings
#[test]
fn test_yaml_tags_warning() {
    let yaml = r#"
name: !!str Alice
age: !!int 30
data: !!binary SGVsbG8=
"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.yaml");
    fs::write(&input_file, yaml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("YAML tag"))
        .stderr(predicate::str::contains("warning(s) generated"));
}

/// Test that YAML multiple document markers cause parse failure (serde_yaml doesn't support them)
#[test]
fn test_yaml_multi_document_parse_failure() {
    let yaml = r#"
---
document: 1
title: First
...
---
document: 2
title: Second
"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.yaml");
    fs::write(&input_file, yaml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    // Multiple documents cause serde_yaml to fail parsing entirely
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("more than one document"));
}

/// Test that YAML complex keys cause parse failure (serde_yaml doesn't support them)
#[test]
fn test_yaml_complex_keys_parse_failure() {
    let yaml = r#"
? {name: Alice}
: employee_1

? [admin, user]
: permissions
"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.yaml");
    fs::write(&input_file, yaml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    // Complex keys cause serde_yaml to fail parsing entirely
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("ParseError"))
        .stderr(predicate::str::contains("YAML"));
}

/// Test that XML attributes generate warnings
#[test]
fn test_xml_attributes_warning() {
    let xml = r#"<?xml version="1.0"?>
<root>
  <person id="123" role="admin">
    <name>Alice</name>
  </person>
</root>"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.xml");
    fs::write(&input_file, xml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("XML attributes"))
        .stderr(predicate::str::contains("warning(s) generated"));
}

/// Test that XML CDATA generates warnings
#[test]
fn test_xml_cdata_warning() {
    let xml = r#"<?xml version="1.0"?>
<root>
  <script><![CDATA[x < 10 && y > 5]]></script>
</root>"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.xml");
    fs::write(&input_file, xml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("XML CDATA"))
        .stderr(predicate::str::contains("warning(s) generated"));
}

/// Test that XML processing instructions generate warnings
#[test]
fn test_xml_processing_instructions_warning() {
    let xml = r#"<?xml version="1.0"?>
<?xml-stylesheet href="style.xsl"?>
<root>
  <?custom-instruction data="value"?>
  <content>test</content>
</root>"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.xml");
    fs::write(&input_file, xml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("XML processing instruction"))
        .stderr(predicate::str::contains("warning(s) generated"));
}

/// Test that XML namespaces generate warnings
#[test]
fn test_xml_namespaces_warning() {
    let xml = r#"<?xml version="1.0"?>
<root xmlns="http://example.com" xmlns:app="http://example.com/app">
  <app:element>content</app:element>
</root>"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.xml");
    fs::write(&input_file, xml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("XML namespace"))
        .stderr(predicate::str::contains("warning(s) generated"));
}

/// Test that conversion still succeeds despite warnings
#[test]
fn test_conversion_succeeds_with_warnings() {
    let yaml = r#"
defaults: &defaults
  timeout: 30
  
config:
  <<: *defaults
  name: production
"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.yaml");
    let output_file = temp_dir.path().join("output.json");
    fs::write(&input_file, yaml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(&input_file).arg("-o").arg(&output_file);

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("warning(s) generated"));

    // Verify output file was created and contains valid JSON
    let output = fs::read_to_string(&output_file).unwrap();
    let parsed: serde_json::Value = json5::from_str(&output).expect("Output should be valid JSON");

    // Verify data was preserved (structure exists, anchors are expanded by serde_yaml)
    assert!(parsed.get("defaults").is_some());
    assert!(parsed.get("config").is_some());
    assert!(parsed["defaults"].get("timeout").is_some());
}

/// Test that JSON to JSON conversion produces no warnings
#[test]
fn test_json_to_json_no_warnings() {
    let json = r#"{"name": "Alice", "age": 30}"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.json");
    fs::write(&input_file, json).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(input_file).arg("-t").arg("json");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("warning").not());
}

/// Test that YAML to YAML conversion produces no warnings
#[test]
fn test_yaml_to_yaml_no_warnings() {
    let yaml = r#"
defaults: &defaults
  timeout: 30
"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.yaml");
    fs::write(&input_file, yaml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(&input_file).arg("-t").arg("yaml");

    cmd.assert()
        .success()
        .stderr(predicate::str::contains("warning").not());
}
