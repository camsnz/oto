# OTO Applications

This directory contains different distribution formats of the OTO converter tool.

## Directory Structure

```
app/
├── npm/          - npm package (WebAssembly)
│   ├── dist/     - Build outputs (gitignored)
│   ├── package.json
│   ├── example.js
│   └── README.md
├── web/          - Interactive web application
│   ├── src/      - Preact + TypeScript source
│   ├── dist/     - Production build (gitignored)
│   ├── package.json
│   └── README.md
└── setup.sh      - Quick setup script
```

## Future Distribution Formats

As OTO grows, additional distribution formats will be added here:

- **brew/** - Homebrew formula for macOS/Linux
- **go/** - Go library bindings (CGO)
- **java/** - Java library bindings (JNI)
- **python/** - Python bindings (PyO3)
- **ruby/** - Ruby gem
- **docker/** - Docker image

## Quick Start

### Option 1: Automated Setup

```bash
# From this directory
./setup.sh
```

This will:
1. Check prerequisites (Node.js, Rust, wasm-pack)
2. Install dependencies for all apps
3. Build WASM package
4. Set up web app

### Option 2: Manual Setup

```bash
# Install dependencies
cd npm && npm install
cd ../web && npm install

# Build WASM package
cd ../npm && npm run build

# Link packages for local development
npm link
cd ../web && npm link oto-wasm

# Start web app
npm run dev
```

### Option 3: Use Task (from project root)

```bash
task install        # Install dependencies
task link           # Build WASM + link packages
task web:dev        # Start web app
```

## Building Individual Apps

### NPM Package

```bash
cd npm
npm run build           # All targets
npm run build:bundler   # Webpack/Vite/Parcel only
npm run build:web       # Browser ES modules only
npm run build:node      # Node.js/CommonJS only
```

See [npm/README.md](npm/README.md) for details.

### Web Application

```bash
cd web
npm run dev      # Development server (http://localhost:5173)
npm run build    # Production build
npm run preview  # Preview production build
```

See [web/README.md](web/README.md) for details.

## Development Workflow

### Working on WASM Package

1. Make changes to Rust code in `src/`
2. Rebuild WASM: `cd app/npm && npm run build`
3. Restart web app if running

### Working on Web App

1. Ensure WASM is built: `cd app/npm && npm run build`
2. Start dev server: `cd app/web && npm run dev`
3. Edit files in `app/web/src/`
4. Changes hot-reload automatically

## Publishing

### NPM Package

```bash
cd npm
npm version patch   # or minor/major
npm publish
```

### Web App

```bash
cd web
npm run build
# Deploy dist/ to hosting service:
# - Netlify: drag dist/ folder
# - Vercel: connect Git repo
# - GitHub Pages: push to gh-pages branch
# - Any static host: upload dist/ contents
```

## Testing

Run tests from project root:

```bash
cargo test              # All Rust tests
cargo test --features wasm   # Include WASM tests
```

## Prerequisites

### Required

- **Rust** (via rustup): https://rustup.rs/
- **Node.js** (v18+): https://nodejs.org/
- **wasm-pack**: `cargo install wasm-pack`

### For rustup Setup

If you have Rust via Homebrew, see [../doc/WASM_SETUP.md](../doc/WASM_SETUP.md) for migration guide.

```bash
# Remove Homebrew Rust
brew uninstall rust

# Install rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install wasm-pack
cargo install wasm-pack
```

## Documentation

- [npm/README.md](npm/README.md) - NPM package API and usage
- [web/README.md](web/README.md) - Web app development guide
- [../doc/WASM.md](../doc/WASM.md) - WebAssembly technical docs
- [../doc/WASM_SETUP.md](../doc/WASM_SETUP.md) - Development setup guide
- [../README.md](../README.md) - Main project documentation

## Support

- **Issues**: https://github.com/camsnz/oto/issues
- **Discussions**: https://github.com/camsnz/oto/discussions
- **Documentation**: https://github.com/camsnz/oto/tree/main/doc

## License

MIT OR Apache-2.0

