#!/bin/bash
#
# Quick setup script for OTO apps
# Installs dependencies for npm package and web app

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "🚀 Setting up OTO apps..."
echo

# Check for Node.js
if ! command -v node &> /dev/null; then
    echo "❌ Node.js is required but not installed."
    echo "   Install Node.js from: https://nodejs.org/"
    exit 1
fi

echo "✓ Node.js found: $(node --version)"
echo

# Check for Rust and wasm-pack
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust is required but not installed."
    echo "   Install Rust from: https://rustup.rs/"
    exit 1
fi

echo "✓ Rust found: $(rustc --version)"

if ! command -v wasm-pack &> /dev/null; then
    echo "⚠️  wasm-pack not found. Installing..."
    cargo install wasm-pack
fi

echo "✓ wasm-pack found: $(wasm-pack --version)"
echo

# Check for wasm32 target
if ! rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo "⚠️  wasm32-unknown-unknown target not found. Adding..."
    rustup target add wasm32-unknown-unknown
fi

echo "✓ wasm32 target installed"
echo

# Install npm package dependencies
echo "📦 Installing npm package dependencies..."
cd npm
npm install
cd ..
echo "✓ npm package ready"
echo

# Install web app dependencies
echo "🌐 Installing web app dependencies..."
cd web
npm install
cd ..
echo "✓ Web app ready"
echo

# Build WASM package
echo "🔨 Building WASM package..."
cd npm
npm run build
cd ..
echo "✓ WASM package built"
echo

# Link WASM package for local development
echo "🔗 Linking WASM package..."
cd npm
npm link
cd ../web
npm link oto-wasm
cd ..
echo "✓ Packages linked"
echo

echo "✅ Setup complete!"
echo
echo "Next steps:"
echo "  1. Start web app:    cd app/web && npm run dev"
echo "  2. Or use Task:      task web:dev"
echo "  3. Visit:            http://localhost:5173"
echo
echo "For more info, see:"
echo "  - app/npm/README.md  (npm package)"
echo "  - app/web/README.md  (web app)"
echo "  - doc/WASM.md        (WASM usage)"

