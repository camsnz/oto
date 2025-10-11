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
echo '{"mixed": [1, "two", true, null]}' | oto -t xml
```

Output (oto-xml-list format):
```xml
<mixed type="list">
  <n>1</n>
  <s>two</s>
  <b>true</b>
  <u>null</u>
</mixed>
```

**Standard XML array detection:**
```bash
cat > catalog.xml << 'EOF'
<?xml version="1.0"?>
<catalog>
  <product>
    <item>Widget</item>
    <item>Gadget</item>
    <item>Gizmo</item>
  </product>
</catalog>
EOF

oto -i catalog.xml -t json
```

Output:
```json
{
  "catalog": {
    "product": {
      "item": [
        "Widget",
        "Gadget",
        "Gizmo"
      ]
    }
  }
}
```

Note: Repeated element names (`<item>`) are automatically detected as arrays.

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

## Unsupported Features and Warnings

### YAML Features Not Supported in JSON

When converting YAML to JSON, some YAML-specific features are not supported and will generate warnings:

**Example with anchors and aliases:**
```bash
$ cat > test.yaml << 'EOF'
defaults: &defaults
  timeout: 30
  retries: 3

production:
  <<: *defaults
  environment: prod
EOF

$ oto -i test.yaml -t json 2>&1
```

Output (stderr):
```
Warning (line 1) [&defaults]: YAML anchor - JSON does not support anchors; this reference will be expanded inline
Warning (line 6) [*defaults]: YAML alias - JSON does not support aliases; this will be expanded inline
Warning (line 6) [<<:]: YAML merge key - JSON does not support merge keys; properties will be expanded

3 warning(s) generated. Unsupported features have been ignored.
```

Output (stdout):
```json
{
  "defaults": {
    "timeout": 30,
    "retries": 3
  },
  "production": {
    "<<": {
      "timeout": 30,
      "retries": 3
    },
    "environment": "prod"
  }
}
```

**Example with type tags:**
```bash
$ cat > types.yaml << 'EOF'
name: !!str Alice
age: !!int 30
EOF

$ oto -i types.yaml -t json 2>&1
```

Output (stderr):
```
Warning (line 1) [!!str]: YAML tag '!!str' - JSON does not support type tags; value will be converted to nearest JSON type
Warning (line 2) [!!int]: YAML tag '!!int' - JSON does not support type tags; value will be converted to nearest JSON type

2 warning(s) generated. Unsupported features have been ignored.
```

### XML Features Not Supported in JSON

When converting XML to JSON, XML-specific features are not supported:

**Example with attributes:**
```bash
$ cat > person.xml << 'EOF'
<?xml version="1.0"?>
<root>
  <person id="123" role="admin" active="true">
    <name>Alice</name>
    <age>30</age>
  </person>
</root>
EOF

$ oto -i person.xml -t json 2>&1 1>/dev/null
```

Output (stderr):
```
Warning (line 3) [person]: XML attributes on '<person' - JSON does not support attributes; only 'type' and 't' attributes are preserved, others will be ignored

1 warning(s) generated. Unsupported features have been ignored.
```

**Example with CDATA and processing instructions:**
```bash
$ cat > code.xml << 'EOF'
<?xml version="1.0"?>
<?xml-stylesheet href="style.xsl"?>
<root>
  <script><![CDATA[if (x < 10) { return true; }]]></script>
</root>
EOF

$ oto -i code.xml -t json 2>&1 1>/dev/null
```

Output (stderr):
```
Warning (line 2) [<?xml-stylesheet?>]: XML processing instruction '<?xml-stylesheet?>' - JSON does not support processing instructions; instruction will be ignored
Warning (line 4) [<![CDATA[]: XML CDATA section - JSON does not support CDATA; content will be treated as regular text

2 warning(s) generated. Unsupported features have been ignored.
```

### No Warnings for Same-Format Conversions

Converting within the same format preserves all features:

```bash
$ oto -i config.yaml -t yaml  # No warnings
$ oto -i data.xml -t xml      # No warnings
$ oto -i data.json -t json    # No warnings
```

### Handling Warnings in Scripts

Warnings are written to stderr, so they don't interfere with piped output:

```bash
# Capture warnings separately
oto -i input.yaml -t json 2> warnings.log > output.json

# Suppress warnings
oto -i input.yaml -t json 2>/dev/null

# Show only warnings (no JSON output)
oto -i input.yaml -t json 2>&1 1>/dev/null
```

### Test Fixtures

The repository includes comprehensive test fixtures for unsupported features:

**YAML fixtures:**
- `tests/fixtures/unsupported/yaml-anchors-aliases.yaml` - Anchors and aliases
- `tests/fixtures/unsupported/yaml-tags.yaml` - Type tags
- `tests/fixtures/unsupported/yaml-merge-keys.yaml` - Merge keys
- `tests/fixtures/unsupported/yaml-complex-keys.yaml` - Complex keys
- `tests/fixtures/unsupported/yaml-comprehensive.yaml` - All YAML features

**XML fixtures:**
- `tests/fixtures/unsupported/xml-attributes.xml` - XML attributes
- `tests/fixtures/unsupported/xml-cdata.xml` - CDATA sections
- `tests/fixtures/unsupported/xml-processing-instructions.xml` - Processing instructions
- `tests/fixtures/unsupported/xml-mixed-content.xml` - Mixed content
- `tests/fixtures/unsupported/xml-namespaces.xml` - Namespaces
- `tests/fixtures/unsupported/xml-comprehensive.xml` - All XML features

You can test with these fixtures to see how `oto` handles various unsupported features.

