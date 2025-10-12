# OTO Task Reference

Complete guide to using `go-task` for building, testing, and developing OTO.

## Overview

OTO uses [go-task](https://taskfile.dev) for consistent build and development workflows. Tasks are organized into:

- **Root Taskfile** (`Taskfile.yml`) - Main project tasks
- **npm Taskfile** (`app/npm/Taskfile.yml`) - WASM package tasks
- **web Taskfile** (`app/web/Taskfile.yml`) - Web app tasks

## Installation

```bash
# macOS
brew install go-task

# Linux
sh -c "$(curl --location https://taskfile.dev/install.sh)" -- -d

# Or download binary from https://github.com/go-task/task/releases
```

## Quick Reference

### Common Commands

```bash
# List all tasks
task --list
task -l

# Run a task
task build
task test

# Pass arguments
task run CLI_ARGS="convert -i input.json -o output.yaml"

# Get help for a task
task --help

# Run tasks in specific module
task npm:build
task web:dev
```

## Task Categories

### Setup & Installation

| Task | Description |
|------|-------------|
| `task setup` | Complete development environment setup |
| `task setup:rust` | Install Rust toolchain and components |
| `task setup:tools` | Install cargo-watch, wasm-pack, etc. |
| `task install` | Install all dependencies (Rust + npm) |

**Example:**
```bash
# First-time setup (installs everything)
task setup

# Or just install dependencies
task install
```

### Build Tasks

| Task | Description |
|------|-------------|
| `task build` | Build CLI (debug mode) |
| `task build:release` | Build CLI (optimized) |
| `task build:all` | Build CLI + WASM + Web App |
| `task npm:build` | Build WASM (all targets) |
| `task npm:build:bundler` | Build WASM for bundlers |
| `task npm:build:web` | Build WASM for browsers |
| `task npm:build:node` | Build WASM for Node.js |
| `task web:build` | Build web app for production |

**Examples:**
```bash
# Build CLI for release
task build:release

# Build everything
task build:all

# Build only WASM
task npm:build

# Build specific WASM target
task npm:build:bundler
```

### Development Tasks

| Task | Description |
|------|-------------|
| `task dev` | Start web app dev server |
| `task dev:cli` | Watch and rebuild CLI |
| `task dev:wasm` | Watch and rebuild WASM |
| `task npm:dev` | Watch mode for WASM |
| `task web:dev` | Web app dev server |
| `task web:preview` | Preview production build |

**Examples:**
```bash
# Start web app (must build WASM first)
task npm:build
task web:dev
# Visit http://localhost:5173

# Watch CLI changes
task dev:cli

# Watch WASM changes
task dev:wasm
```

### Test Tasks

| Task | Description |
|------|-------------|
| `task test` | Run all Rust tests |
| `task test:unit` | Run unit tests only |
| `task test:integration` | Run integration tests |
| `task test:acceptance` | Run acceptance tests |
| `task test:shell` | Run shell-based tests |
| `task test:all` | Run all tests (Rust + Shell + Web) |
| `task npm:test` | Run npm package tests |
| `task web:test` | Run web app tests |

**Examples:**
```bash
# Run all Rust tests
task test

# Run specific test suite
task test:acceptance

# Run everything including shell tests
task test:all
```

### Quality Tasks

| Task | Description |
|------|-------------|
| `task lint` | Lint Rust code with clippy |
| `task lint:fix` | Auto-fix linting issues |
| `task format` | Format Rust code |
| `task format:check` | Check formatting |
| `task check` | Run format + lint + test |
| `task health` | **Comprehensive health check (Rust + Web)** |
| `task web:lint` | Lint TypeScript |
| `task web:format` | Format web app code |
| `task web:health` | Web app health check (types + build + test) |

**Examples:**
```bash
# Full project health check (recommended before commits)
task health

# Web app only
task web:health

# Check code quality
task check

# Auto-format code
task format

# Lint and fix
task lint:fix
```

### Clean Tasks

| Task | Description |
|------|-------------|
| `task clean` | Clean all build artifacts |
| `task clean:deps` | Clean dependencies (re-download required) |
| `task npm:clean` | Clean WASM builds |
| `task web:clean` | Clean web app builds |

**Examples:**
```bash
# Clean build artifacts
task clean

# Full clean (includes dependencies)
task clean:deps
```

### Run Tasks

| Task | Description |
|------|-------------|
| `task run` | Run CLI (debug mode) |
| `task run:release` | Run CLI (release mode) |
| `task run:example` | Run example conversion |

**Examples:**
```bash
# Run with arguments
task run CLI_ARGS="convert -i input.json -o output.yaml"

# Quick example
task run:example
```

### Release Tasks

| Task | Description |
|------|-------------|
| `task release:check` | Verify ready for release |
| `task release:tag` | Create git release tag |
| `task npm:publish` | Publish npm package |
| `task npm:publish:dry-run` | Test npm publish |
| `task npm:version:patch` | Bump patch version |
| `task npm:version:minor` | Bump minor version |
| `task npm:version:major` | Bump major version |

**Examples:**
```bash
# Check release readiness
task release:check

# Create release tag
task release:tag VERSION=v1.0.0

# Publish npm package
task npm:publish
```

### Utility Tasks

| Task | Description |
|------|-------------|
| `task version` | Show version information |
| `task info` | Show project information |
| `task docs` | Generate and open docs |
| `task update` | Update all dependencies |
| `task audit` | Security audit |

**Examples:**
```bash
# Show versions
task version

# Project info
task info

# Update dependencies
task update
```

## Workflow Examples

### First-Time Setup

```bash
# Complete setup
task setup

# Or step-by-step
task setup:rust
task setup:tools
task install
```

### Daily Development

```bash
# Build WASM once
task npm:build

# Start web app (Terminal 1)
task web:dev

# Watch Rust changes (Terminal 2)
task dev:cli
```

### Before Committing

```bash
# Run all checks
task check

# If everything passes
git add .
git commit -m "feat: add new feature"
```

### Creating a Release

```bash
# 1. Verify everything works
task release:check

# 2. Update version in Cargo.toml

# 3. Build everything
task build:all

# 4. Create git tag
task release:tag VERSION=v1.2.3

# 5. Push
git push origin main
git push origin v1.2.3

# 6. Publish npm package (optional)
task npm:publish
```

### Debugging Build Issues

```bash
# Clean everything
task clean

# Reinstall dependencies
task install

# Try building again
task build:all
```

## Task Includes

The root Taskfile includes sub-taskfiles for each app:

```yaml
includes:
  npm:
    taskfile: ./app/npm/Taskfile.yml
    dir: ./app/npm
  web:
    taskfile: ./app/web/Taskfile.yml
    dir: ./app/web
```

This allows:
- **Namespaced tasks**: `task npm:build`, `task web:dev`
- **Consistent patterns**: Each module has `build`, `dev`, `test`, `clean`
- **Modular organization**: Tasks defined close to their code

## Running Tasks in Subdirectories

```bash
# From project root (preferred)
task npm:build
task web:dev

# Or change directory
cd app/npm
task build

cd app/web
task dev
```

## Task Arguments

Some tasks accept arguments:

```bash
# Run CLI with arguments
task run CLI_ARGS="convert --help"

# Create release tag
task release:tag VERSION=v1.0.0
```

## Parallel Execution

Run multiple tasks in parallel:

```bash
# Not directly supported, but you can use terminal multiplexers
# Terminal 1:
task dev:wasm

# Terminal 2:
task web:dev
```

## Custom Tasks

To add your own tasks, edit the appropriate Taskfile:

- **Root tasks**: `Taskfile.yml`
- **npm tasks**: `app/npm/Taskfile.yml`
- **web tasks**: `app/web/Taskfile.yml`

Example:
```yaml
tasks:
  my-custom-task:
    desc: "My custom task"
    cmds:
      - echo "Hello from custom task"
      - cargo build
```

## Environment Variables

Tasks respect standard environment variables:

```bash
# Set Rust flags
RUSTFLAGS="-C target-cpu=native" task build:release

# Set Node environment
NODE_ENV=production task web:build
```

## Troubleshooting

### "task: command not found"

Install go-task: `brew install go-task` or see [taskfile.dev](https://taskfile.dev)

### "failed to fetch"

Your shell might not have internet access. Check network and try again.

### "wasm-pack: command not found"

Install wasm-pack: `task setup:tools` or `cargo install wasm-pack`

### Tasks hang or fail

- Clean builds: `task clean`
- Check dependencies: `task install`
- Verify setup: `task version`

## Documentation

- **Taskfile.dev**: https://taskfile.dev
- **Examples**: https://github.com/go-task/task/tree/main/docs
- **Schema**: https://taskfile.dev/api/

## Advantages of go-task

1. **Fast**: Implemented in Go, starts instantly
2. **Cross-platform**: Works on macOS, Linux, Windows
3. **Simple**: YAML syntax, no complex DSL
4. **Powerful**: Dependencies, includes, variables
5. **Discoverable**: `task --list` shows all tasks
6. **Portable**: Single binary, no runtime required

## Migration from npm scripts

If you prefer npm scripts for web/npm tasks, they still work:

```bash
# These are equivalent:
task npm:build        ≡  cd app/npm && npm run build
task web:dev          ≡  cd app/web && npm run dev

# But task provides:
# - Unified interface across Rust and npm
# - Better dependency management
# - Cross-module task calling
# - Consistent naming
```

## Summary

```bash
# Quick Start
task setup           # First-time setup
task build:all       # Build everything
task dev             # Start development
task test:all        # Run all tests
task clean           # Clean builds

# Common Workflows
task npm:build && task web:dev    # Develop web app
task dev:cli                       # Develop CLI
task check                         # Pre-commit checks
task release:check                 # Pre-release checks

# Get Help
task --list          # List all tasks
task info            # Project info
```

See [Taskfile.yml](../Taskfile.yml), [app/npm/Taskfile.yml](../app/npm/Taskfile.yml), and [app/web/Taskfile.yml](../app/web/Taskfile.yml) for complete task definitions.

