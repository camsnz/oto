# oto - One To One

A versatile CLI tool and library for converting between YAML, JSON, and XML formats with order preservation and comment support.

**Version 2.0** features:
- 🎨 **JSON5 support** - JSON with comments, trailing commas, and unquoted keys
- 💬 **Comment preservation** - Maintains comments across format conversions
- 🏗️ **Library interface** - Use OTO as a Rust library in your projects
- 🎯 **Modular architecture** - Clean, maintainable codebase with subcommands
- 🌍 **Cross-platform** - Prebuilt binaries for Linux, Windows, and macOS
- 🌐 **WebAssembly** - Run in browsers and Node.js via npm

## Installation

### Prebuilt Binaries

Download the latest release for your platform from the [releases page](https://github.com/camsnz/oto/releases):

- **Linux x86_64**: `oto-*-x86_64-unknown-linux-gnu.tar.gz`
- **Windows x86_64**: `oto-*-x86_64-pc-windows-msvc.zip`
- **macOS Apple Silicon**: `oto-*-aarch64-apple-darwin.tar.gz`
- **macOS Intel**: `oto-*-x86_64-apple-darwin.tar.gz`

### From Source

```bash
# Install from crates.io (once published)
cargo install oto

# Or install from local source
cargo install --path .
```

### WebAssembly (npm)

```bash
# Install from npm (once published)
npm install oto-wasm

# Or build from source
cd app/npm
npm run build         # Builds all targets (bundler, web, node)
```

See [app/npm/README.md](app/npm/README.md) for npm package details and [doc/WASM.md](doc/WASM.md) for usage examples.

### Web App

Try OTO in your browser with our interactive web app:

```bash
# Build WASM package first
cd app/npm && npm run build && cd ../web

# Install dependencies and run dev server
npm install
npm run dev

# Or use Task from project root
task web:dev
```

Visit `http://localhost:5173` to use the app. See [app/web/README.md](app/web/README.md) for details.

## Quick Start

OTO uses [go-task](https://taskfile.dev) for consistent build workflows. See [doc/TASKS.md](doc/TASKS.md) for complete task reference.

### Setup

```bash
# First-time setup (installs Rust, tools, dependencies)
task setup

# Or just install dependencies
task install
```

### Build

```bash
# Build CLI (release mode, optimized)
task build:release

# Build everything (CLI + WASM + Web App)
task build:all

# Or use cargo directly
cargo build --release

# Cross-compile for all platforms (requires 'cross')
./cmd/ci-build-all.sh
```

Binary location: `target/release/oto` (or `target/debug/oto`)

For detailed build instructions including cross-compilation, see [doc/BUILD.md](doc/BUILD.md).

### Test

```bash
# Run all Rust tests
task test

# Run all tests (Rust + Shell + Web)
task test:all

# Or use cargo directly
cargo test

# Shell-based acceptance tests
task test:shell
# Or: ./tests/run_acceptance_tests.sh
```

### Run

```bash
# Using task
task run:release CLI_ARGS="convert -i input.json -o output.yaml"

# Using cargo
cargo run --release -- convert -i input.json -o output.yaml

# Or build and run directly
task build:release
./target/release/oto convert -i input.json -o output.yaml

# Install system-wide
cargo install --path .
oto convert -i config.yaml -o config.json

# Get help
oto --help
oto convert --help
```

## Usage

```bash
oto <COMMAND> [OPTIONS]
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

## Unsupported Features and Warnings

`oto` focuses on features that have one-to-one mappings with JSON. When converting to JSON from YAML or XML, unsupported features are gracefully ignored and warnings are reported to stderr.

### YAML Features Not Supported

**Features that cause warnings:**
- **Anchors & Aliases** (`&anchor`, `*alias`) - Values are expanded inline
- **Merge Keys** (`<<:`) - Properties are expanded into the object
- **Type Tags** (`!!str`, `!!int`, `!!binary`) - Converted to nearest JSON type

**Features that cause parse errors:**
- **Complex Keys** (non-string keys) - `serde_yaml` cannot parse these
- **Multiple Documents** (`---` separators) - Only single document YAML is supported

Example:
```bash
$ oto -i config.yaml -t json 2>&1 1>/dev/null
Warning (line 6) [&defaults]: YAML anchor - JSON does not support anchors; this reference will be expanded inline
Warning (line 14) [*defaults]: YAML alias - JSON does not support aliases; this will be expanded inline
Warning (line 14) [<<:]: YAML merge key - JSON does not support merge keys; properties will be expanded

3 warning(s) generated. Unsupported features have been ignored.
```

### XML Features Not Supported

**Features that cause warnings:**
- **Attributes** (except `type`, `t`) - Non-type attributes are ignored; only data in element content is preserved
- **CDATA Sections** - Treated as regular text content
- **Processing Instructions** (`<?instruction?>`) - Ignored
- **Namespaces** - Namespace prefixes are preserved in element names
- **Entity References** (except standard XML entities) - Expanded if defined
- **DOCTYPE Declarations** - Ignored

Example:
```bash
$ oto -i data.xml -t json 2>&1 1>/dev/null
Warning (line 5) [person]: XML attributes on '<person' - JSON does not support attributes; only 'type' and 't' attributes are preserved, others will be ignored
Warning (line 16) [xmlns]: XML namespace declaration - JSON does not support namespaces; namespace prefixes will be preserved in element names

2 warning(s) generated. Unsupported features have been ignored.
```

### No Warnings

- **JSON → JSON**: All features supported
- **YAML → YAML**: All YAML features preserved in YAML output
- **XML → XML**: All XML features preserved in XML output
- **JSON → YAML**: All JSON features map cleanly to YAML
- **JSON → XML**: All JSON features map to our XML format with type attributes

### Stable Behavior

Despite warnings, conversion always succeeds when possible:
- The tool processes all data it can understand
- Unsupported metadata (attributes, tags, etc.) is dropped
- The core data structure is preserved
- Warnings provide transparency about what was ignored

### OTO-XML-List Format

When converting JSON/YAML arrays to XML, `oto` uses a special format for clarity:

**Type Elements:**
- `<n>` → number
- `<s>` → string
- `<b>` → boolean
- `<u>` → null (undefined)
- `<o>` → object
- `<l>` → nested list

**Example:**
```json
{"data": [1, "two", true, null]}
```

Becomes:
```xml
<data type="list">
  <n>1</n>
  <s>two</s>
  <b>true</b>
  <u>null</u>
</data>
```

### Standard XML Arrays

When reading XML files, `oto` detects arrays from repeated element names:

**Example XML:**
```xml
<users>
  <user>Alice</user>
  <user>Bob</user>
  <user>Charlie</user>
</users>
```

Becomes JSON:
```json
{
  "users": {
    "user": ["Alice", "Bob", "Charlie"]
  }
}
```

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

### Core Features
- **Order Preservation**: Keys and array elements maintain their original order
- **Format Auto-detection**: Intelligently detects input/output formats from file extensions or content
- **Pretty Printing**: Format JSON output with proper indentation
- **Flexible I/O**: Supports stdin/stdout and file operations
- **Error Handling**: Clear, contextual error messages

### New in v1.1

#### JSON5 Support 🎨
Parse JSON with modern conveniences:
```json
{
  // Single-line comments
  name: "Alice",  // Unquoted keys
  features: ["auth", "logging",],  // Trailing commas
  /* Multi-line
     comments */
}
```

#### XML Type Attributes 🏷️
Explicit type information prevents ambiguity:
```xml
<root>
  <name type="str">Alice</name>
  <age type="num">30</age>
  <active type="bool">true</active>
</root>
```

#### XML Array Mapping 📋
**Homogeneous arrays**:
```xml
<numbers list="true" type="num">
  <i>1</i>
  <i>2</i>
  <i>3</i>
</numbers>
```

**Heterogeneous arrays** (with type shorthand):
```xml
<mixed type="list">
  <i t="n">1</i>
  <i t="s">two</i>
  <i t="b">true</i>
</mixed>
```

