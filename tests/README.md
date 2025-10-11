# oto Test Suite

This directory contains comprehensive acceptance tests for the `oto` (One To One) converter tool.

## Test Structure

```
tests/
├── README.md                    # This file
├── acceptance_tests.rs          # Rust integration tests (16 tests)
├── run_acceptance_tests.sh      # Shell-based acceptance tests (13 tests)
├── fixtures/
│   └── complex.json            # Complex test data with various structures
└── output/                     # Generated test outputs (gitignored)
```

## Running Tests

### Rust Integration Tests

```bash
# Run all integration tests
cargo test --test acceptance_tests

# Run with output
cargo test --test acceptance_tests -- --nocapture

# Run specific test
cargo test --test acceptance_tests test_json_to_yaml_and_back
```

### Shell Acceptance Tests

```bash
# Make executable (if needed)
chmod +x tests/run_acceptance_tests.sh

# Run all shell tests
./tests/run_acceptance_tests.sh
```

## Test Coverage

### 1. Format Conversion Tests (acceptance_tests.rs)

**JSON ↔ YAML Conversions:**
- ✅ `test_json_to_yaml_and_back` - Round-trip JSON→YAML→JSON preserves all data
- ✅ `test_yaml_to_json_to_yaml` - Round-trip YAML→JSON→YAML preserves all data
- ✅ `test_stdin_to_stdout_json_to_yaml` - Pipe stdin to stdout

**JSON ↔ XML Conversions:**
- ✅ `test_json_to_xml_preserves_structure` - JSON to XML conversion creates valid structure
- ✅ `test_stdin_to_stdout_json_to_xml` - Pipe stdin to stdout with XML
- ⚠️ XML round-trips have limitations due to XML's structural constraints

### 2. Order Preservation Tests

**Key Order:**
- ✅ `test_preserve_object_key_order` - Object keys maintain insertion order
- ✅ Uses `preserve_order` feature in serde_json
- ✅ Non-alphabetical keys stay in original order

**Array Order:**
- ✅ `test_preserve_array_order` - Array elements maintain position
- ✅ `test_nested_structure_preservation` - Nested arrays and objects preserve structure

### 3. Data Type Tests

**All JSON Types:**
- ✅ `test_complex_data_types` - Handles all JSON types:
  - Strings
  - Numbers (integers and floats)
  - Booleans (true/false)
  - null
  - Empty arrays `[]`
  - Empty objects `{}`
  
### 4. Complex Structure Tests

**Nested Structures:**
- ✅ `test_nested_structure_preservation` - Deep nesting (level1→level2→level3→data)
- ✅ `test_full_complex_roundtrip_all_formats` - Complex fixture with:
  - Nested objects (configuration, settings, database configs)
  - Arrays of objects (users list)
  - Mixed data types
  - Multiple nesting levels

### 5. I/O Operation Tests

**Input Sources:**
- ✅ stdin input
- ✅ File input with `-i` flag
- ✅ Auto-detection from file extension

**Output Destinations:**
- ✅ stdout output
- ✅ File output with `-o` flag
- ✅ Auto-format detection from file extension

**Format Detection:**
- ✅ `test_auto_detect_input_format_json` - Detect JSON from `.json` extension
- ✅ `test_auto_detect_input_format_yaml` - Detect YAML from `.yaml` extension
- ✅ Content-based detection (starts with `{`/`[` → JSON, `<` → XML)

### 6. CLI Features Tests

- ✅ `test_pretty_print_json` - Pretty printing with `-p` flag
- ✅ `test_help_output` - Help text includes all options
- ✅ Explicit format specification with `-f` and `-t`

### 7. Error Handling Tests

- ✅ `test_error_on_invalid_json` - Invalid JSON produces clear error
- ✅ `test_error_on_nonexistent_input_file` - Missing file produces clear error
- ✅ Error messages include context via `anyhow`

## Test Results Summary

### Rust Integration Tests
```
✅ 16/16 tests passed (100%)
```

**Tests:**
1. test_json_to_yaml_and_back
2. test_yaml_to_json_to_yaml
3. test_json_to_xml_preserves_structure
4. test_stdin_to_stdout_json_to_yaml
5. test_stdin_to_stdout_json_to_xml
6. test_pretty_print_json
7. test_auto_detect_input_format_json
8. test_auto_detect_input_format_yaml
9. test_preserve_array_order
10. test_preserve_object_key_order
11. test_nested_structure_preservation
12. test_complex_data_types
13. test_error_on_invalid_json
14. test_error_on_nonexistent_input_file
15. test_help_output
16. test_full_complex_roundtrip_all_formats

### Shell Acceptance Tests
```
✅ 13/13 tests passed (100%)
```

**Tests:**
1. JSON to YAML (stdin)
2. JSON to YAML (file)
3. JSON to XML
4. YAML to JSON
5. Pretty print JSON
6. Auto-detect input format
7. JSON → YAML → JSON roundtrip
8. Key order preservation
9. Array order preservation
10. Invalid JSON error
11. Nonexistent file error
12. Complex nested structures
13. Data type preservation

## Known Limitations

### XML Conversions

**Arrays of Arrays:**
- Nested arrays like `[[1,2],[3,4]]` produce invalid XML tags
- Example: `<>34</>` (empty tag name)
- **Workaround:** Use simpler structures for XML, or stick to JSON/YAML

**Text Nodes:**
- XML text content becomes `{"$value": "text"}` in JSON
- May not round-trip perfectly

**Attributes:**
- XML attributes have limited support
- Best for element-only XML

**Recommendation:** For data with complex nested arrays, use JSON ↔ YAML conversions. Use XML only for simple hierarchical data.

## Test Fixtures

### complex.json

A comprehensive test file including:
- **metadata**: Simple key-value pairs
- **configuration**: Nested objects (server, database with primary/replica)
- **users**: Array of user objects with mixed types
- **settings**: Nested configuration with boolean flags
- **data**: Various data types:
  - Arrays of numbers
  - Arrays of strings
  - Mixed-type arrays
  - Nested arrays (which challenge XML)

## Order Preservation Implementation

The `preserve_order` feature ensures:
1. **serde_json** uses `IndexMap` instead of `HashMap`
2. Insertion order is maintained through conversions
3. Keys appear in the same order as input
4. Array element order is always preserved

## Running All Tests

```bash
# Build first
cargo build --release

# Run Rust integration tests
cargo test --test acceptance_tests

# Run shell acceptance tests  
./tests/run_acceptance_tests.sh

# Or run all tests
cargo test && ./tests/run_acceptance_tests.sh
```

## Test Data Validation

Tests use multiple validation strategies:
1. **Structural comparison** - Parse and compare JSON/YAML structures
2. **String comparison** - Verify exact output for specific formats
3. **Content validation** - Check for expected keys, values, and patterns
4. **Error detection** - Verify error messages for invalid inputs

## Continuous Integration

These tests can be integrated into CI/CD pipelines:

```yaml
# Example GitHub Actions
- name: Run Tests
  run: |
    cargo test --test acceptance_tests
    chmod +x tests/run_acceptance_tests.sh
    ./tests/run_acceptance_tests.sh
```

