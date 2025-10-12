use assert_cmd::Command;
use serde_json::{json, Map, Value};
use std::fs;
use tempfile::TempDir;

/// Helper to create a test command
fn oto_cmd() -> Command {
    {
        let mut cmd = Command::cargo_bin("oto").unwrap();
        cmd.arg("convert");
        cmd
    }
}

/// Generate a complex JSON structure scaled by a factor
/// Factor determines:
/// - Number of top-level objects (factor)
/// - Array sizes (factor * 3)
/// - Depth of nesting (factor)
/// - Number of keys per object (factor * 2)
fn generate_complex_json(factor: usize) -> Value {
    let mut root = Map::new();

    // Generate top-level objects based on factor
    for i in 0..factor {
        let mut obj = Map::new();

        // Add keys scaled by factor
        for j in 0..(factor * 2) {
            obj.insert(
                format!("key_{}_{}", i, j),
                json!(format!("value_{}_{}", i, j)),
            );
        }

        // Add a number field
        obj.insert(format!("number_{}", i), json!(i * 100));

        // Add a boolean field
        obj.insert(format!("enabled_{}", i), json!(i % 2 == 0));

        // Add an array with size based on factor
        let mut array = Vec::new();
        for k in 0..(factor * 3) {
            array.push(json!({
                "id": k,
                "name": format!("item_{}", k),
                "active": k % 2 == 0
            }));
        }
        obj.insert(format!("items_{}", i), json!(array));

        // Add nested objects based on depth (factor)
        let nested = generate_nested_object(factor, 1);
        obj.insert(format!("nested_{}", i), nested);

        root.insert(format!("object_{}", i), Value::Object(obj));
    }

    Value::Object(root)
}

/// Generate nested objects recursively to specified depth
fn generate_nested_object(max_depth: usize, current_depth: usize) -> Value {
    if current_depth >= max_depth {
        return json!({
            "leaf": true,
            "depth": current_depth,
            "value": format!("leaf_at_depth_{}", current_depth)
        });
    }

    let mut obj = Map::new();
    obj.insert("depth".to_string(), json!(current_depth));
    obj.insert(
        "data".to_string(),
        json!(format!("level_{}", current_depth)),
    );

    // Add 2 nested children
    obj.insert(
        "child_a".to_string(),
        generate_nested_object(max_depth, current_depth + 1),
    );
    obj.insert(
        "child_b".to_string(),
        generate_nested_object(max_depth, current_depth + 1),
    );

    Value::Object(obj)
}

/// Test with factor 1 (baseline)
#[test]
fn test_load_factor_1() {
    let factor = 1;
    let json_data = generate_complex_json(factor);
    test_round_trip(&json_data, factor);
}

/// Test with factor 2
#[test]
fn test_load_factor_2() {
    let factor = 2;
    let json_data = generate_complex_json(factor);
    test_round_trip(&json_data, factor);
}

/// Test with factor 3
#[test]
fn test_load_factor_3() {
    let factor = 3;
    let json_data = generate_complex_json(factor);
    test_round_trip(&json_data, factor);
}

/// Test with factor 5
#[test]
fn test_load_factor_5() {
    let factor = 5;
    let json_data = generate_complex_json(factor);
    test_round_trip(&json_data, factor);
}

/// Test with factor 10 (stress test)
#[test]
#[ignore] // Run with --ignored flag for stress testing
fn test_load_factor_10() {
    let factor = 10;
    let json_data = generate_complex_json(factor);
    test_round_trip(&json_data, factor);
}

/// Perform round-trip testing: JSON -> YAML -> JSON and JSON -> XML -> JSON
fn test_round_trip(json_data: &Value, factor: usize) {
    let temp_dir = TempDir::new().unwrap();

    let json_input = temp_dir.path().join(format!("input_f{}.json", factor));
    let yaml_output = temp_dir.path().join(format!("output_f{}.yaml", factor));
    let xml_output = temp_dir.path().join(format!("output_f{}.xml", factor));
    let json_from_yaml = temp_dir.path().join(format!("from_yaml_f{}.json", factor));
    let json_from_xml = temp_dir.path().join(format!("from_xml_f{}.json", factor));

    // Write initial JSON
    let json_str = serde_json::to_string_pretty(json_data).unwrap();
    fs::write(&json_input, &json_str).unwrap();

    println!("Testing with factor {}: {} bytes", factor, json_str.len());

    // Test JSON -> YAML
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&json_input)
        .arg("-o")
        .arg(&yaml_output)
        .arg("-t")
        .arg("yaml");
    cmd.assert().success();

    assert!(yaml_output.exists(), "YAML output should exist");
    let yaml_size = fs::metadata(&yaml_output).unwrap().len();
    println!("  YAML size: {} bytes", yaml_size);

    // Test YAML -> JSON
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&yaml_output)
        .arg("-o")
        .arg(&json_from_yaml)
        .arg("-t")
        .arg("json");
    cmd.assert().success();

    // Verify YAML round-trip
    let original: Value = serde_json::from_str(&json_str).unwrap();
    let from_yaml_str = fs::read_to_string(&json_from_yaml).unwrap();
    let from_yaml: Value = serde_json::from_str(&from_yaml_str).unwrap();
    assert_eq!(
        original, from_yaml,
        "JSON -> YAML -> JSON round-trip failed"
    );
    println!("  ✓ YAML round-trip verified");

    // Test JSON -> XML
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&json_input)
        .arg("-o")
        .arg(&xml_output)
        .arg("-t")
        .arg("xml");
    cmd.assert().success();

    assert!(xml_output.exists(), "XML output should exist");
    let xml_size = fs::metadata(&xml_output).unwrap().len();
    println!("  XML size: {} bytes", xml_size);

    // Test XML -> JSON
    let mut cmd = oto_cmd();
    cmd.arg("-i")
        .arg(&xml_output)
        .arg("-o")
        .arg(&json_from_xml)
        .arg("-t")
        .arg("json");
    cmd.assert().success();

    // Verify XML round-trip
    let from_xml_str = fs::read_to_string(&json_from_xml).unwrap();
    let from_xml: Value = serde_json::from_str(&from_xml_str).unwrap();
    assert_eq!(original, from_xml, "JSON -> XML -> JSON round-trip failed");
    println!("  ✓ XML round-trip verified");

    println!("  ✓ Factor {} complete\n", factor);
}

/// Test to visualize structure complexity by factor
#[test]
fn test_show_complexity_growth() {
    println!("\nComplexity growth by factor:");
    println!(
        "{:<8} {:<12} {:<12} {:<12} {:<12}",
        "Factor", "Objects", "Total Keys", "Array Items", "Max Depth"
    );
    println!("{}", "-".repeat(60));

    for factor in [1, 2, 3, 5, 10] {
        let objects = factor;
        let keys_per_obj = factor * 2 + 3; // +3 for number, enabled, nested
        let total_keys = objects * keys_per_obj;
        let array_items = factor * (factor * 3); // factor objects * (factor*3 items)
        let max_depth = factor;

        println!(
            "{:<8} {:<12} {:<12} {:<12} {:<12}",
            factor, objects, total_keys, array_items, max_depth
        );
    }
    println!();
}

/// Benchmark test to measure performance
#[test]
#[ignore] // Run with --ignored for performance measurements
fn test_performance_benchmark() {
    use std::time::Instant;

    println!("\nPerformance Benchmark:");
    println!(
        "{:<8} {:<15} {:<15} {:<15}",
        "Factor", "JSON->YAML", "YAML->JSON", "Total"
    );
    println!("{}", "-".repeat(60));

    for factor in [1, 2, 3, 5, 10] {
        let json_data = generate_complex_json(factor);
        let temp_dir = TempDir::new().unwrap();

        let json_input = temp_dir.path().join("input.json");
        let yaml_output = temp_dir.path().join("output.yaml");
        let json_output = temp_dir.path().join("output.json");

        let json_str = serde_json::to_string_pretty(&json_data).unwrap();
        fs::write(&json_input, &json_str).unwrap();

        // Time JSON -> YAML
        let start = Instant::now();
        let mut cmd = oto_cmd();
        cmd.arg("-i")
            .arg(&json_input)
            .arg("-o")
            .arg(&yaml_output)
            .arg("-t")
            .arg("yaml");
        cmd.assert().success();
        let json_to_yaml = start.elapsed();

        // Time YAML -> JSON
        let start = Instant::now();
        let mut cmd = oto_cmd();
        cmd.arg("-i")
            .arg(&yaml_output)
            .arg("-o")
            .arg(&json_output)
            .arg("-t")
            .arg("json");
        cmd.assert().success();
        let yaml_to_json = start.elapsed();

        let total = json_to_yaml + yaml_to_json;

        println!(
            "{:<8} {:<15?} {:<15?} {:<15?}",
            factor, json_to_yaml, yaml_to_json, total
        );
    }
    println!();
}
