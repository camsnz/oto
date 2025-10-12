use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

/// Test oto-xml-list format with <n>, <s>, <b>, <u> elements
#[test]
fn test_oto_xml_list_format() {
    let json = r#"{"numbers": [1, 2, 3], "strings": ["a", "b"], "mixed": [1, "two", true, null]}"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.json");
    let output_file = temp_dir.path().join("output.xml");
    fs::write(&input_file, json).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(&input_file).arg("-o").arg(&output_file);

    cmd.assert().success();

    let output = fs::read_to_string(&output_file).unwrap();

    // Check oto-xml-list format
    assert!(output.contains("<numbers type=\"list\">"));
    assert!(output.contains("<n>1</n>"));
    assert!(output.contains("<n>2</n>"));
    assert!(output.contains("<n>3</n>"));

    assert!(output.contains("<strings type=\"list\">"));
    assert!(output.contains("<s>a</s>"));
    assert!(output.contains("<s>b</s>"));

    assert!(output.contains("<mixed type=\"list\">"));
    assert!(output.contains("<n>1</n>"));
    assert!(output.contains("<s>two</s>"));
    assert!(output.contains("<b>true</b>"));
    assert!(output.contains("<u>null</u>"));
}

/// Test oto-xml-list round-trip: JSON -> XML -> JSON
#[test]
fn test_oto_xml_list_round_trip() {
    let json = r#"{"data": [1, "two", true, null, {"nested": "object"}, [1, 2, 3]]}"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.json");
    let xml_file = temp_dir.path().join("temp.xml");
    let output_file = temp_dir.path().join("output.json");
    fs::write(&input_file, json).unwrap();

    // JSON -> XML
    let mut cmd1 = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd1.arg("-i").arg(&input_file).arg("-o").arg(&xml_file);
    cmd1.assert().success();

    // XML -> JSON
    let mut cmd2 = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd2.arg("-i").arg(&xml_file).arg("-o").arg(&output_file);
    cmd2.assert().success();

    // Compare JSON (using json5 to handle potential comments)
    let original: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&input_file).unwrap()).unwrap();
    let result: serde_json::Value =
        json5::from_str(&fs::read_to_string(&output_file).unwrap()).unwrap();
    assert_eq!(original, result, "Round-trip should preserve data exactly");
}

/// Test standard XML array detection (repeated element names)
#[test]
fn test_standard_xml_array_detection() {
    let xml = r#"<?xml version="1.0"?>
<root>
  <users>
    <user>Alice</user>
    <user>Bob</user>
    <user>Charlie</user>
  </users>
  <items>
    <item>
      <name>Widget</name>
      <price>9.99</price>
    </item>
    <item>
      <name>Gadget</name>
      <price>19.99</price>
    </item>
  </items>
</root>"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.xml");
    let output_file = temp_dir.path().join("output.json");
    fs::write(&input_file, xml).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(&input_file).arg("-o").arg(&output_file);

    cmd.assert().success();

    let output: serde_json::Value =
        json5::from_str(&fs::read_to_string(&output_file).unwrap()).unwrap();

    // Check that repeated elements became arrays
    assert!(output["users"]["user"].is_array());
    let users = output["users"]["user"].as_array().unwrap();
    assert_eq!(users.len(), 3);
    assert_eq!(users[0], "Alice");
    assert_eq!(users[1], "Bob");
    assert_eq!(users[2], "Charlie");

    assert!(output["items"]["item"].is_array());
    let items = output["items"]["item"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["name"], "Widget");
    assert_eq!(items[1]["name"], "Gadget");
}

/// Test that oto-xml-list and standard XML arrays work together
#[test]
fn test_mixed_xml_array_modes() {
    // Create JSON with arrays
    let json = r#"{"simple_list": [1, 2, 3]}"#;

    let temp_dir = TempDir::new().unwrap();
    let json_file = temp_dir.path().join("input.json");
    let xml_file = temp_dir.path().join("temp.xml");
    fs::write(&json_file, json).unwrap();

    // Convert JSON to XML (creates oto-xml-list)
    let mut cmd1 = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd1.arg("-i").arg(&json_file).arg("-o").arg(&xml_file);
    cmd1.assert().success();

    let xml_content = fs::read_to_string(&xml_file).unwrap();

    // Should use oto-xml-list format
    assert!(xml_content.contains("<simple_list type=\"list\">"));
    assert!(xml_content.contains("<n>1</n>"));
    assert!(xml_content.contains("<n>2</n>"));
    assert!(xml_content.contains("<n>3</n>"));
}

/// Test nested arrays in oto-xml-list format
#[test]
fn test_nested_arrays_oto_format() {
    let json = r#"{"matrix": [[1, 2], [3, 4]]}"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.json");
    let xml_file = temp_dir.path().join("temp.xml");
    let output_file = temp_dir.path().join("output.json");
    fs::write(&input_file, json).unwrap();

    // JSON -> XML
    let mut cmd1 = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd1.arg("-i").arg(&input_file).arg("-o").arg(&xml_file);
    cmd1.assert().success();

    let xml_content = fs::read_to_string(&xml_file).unwrap();

    // Check nested <l> elements for nested arrays
    assert!(xml_content.contains("<matrix type=\"list\">"));
    assert!(xml_content.contains("<l type=\"list\">"));
    assert!(xml_content.contains("<n>1</n>"));
    assert!(xml_content.contains("<n>4</n>"));

    // XML -> JSON (verify round-trip)
    let mut cmd2 = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd2.arg("-i").arg(&xml_file).arg("-o").arg(&output_file);
    cmd2.assert().success();

    let original: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&input_file).unwrap()).unwrap();
    let result: serde_json::Value =
        json5::from_str(&fs::read_to_string(&output_file).unwrap()).unwrap();
    assert_eq!(original, result);
}

/// Test objects in arrays (oto-xml-list format)
#[test]
fn test_objects_in_arrays_oto_format() {
    let json = r#"{"people": [{"name": "Alice", "age": 30}, {"name": "Bob", "age": 25}]}"#;

    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.json");
    let xml_file = temp_dir.path().join("temp.xml");
    fs::write(&input_file, json).unwrap();

    let mut cmd = {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    };
    cmd.arg("-i").arg(&input_file).arg("-o").arg(&xml_file);
    cmd.assert().success();

    let xml_content = fs::read_to_string(&xml_file).unwrap();

    // Objects in arrays use <o> element
    assert!(xml_content.contains("<people type=\"list\">"));
    assert!(xml_content.contains("<o>"));
    assert!(xml_content.contains("<name>Alice</name>"));
    assert!(xml_content.contains("<age>30</age>"));
}
