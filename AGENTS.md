# AGENTS - Project Development Guidelines

## Overview

`oto` (One To One) is a CLI tool for converting between YAML, JSON, and XML formats while preserving order.

## Coding Standards

### Architecture
- Single binary CLI application
- Modular functions for parsing, conversion, and output
- Use `anyhow` for error handling with context
- Leverage `serde` ecosystem for serialization

### Code Organization
```
src/
  main.rs          - CLI entry point, argument parsing, orchestration
  [future modules] - Parsers, converters, formatters (as complexity grows)
```

### Dependencies
- **Required features**: `serde_json` must use `preserve_order` for key ordering
- Minimize dependencies; prefer standard, well-maintained crates
- Document any feature flags in `Cargo.toml` with inline comments

## Testing Standards

### Unit Tests
**Purpose**: Validate logical expectations of modular functions and components

**Location**: Co-located with source in `#[cfg(test)]` modules or `src/` directory

**Coverage**:
- Individual function behavior
- Edge cases (empty inputs, nulls, special characters)
- Data type handling
- Error conditions

**Example**:
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_determine_format_from_extension() { ... }
    
    #[test]
    fn test_parse_empty_json() { ... }
}
```

### Acceptance Tests
**Purpose**: Validate feature requirements with clear test expectations

**Location**: `tests/` directory (integration tests)

**Coverage**:
- End-to-end feature workflows
- Round-trip conversions
- Order preservation guarantees
- I/O operations (stdin/stdout, files)
- CLI argument handling
- Error scenarios

**Requirements**:
- Each test must have a clear, descriptive name
- Include comments explaining what requirement is being validated
- Use test fixtures for complex data
- Document known limitations

**Example**:
```rust
#[test]
fn test_preserve_object_key_order() {
    // Validates requirement: Keys must maintain insertion order
    // through JSON -> YAML -> JSON conversions
    ...
}
```

### Test Execution
```bash
# Unit tests (if added in future)
cargo test --lib

# Acceptance tests
cargo test --test acceptance_tests

# Shell acceptance tests
./tests/run_acceptance_tests.sh

# All tests
cargo test
```

## Documentation Structure

### Core Documentation Files

**README.md**
- Project description and features
- Installation instructions (`cargo build --release`)
- Usage examples with all major use cases
- Test execution commands
- Known limitations

**doc/EXAMPLES.md**
- Practical usage examples
- Common workflows
- Real-world scenarios

### Requirements Documentation (`.req` files)

**Purpose**: Capture feature requirements and specifications

**Format**: Markdown files with `.req` extension

**Location**: `doc/req/`

**Content**:
- Feature descriptions
- Acceptance criteria
- Implementation constraints
- Success metrics

**Example**: `order-preservation.req`
```markdown
# Order Preservation Requirement

## Description
All conversions must preserve the original order of object keys and array elements.

## Acceptance Criteria
- Object keys appear in insertion order, not alphabetical
- Array elements maintain positional order
- Order preserved through round-trip conversions

## Implementation
- Use serde_json with `preserve_order` feature
- Validate with acceptance tests
```

### LLM Notes (`.llm` files)

**Purpose**: AI-generated summaries, analysis, and completion notes

**Format**: Markdown files with `.llm` extension

**Location**: `doc/llm/`

**Content**:
- Implementation summaries
- Test result summaries
- Design decisions and rationale
- Progress notes

**Examples**:
- `TEST_SUMMARY.llm` - Test suite results and coverage analysis
- `DESIGN_DECISIONS.llm` - Architecture choices and tradeoffs
- `COMPLETION_NOTES.llm` - Session summaries and next steps

**Note**: These files are for context and should not replace proper documentation

## Code Quality

### Linting
- Run `cargo clippy` before commits
- Address all warnings
- Use `#[allow(...)]` sparingly with justification

### Error Messages
- Provide actionable error messages
- Include context: what failed, why, and how to fix
- Use `anyhow::Context` trait: `.context("Failed to...")`

### Comments
- Document why, not what (code should be self-explanatory)
- Add comments for complex algorithms or non-obvious decisions
- Keep comments up-to-date with code changes

## Git Workflow

### Commit Messages
- Use conventional commits: `feat:`, `fix:`, `test:`, `docs:`, `refactor:`
- Be descriptive: "feat: add order preservation for JSON keys"
- Reference requirements when applicable

### Files to Ignore
- Build artifacts: `target/`
- Test outputs: `tests/output/`
- Temporary files: `*.tmp`, `test.*`
- Lock files: `Cargo.lock` (for libraries; include for binaries)

## README Requirements

Every README.md must include:

1. **Project Description**: What it does, why it exists
2. **Installation**: 
   ```bash
   cargo build --release
   cargo install --path .
   ```
3. **Usage**: Basic command syntax and common examples
4. **Testing**:
   ```bash
   cargo test
   ./tests/run_acceptance_tests.sh
   ```
5. **Features**: Key capabilities
6. **Limitations**: Known constraints or issues

## When Adding Features

1. Create `.req` file if it's a substantial feature
2. Write acceptance tests first (TDD approach)
3. Implement feature with unit tests for complex logic
4. Update README with usage examples
5. Document in doc/EXAMPLES.md if workflow is complex
6. Add LLM completion notes for context

## File Organization

```
oto/
├── README.md              - Main documentation
├── AGENTS.md              - This file (project guidelines)
├── Taskfile.yml           - Task runner for common commands
├── Cargo.toml             - Dependencies and metadata
├── src/
│   ├── lib.rs            - Library interface
│   ├── main.rs           - CLI entry point
│   ├── cli/              - CLI subcommands
│   ├── formats/          - Format handlers (JSON, YAML, XML)
│   ├── comments/         - Comment preservation system
│   ├── warnings/         - Warning system
│   ├── converter.rs      - Core conversion logic
│   ├── error.rs          - Error types
│   └── wasm.rs           - WebAssembly bindings (feature-gated)
├── tests/
│   ├── README.md         - Test documentation
│   ├── acceptance_tests.rs
│   ├── run_acceptance_tests.sh
│   └── fixtures/         - Test data
├── app/
│   ├── npm/              - npm package (WASM)
│   │   ├── package.json  - npm package configuration
│   │   ├── README.md     - npm package documentation
│   │   ├── example.js    - Node.js usage example
│   │   └── dist/         - Build output (gitignored)
│   │       ├── bundler/  - For Webpack/Vite/Parcel
│   │       ├── web/      - For browsers
│   │       └── node/     - For Node.js
│   └── web/              - Web app (Vite + Preact)
│       ├── package.json  - Web app dependencies
│       ├── README.md     - Web app documentation
│       ├── index.html    - Entry HTML
│       ├── vite.config.ts
│       ├── src/
│       │   ├── main.tsx  - App entry point
│       │   ├── app.tsx   - Main component
│       │   └── *.css     - Styles
│       └── dist/         - Production build (gitignored)
├── cmd/
│   ├── ci-build-all.sh   - Cross-platform build script (Unix)
│   ├── ci-build-all.ps1  - Cross-platform build script (Windows)
│   └── build-wasm.sh     - WASM build helper
├── doc/
│   ├── BUILD.md          - Build instructions
│   ├── EXAMPLES.md       - Usage examples
│   ├── WASM.md           - WebAssembly documentation
│   ├── WASM_SETUP.md     - WASM development setup
│   ├── req/              - Requirement specifications
│   └── llm/              - LLM-generated notes
├── .github/
│   └── workflows/        - CI/CD workflows
└── .gitignore
```

## Maintenance

- Keep dependencies updated: `cargo update`
- Run full test suite before releases
- Update documentation when behavior changes
- Archive outdated `.llm` files; keep them for historical context
- Review and update `.req` files as requirements evolve

## Quick Reference

### Task Commands (Preferred)

OTO uses [go-task](https://taskfile.dev) for consistent build and development workflows. See [doc/TASKS.md](doc/TASKS.md) for complete reference.

```bash
# Setup & Installation
task setup                         # Complete development setup
task install                       # Install all dependencies

# Build
task build:release                 # Build CLI (optimized)
task build:all                     # Build CLI + WASM + Web App
task npm:build                     # Build WASM for all targets
task web:build                     # Build web app

# Development
task dev                           # Start web app dev server
task dev:cli                       # Watch and rebuild CLI
task dev:wasm                      # Watch and rebuild WASM

# Testing
task test                          # Run Rust tests
task test:all                      # Run all tests (Rust + Shell + Web)
task check                         # Run format + lint + test

# Quality
task format                        # Format Rust code
task lint                          # Lint with clippy
task clean                         # Clean all build artifacts

# Utility
task --list                        # List all available tasks
task info                          # Show project information
task version                       # Show version info
```

### Direct Cargo Commands

```bash
# Build
cargo build                        # Debug build
cargo build --release              # Release build

# Test
cargo test                         # All tests
cargo test --lib                   # Unit tests only

# Quality
cargo fmt                          # Format code
cargo clippy                       # Lint code

# Run
./target/release/oto convert -i input.json -o output.yaml
```

### Manual App Commands

```bash
# NPM Package
cd app/npm
npm install
npm run build                      # All targets
npm run build:bundler              # Bundler only
npm run build:web                  # Browser only
npm run build:node                 # Node.js only

# Web App
cd app/web
npm install
npm run dev                        # Dev server (localhost:5173)
npm run build                      # Production build
npm run preview                    # Preview build
```

