# OTO Quick Start Guide

Get up and running with OTO in 5 minutes!

## Prerequisites Check

```bash
# Check if you have the required tools
rustc --version   # Should show Rust version
node --version    # Should show Node.js v18+
wasm-pack --version  # Should show wasm-pack version

# If any are missing, see installation below
```

## Installation

### 1. Rust (via rustup - REQUIRED for WASM)

```bash
# If you have Homebrew Rust, remove it first
brew uninstall rust

# Install rustup (official Rust installer)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Restart terminal, then add WASM target
rustup target add wasm32-unknown-unknown

# Install wasm-pack
cargo install wasm-pack
```

### 2. Node.js

Download from https://nodejs.org/ or use your package manager:

```bash
# macOS (Homebrew)
brew install node

# Linux (apt)
sudo apt install nodejs npm

# Or use nvm (recommended)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
nvm install --lts
```

## Three Ways to Use OTO

### 🎯 1. CLI Tool (fastest)

```bash
# Build release binary
cargo build --release

# Use it
./target/release/oto convert -i input.json -o output.yaml

# Or install system-wide
cargo install --path .
oto convert -i config.json -o config.yaml
```

### 🌐 2. Web App (easiest to try)

```bash
# Automated setup
cd app && ./setup.sh

# Start web app
cd web && npm run dev

# Visit http://localhost:5173
```

Or manually:

```bash
# Build WASM
cd app/npm
npm install
npm run build

# Start web app
cd ../web
npm install
npm run dev
```

### 📦 3. npm Package (for JavaScript/TypeScript projects)

**Node.js:**
```javascript
const { oto_convert_simple } = require('oto-wasm/node');

const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
console.log(yaml);
```

**Browser (ES modules):**
```javascript
import init, { oto_convert_simple } from 'oto-wasm/web';

await init();
const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
```

**Bundler (Webpack/Vite/Parcel):**
```javascript
import { oto_convert_simple } from 'oto-wasm';

const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
```

## Using Task Runner (Recommended)

```bash
# Install Task (if not already installed)
# macOS: brew install go-task/tap/go-task
# Or download from https://taskfile.dev

# See all commands
task --list

# Common tasks
task build:release    # Build CLI binary
task test             # Run tests
task npm:build        # Build WASM package
task web:dev          # Start web app
task app:build        # Build everything
```

## Common Commands

### CLI Usage

```bash
# Basic conversion
oto convert -f json -t yaml -i input.json -o output.yaml

# Stdin to stdout
echo '{"name": "Alice"}' | oto convert -f json -t yaml

# Minify output
oto convert -i input.json -o output.json --minify

# Exclude comments
oto convert -i input.json -o output.yaml --no-comments

# Get help
oto --help
oto convert --help
```

### Development

```bash
# Build and test
cargo build                # Debug build
cargo build --release      # Release build
cargo test                 # Run all tests
cargo clippy              # Lint
cargo fmt                 # Format code

# WASM development
cd app/npm && npm run build           # Build WASM
cd app/web && npm run dev             # Start web app
task app:build                        # Build everything
```

## Directory Structure

```
oto/
├── src/               - Rust source code
├── tests/             - Test files and fixtures
├── app/               - Distribution apps
│   ├── npm/          - npm package (WASM)
│   └── web/          - Interactive web app
├── cmd/               - Build scripts
├── doc/               - Documentation
└── target/            - Build outputs
```

## Troubleshooting

### "wasm32-unknown-unknown target not found"

You're using Homebrew Rust instead of rustup. See installation above.

### "command not found: oto"

Either use `./target/release/oto` or install system-wide:
```bash
cargo install --path .
```

### Web app fails to load WASM

Ensure WASM is built first:
```bash
cd app/npm && npm run build
```

### Import errors in web app

Link the npm package locally:
```bash
cd app/npm && npm link
cd ../web && npm link oto-wasm
npm run dev
```

## Validate Your Setup

After installation, run the health check to ensure everything is working:

```bash
# Full project health check
task health

# Web app only
task web:health

# Or manually test
cargo test                    # Rust tests
cd app/web && npm run build  # Web app build
```

**What it checks:**
- ✅ TypeScript types are valid
- ✅ Production build succeeds
- ✅ All tests pass
- ✅ Code formatting and linting

## Documentation

- **Main README**: [README.md](README.md)
- **Build Guide**: [doc/BUILD.md](doc/BUILD.md)
- **Examples**: [doc/EXAMPLES.md](doc/EXAMPLES.md)
- **WASM Guide**: [doc/WASM.md](doc/WASM.md)
- **Apps Overview**: [app/README.md](app/README.md)
- **Project Guidelines**: [AGENTS.md](AGENTS.md)

## Examples

### CLI Examples

```bash
# JSON to YAML
echo '{"name": "Alice", "age": 30}' | oto convert -f json -t yaml

# YAML to JSON
oto convert -i config.yaml -o config.json

# JSON to XML
oto convert -i data.json -o data.xml

# Minified JSON
oto convert -i input.json -o output.json --minify
```

### JavaScript Examples

See:
- [app/npm/example.js](app/npm/example.js) - Node.js usage
- [app/web/src/app.tsx](app/web/src/app.tsx) - Browser integration
- [doc/WASM.md](doc/WASM.md) - Complete examples

## Support

- **Issues**: https://github.com/camsnz/oto/issues
- **Discussions**: https://github.com/camsnz/oto/discussions

## Next Steps

1. ✅ Build CLI: `cargo build --release`
2. ✅ Try web app: `cd app && ./setup.sh`
3. ✅ Run tests: `cargo test`
4. ✅ Read docs: `doc/EXAMPLES.md`

Ready to convert! 🚀

