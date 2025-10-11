# oto Examples

## Quick Start

### Basic Conversions (v1.0)

**JSON to YAML:**
```bash
echo '{"name": "Alice", "age": 30}' | oto -t yaml
```
Output:
```yaml
age: 30
name: Alice
```

**YAML to JSON:**
```bash
echo 'name: Bob
age: 25' | oto -t json -p
```
Output:
```json
{
  "age": 25,
  "name": "Bob"
}
```

**JSON to XML:**
```bash
echo '{"person": {"name": "Charlie", "age": 35}}' | oto -t xml
```
Output:
```xml
<?xml version="1.0" encoding="UTF-8"?><person><age>35</age><name>Charlie</name></person>
```

### File Operations

**Convert file with auto-detection:**
```bash
oto -i config.yaml -o config.json
```

**Convert with explicit formats:**
```bash
oto -f yaml -t xml -i input.yml -o output.xml
```

**Read from file, write to stdout:**
```bash
oto -i data.json -t yaml
```

**Read from stdin, write to file:**
```bash
cat data.json | oto -o output.yaml
```

### Advanced Examples

**Pretty print JSON:**
```bash
cat compact.json | oto -p
```

**Chain conversions:**
```bash
# YAML → JSON → XML
cat config.yaml | oto -f yaml -t json | oto -f json -t xml
```

**Convert nested structures:**
```bash
echo '{
  "project": {
    "name": "oto",
    "version": "0.1.0",
    "features": ["yaml", "json", "xml"]
  }
}' | oto -t yaml
```
Output:
```yaml
project:
  features:
  - yaml
  - json
  - xml
  name: oto
  version: 0.1.0
```

### Format Auto-Detection

When not specifying `-f` or `-t`, oto will:

1. **Detect input format from:**
   - File extension (`.json`, `.yaml`, `.yml`, `.xml`)
   - Content (starts with `{`/`[` → JSON, `<` → XML, else YAML)

2. **Detect output format from:**
   - File extension
   - Defaults to JSON if not specified

**Example with auto-detection:**
```bash
oto -i config.yaml -o config.xml  # Auto-detects both formats
```

### Real-World Use Cases

**1. Configuration file conversion:**
```bash
# Convert Docker Compose YAML to JSON for processing
oto -i docker-compose.yml -o docker-compose.json -p
```

**2. API response formatting:**
```bash
# Convert API JSON response to YAML for readability
curl https://api.example.com/data | oto -t yaml
```

**3. Data transformation pipeline:**
```bash
# Extract, transform, and convert format
cat data.yaml | jq '.users' | oto -f json -t xml -o users.xml
```

**4. Pretty print:**
```bash
# Format minified JSON
cat minified.json | oto -p > formatted.json
```

## Tips

- Use `-p` flag for human-readable output
- The tool preserves data structure but may not preserve formatting
- XML conversions work best with simple object structures
- Text nodes in XML become `{"$value": "text"}` in JSON
- Arrays may not round-trip perfectly through XML

## New in v1.1

### JSON5 - JSON with Comments

**Parse JSON with comments:**
```bash
echo '{
  // Application configuration
  "app": {
    "name": "MyApp",
    "version": "1.0.0"
  }
}' | oto -t yaml
```

Output:
```yaml
app:
  name: MyApp
  version: 1.0.0
```

**JSON5 features supported:**
- Single-line comments (`//`)
- Multi-line comments (`/* */`)
- Trailing commas
- Unquoted object keys

### XML with Type Attributes

**Generate XML with explicit types:**
```bash
echo '{"name": "Alice", "age": 30, "active": true}' | oto -t xml
```

Output:
```xml
<root>
  <name type="str">Alice</name>
  <age type="num">30</age>
  <active type="bool">true</active>
</root>
```

### XML Array Mapping

**Homogeneous arrays:**
```bash
echo '{"numbers": [1, 2, 3]}' | oto -t xml
```

Output:
```xml
<numbers list="true" type="num">
  <i>1</i>
  <i>2</i>
  <i>3</i>
</numbers>
```

**Mixed-type arrays:**
```bash
echo '{"mixed": [1, "two", true]}' | oto -t xml
```

Output:
```xml
<mixed type="list">
  <i t="n">1</i>
  <i t="s">two</i>
  <i t="b">true</i>
</mixed>
```

## Building and Installing

**Debug build (for development):**
```bash
cargo build
./target/debug/oto --help
```

**Release build (optimized):**
```bash
cargo build --release
./target/release/oto --help
```

**Install system-wide:**
```bash
cargo install --path .
oto --help
```

