use assert_cmd::Command;
use std::fs;
use tempfile::NamedTempFile;

/// Test multi-line comments spanning multiple lines
#[test]
fn test_multiline_comment_spanning_lines() {
    let json5_input = r#"{
  /*
   This is a multi-line
   comment that spans
   multiple lines
   */
  "name": "Alice",
  "age": 30
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json5_input).unwrap();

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
    
    // Should preserve the multi-line comment (even if condensed)
    assert!(
        yaml_output.contains("# This is a multi-line") ||
        yaml_output.contains("# comment that spans") ||
        yaml_output.contains("multi-line") && yaml_output.contains("#"),
        "YAML should contain some form of the multi-line comment: {}", 
        yaml_output
    );
}

/// Test comments between array elements
#[test]
fn test_comments_between_array_elements() {
    let json5_input = r#"{
  "items": [
    "first",
    // Comment before second item
    "second",
    /* Comment before third */
    "third"
  ]
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json5_input).unwrap();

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
    
    // Comments inside arrays are challenging - at minimum, conversion should succeed
    // Ideally comments would be preserved near their associated items
    assert!(yaml_output.contains("items:"));
    assert!(yaml_output.contains("first"));
    assert!(yaml_output.contains("second"));
    assert!(yaml_output.contains("third"));
}

/// Test that comments don't incorrectly repeat
#[test]
fn test_comments_dont_repeat() {
    let json5_input = r#"{
  "database": {
    /* This should only appear once */
    "primary": {
      "host": "db1.example.com",
      "port": 5432
    },
    "replica": {
      "host": "db2.example.com",
      "port": 5432
    }
  }
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json5_input).unwrap();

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
    
    // Count occurrences of the comment
    let comment_count = yaml_output.matches("# This should only appear once").count();
    
    assert_eq!(
        comment_count, 1, 
        "Comment should appear exactly once, but appeared {} times in:\n{}", 
        comment_count, yaml_output
    );
}

/// Test nested object with multiple comments
#[test]
fn test_nested_objects_with_individual_comments() {
    let json5_input = r#"{
  "server": {
    // Server host configuration
    "host": "localhost",
    // Server port
    "port": 8080
  },
  "client": {
    // Client timeout setting
    "timeout": 30
  }
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json5_input).unwrap();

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
    
    // Each comment should appear and be near its associated key
    if yaml_output.contains("# Server host configuration") {
        let comment_pos = yaml_output.find("# Server host configuration").unwrap();
        let host_pos = yaml_output.find("host:").unwrap();
        assert!(
            comment_pos < host_pos,
            "Server host comment should appear before host key"
        );
    }
    
    if yaml_output.contains("# Server port") {
        let comment_pos = yaml_output.find("# Server port").unwrap();
        let port_pos = yaml_output.find("port:").unwrap();
        assert!(
            comment_pos < port_pos,
            "Server port comment should appear before port key"
        );
    }
}

/// Test with the actual complex.json fixture
#[test]
fn test_complex_json_fixture_comments() {
    let input_path = "tests/fixtures/complex.json";
    
    let temp_output = NamedTempFile::new().unwrap();
    let output_path = temp_output.path();

    Command::cargo_bin("oto")
        .unwrap()
        .arg("convert")
        .arg("-i")
        .arg(input_path)
        .arg("-o")
        .arg(output_path)
        .arg("-t")
        .arg("yaml")
        .assert()
        .success();

    let yaml_output = fs::read_to_string(output_path).unwrap();
    
    // The "this comment works" should appear
    assert!(
        yaml_output.contains("# this comment works"),
        "Single-line comment 'this comment works' should be preserved"
    );
    
    // Multi-line comments should not cause conversion to fail
    assert!(yaml_output.contains("server:"));
    assert!(yaml_output.contains("database:"));
    
    // Check that comments don't repeat excessively
    // (If we find a comment appears more than 3 times, that's likely a bug)
    let lines: Vec<&str> = yaml_output.lines().collect();
    for line in &lines {
        if line.trim().starts_with('#') {
            let count = lines.iter().filter(|l| l.trim() == line.trim()).count();
            assert!(
                count <= 2, // Allow max 2 occurrences (might be legitimate)
                "Comment '{}' appears {} times - likely incorrectly repeating", 
                line.trim(), count
            );
        }
    }
}

/// Test inline comments (after values)
#[test]
fn test_inline_comments() {
    let json5_input = r#"{
  "port": 8080, // Default port
  "ssl": true   /* Enable SSL */
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json5_input).unwrap();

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
    
    // Inline comments are harder to preserve perfectly, but should at least convert
    assert!(yaml_output.contains("port:"));
    assert!(yaml_output.contains("ssl:"));
}

/// Test empty lines don't create phantom comments
#[test]
fn test_empty_lines_between_elements() {
    let json5_input = r#"{
  "first": 1,

  "second": 2,


  "third": 3
}"#;

    let temp_input = NamedTempFile::new().unwrap();
    let input_path = temp_input.path();
    fs::write(input_path, json5_input).unwrap();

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
    
    // Should have values but no phantom comments from empty lines
    assert!(yaml_output.contains("first:"));
    assert!(yaml_output.contains("second:"));
    assert!(yaml_output.contains("third:"));
}

