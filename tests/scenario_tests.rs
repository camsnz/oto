use assert_cmd::Command;
use std::fs;

/// Helper to run oto conversion
fn convert(input: &str, from_format: &str, to_format: &str) -> String {
    let mut cmd = { let mut cmd = Command::cargo_bin("oto").unwrap(); cmd.arg("convert"); cmd };
    cmd.write_stdin(input)
        .arg("-f")
        .arg(from_format)
        .arg("-t")
        .arg(to_format);
    
    let output = cmd.assert().success();
    String::from_utf8(output.get_output().stdout.clone()).unwrap()
}

/// Helper to normalize whitespace for comparison
fn normalize(s: &str) -> String {
    s.lines()
        .map(|line| line.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Test helper for scenario-based tests
fn test_scenario(
    scenario: &str,
    input_format: &str,
    output_format: &str,
) {
    let base_path = "tests/fixtures/scenarios";
    
    // Read input file
    let input_file = format!("{}/{}.{}", base_path, scenario, input_format);
    let input = fs::read_to_string(&input_file)
        .unwrap_or_else(|_| panic!("Failed to read input file: {}", input_file));
    
    // Read expected output file
    let output_suffix = match (input_format, output_format) {
        ("json", "json") => "j2j",
        ("json", "yaml") => "j2y",
        ("json", "xml") => "j2x",
        ("yaml", "json") => "y2j",
        ("yaml", "yaml") => "y2y",
        ("yaml", "xml") => "y2x",
        ("xml", "json") => "x2j",
        ("xml", "yaml") => "x2y",
        ("xml", "xml") => "x2x",
        _ => panic!("Unknown format combination: {} -> {}", input_format, output_format),
    };
    let expected_file = format!("{}/{}_{}.{}", base_path, scenario, output_suffix, output_format);
    let expected = fs::read_to_string(&expected_file)
        .unwrap_or_else(|_| panic!("Failed to read expected file: {}", expected_file));
    
    // Convert
    let actual = convert(&input, input_format, output_format);
    
    // Compare (normalized to handle minor whitespace differences)
    let actual_normalized = normalize(&actual);
    let expected_normalized = normalize(&expected);
    
    assert_eq!(
        actual_normalized,
        expected_normalized,
        "\n\nScenario: {} ({} -> {})\nInput file: {}\nExpected file: {}\n\n",
        scenario,
        input_format,
        output_format,
        input_file,
        expected_file
    );
}

// ============================================================================
// Scenario 01: Before Key Comments
// ============================================================================

#[test]
fn test_s01_json_to_json() {
    test_scenario("s01-before-key", "json", "json");
}

#[test]
fn test_s01_json_to_yaml() {
    test_scenario("s01-before-key", "json", "yaml");
}

#[test]
fn test_s01_json_to_xml() {
    test_scenario("s01-before-key", "json", "xml");
}

#[test]
fn test_s01_yaml_to_json() {
    test_scenario("s01-before-key", "yaml", "json");
}

#[test]
fn test_s01_yaml_to_yaml() {
    test_scenario("s01-before-key", "yaml", "yaml");
}

#[test]
fn test_s01_yaml_to_xml() {
    test_scenario("s01-before-key", "yaml", "xml");
}

#[test]
fn test_s01_xml_to_json() {
    test_scenario("s01-before-key", "xml", "json");
}

#[test]
fn test_s01_xml_to_yaml() {
    test_scenario("s01-before-key", "xml", "yaml");
}

#[test]
fn test_s01_xml_to_xml() {
    test_scenario("s01-before-key", "xml", "xml");
}

// ============================================================================
// Scenario 02: Multi-Line Comment
// ============================================================================

#[test]
fn test_s02_json_to_json() {
    test_scenario("s02-multiline", "json", "json");
}

#[test]
fn test_s02_json_to_yaml() {
    test_scenario("s02-multiline", "json", "yaml");
}

#[test]
fn test_s02_json_to_xml() {
    test_scenario("s02-multiline", "json", "xml");
}

#[test]
fn test_s02_yaml_to_json() {
    test_scenario("s02-multiline", "yaml", "json");
}

#[test]
fn test_s02_yaml_to_yaml() {
    test_scenario("s02-multiline", "yaml", "yaml");
}

#[test]
fn test_s02_yaml_to_xml() {
    test_scenario("s02-multiline", "yaml", "xml");
}

#[test]
fn test_s02_xml_to_json() {
    test_scenario("s02-multiline", "xml", "json");
}

#[test]
fn test_s02_xml_to_yaml() {
    test_scenario("s02-multiline", "xml", "yaml");
}

#[test]
fn test_s02_xml_to_xml() {
    test_scenario("s02-multiline", "xml", "xml");
}

// ============================================================================
// Scenario 05: Comment Inside Object (First Line)
// ============================================================================

#[test]
fn test_s05_json_to_json() {
    test_scenario("s05-inside-object", "json", "json");
}

#[test]
fn test_s05_json_to_yaml() {
    test_scenario("s05-inside-object", "json", "yaml");
}

#[test]
fn test_s05_json_to_xml() {
    test_scenario("s05-inside-object", "json", "xml");
}

#[test]
fn test_s05_yaml_to_json() {
    test_scenario("s05-inside-object", "yaml", "json");
}

#[test]
fn test_s05_yaml_to_yaml() {
    test_scenario("s05-inside-object", "yaml", "yaml");
}

#[test]
fn test_s05_yaml_to_xml() {
    test_scenario("s05-inside-object", "yaml", "xml");
}

#[test]
fn test_s05_xml_to_json() {
    test_scenario("s05-inside-object", "xml", "json");
}

#[test]
fn test_s05_xml_to_yaml() {
    test_scenario("s05-inside-object", "xml", "yaml");
}

#[test]
fn test_s05_xml_to_xml() {
    test_scenario("s05-inside-object", "xml", "xml");
}

// ============================================================================
// Scenario 08: Multiple Comments on Same Element
// ============================================================================

#[test]
fn test_s08_json_to_json() {
    test_scenario("s08-multiple-comments", "json", "json");
}

#[test]
fn test_s08_json_to_yaml() {
    test_scenario("s08-multiple-comments", "json", "yaml");
}

#[test]
fn test_s08_json_to_xml() {
    test_scenario("s08-multiple-comments", "json", "xml");
}

#[test]
fn test_s08_yaml_to_json() {
    test_scenario("s08-multiple-comments", "yaml", "json");
}

#[test]
fn test_s08_yaml_to_yaml() {
    test_scenario("s08-multiple-comments", "yaml", "yaml");
}

#[test]
fn test_s08_yaml_to_xml() {
    test_scenario("s08-multiple-comments", "yaml", "xml");
}

#[test]
fn test_s08_xml_to_json() {
    test_scenario("s08-multiple-comments", "xml", "json");
}

#[test]
fn test_s08_xml_to_yaml() {
    test_scenario("s08-multiple-comments", "xml", "yaml");
}

#[test]
fn test_s08_xml_to_xml() {
    test_scenario("s08-multiple-comments", "xml", "xml");
}

// ============================================================================
// Helper: List all scenario files for debugging
// ============================================================================

#[test]
fn test_list_scenario_files() {
    let base_path = "tests/fixtures/scenarios";
    let paths = fs::read_dir(base_path).unwrap();
    
    let mut files: Vec<String> = paths
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                e.path()
                    .file_name()
                    .and_then(|n| n.to_str().map(String::from))
            })
        })
        .collect();
    
    files.sort();
    
    println!("\nScenario files found:");
    for file in &files {
        println!("  {}", file);
    }
    
    // Verify s01 files exist
    let expected_s01_files = vec![
        "s01-before-key.json",
        "s01-before-key.yaml",
        "s01-before-key.xml",
        "s01-before-key_j2j.json",
        "s01-before-key_j2y.yaml",
        "s01-before-key_j2x.xml",
        "s01-before-key_y2j.json",
        "s01-before-key_y2y.yaml",
        "s01-before-key_y2x.xml",
        "s01-before-key_x2j.json",
        "s01-before-key_x2y.yaml",
        "s01-before-key_x2x.xml",
    ];
    
    for expected in expected_s01_files {
        assert!(
            files.contains(&expected.to_string()),
            "Missing fixture file: {}",
            expected
        );
    }
}

