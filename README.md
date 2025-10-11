# oto - One To One

A CLI tool for converting between YAML, JSON, and XML formats with one-to-one mappings.

## Quick Start

### Build

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

Binary location: `target/release/oto` (or `target/debug/oto`)

### Test

```bash
# Run all tests
cargo test

# Acceptance tests only
cargo test --test acceptance_tests

# Shell-based acceptance tests
./tests/run_acceptance_tests.sh
```

### Run

```bash
# Basic conversion
echo '{"name": "Alice"}' | ./target/release/oto -t yaml

# File conversion
./target/release/oto -i input.json -o output.yaml

# Install system-wide, then use directly
cargo install --path .
oto -i config.yaml -o config.json
```

## Usage

```bash
oto [OPTIONS]
```

### Options

- `-f, --from <FORMAT>` - Input format (yaml, json, xml). Auto-detects if not specified.
- `-t, --to <FORMAT>` - Output format (yaml, json, xml). Uses output file extension or defaults to json.
- `-i, --input <FILE>` - Input file. Reads from stdin if not specified.
- `-o, --output <FILE>` - Output file. Writes to stdout if not specified.
- `-p, --pretty` - Pretty print output (for JSON and XML).
- `-h, --help` - Print help information.

### Examples

#### Convert JSON to YAML (stdin to stdout)
```bash
echo '{"name": "John", "age": 30}' | oto -f json -t yaml
```

#### Convert YAML file to JSON file
```bash
oto -i config.yaml -o config.json
```

#### Convert XML to JSON (with auto-detection)
```bash
oto -i data.xml -o data.json
```

#### Convert JSON to XML with pretty printing
```bash
cat data.json | oto -t xml -p > data.xml
```

#### Chain conversions
```bash
# YAML -> JSON -> XML
cat config.yaml | oto -f yaml -t json | oto -f json -t xml
```

## Format Detection

- **Input format**: Auto-detected from file extension or content if not specified
  - `.json` files → JSON
  - `.yaml`, `.yml` files → YAML
  - `.xml` files → XML
  - Content starting with `{` or `[` → JSON
  - Content starting with `<` → XML
  - Default → YAML

- **Output format**: Determined from file extension or defaults to JSON
  - `.json` files → JSON
  - `.yaml`, `.yml` files → YAML
  - `.xml` files → XML
  - Default → JSON

## Limitations

This tool only supports YAML, JSON, and XML features that have one-to-one mappings with JSON. This means:

- **YAML**: Custom tags, anchors, and aliases may not be preserved
- **XML**: 
  - Text content is represented with `$value` keys when parsed from XML
  - Attributes are not fully supported in the current implementation
  - Arrays in JSON may not round-trip perfectly through XML
  - Mixed content (text and elements) is not fully supported
  - When converting to XML, objects with a single key use that key as the root element
  - When converting to XML, other structures are wrapped in a `<root>` element
- **JSON**: All features are supported as it's the intermediate format

### XML Handling Notes

Due to the structural differences between JSON/YAML and XML:
- JSON/YAML → XML: Works best with simple object structures
- XML → JSON/YAML: Text nodes become `{"$value": "text"}` objects
- Arrays are challenging to represent in XML and may not round-trip perfectly

## Examples with Files

Create test files:

```bash
# JSON example
echo '{"users": [{"name": "Alice", "age": 25}, {"name": "Bob", "age": 30}]}' > test.json

# Convert JSON to YAML
oto -i test.json -o test.yaml

# Convert YAML to XML
oto -i test.yaml -o test.xml

# Convert XML back to JSON with pretty printing
oto -i test.xml -o test_output.json -p
```

## Testing

The project includes a comprehensive test suite with 29 tests covering:
- Round-trip conversions (JSON ↔ YAML ↔ XML)
- Order preservation (keys and arrays)
- Complex nested structures
- All JSON data types
- Error handling
- I/O operations (stdin/stdout, files)

### Run Tests

```bash
# Rust integration tests (16 tests)
cargo test --test acceptance_tests

# Shell acceptance tests (13 tests)
./tests/run_acceptance_tests.sh

# Run all tests
cargo test && ./tests/run_acceptance_tests.sh
```

See [tests/README.md](tests/README.md) for detailed test documentation.

## Features

- **Order Preservation**: Keys and array elements maintain their original order
- **Format Auto-detection**: Intelligently detects input/output formats from file extensions or content
- **Pretty Printing**: Format JSON output with proper indentation
- **Flexible I/O**: Supports stdin/stdout and file operations
- **Error Handling**: Clear, contextual error messages

