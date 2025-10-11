# WebAssembly Setup Guide

## Issue: Homebrew Rust Installation

If you installed Rust via Homebrew (`brew install rust`), you'll encounter this error when trying to build WASM:

```
Error: wasm32-unknown-unknown target not found in sysroot: "/opt/homebrew/Cellar/rust/1.90.0"
```

This happens because Homebrew's Rust doesn't include the WASM target.

## Solution: Switch to rustup

`rustup` is the official Rust toolchain manager and is required for WebAssembly development.

### Step 1: Remove Homebrew Rust

```bash
# Uninstall Homebrew's Rust
brew uninstall rust

# Also remove cargo if installed separately
brew uninstall cargo 2>/dev/null || true
```

### Step 2: Install rustup

```bash
# Install rustup (official installer)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow the prompts (choose default installation: option 1)
```

### Step 3: Configure your shell

The installer will add Rust to your PATH. Restart your terminal or run:

```bash
source "$HOME/.cargo/env"
```

### Step 4: Verify installation

```bash
# Check rustc version
rustc --version

# Check cargo version
cargo --version

# Check rustup
rustup --version
```

### Step 5: Add WASM target

```bash
# Add the WebAssembly target
rustup target add wasm32-unknown-unknown
```

### Step 6: Install wasm-pack

```bash
# Install wasm-pack
cargo install wasm-pack
```

### Step 7: Build OTO WASM

```bash
# Navigate to your project
cd /Users/cameronscott/dev/code/camsnz-git/projects/oto

# Build all WASM targets
./cmd/build-wasm.sh all

# Or build specific targets
./cmd/build-wasm.sh bundler  # For webpack/vite/parcel
./cmd/build-wasm.sh web      # For browsers
./cmd/build-wasm.sh node     # For Node.js
```

## Alternative: Keep Homebrew Rust (Not Recommended)

If you want to keep Homebrew's Rust, you'll need to manually compile the WASM target, which is complex and not well-supported. **We strongly recommend using rustup instead.**

## Troubleshooting

### "command not found: rustc" after installation

Restart your terminal or run:
```bash
source "$HOME/.cargo/env"
```

### Multiple Rust installations

If you have both Homebrew and rustup installed:

```bash
# Check which rustc is being used
which rustc

# Should show: /Users/YOUR_USERNAME/.cargo/bin/rustc
# NOT: /opt/homebrew/bin/rustc

# If showing Homebrew path, ensure cargo bin is first in PATH
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

### Build errors after switching

```bash
# Clean previous builds
cargo clean

# Update rust to latest stable
rustup update stable

# Rebuild
./cmd/build-wasm.sh all
```

## Verification

After setup, verify everything works:

```bash
# 1. Check Rust installation
rustc --version
# Should show: rustc 1.XX.X (HASH YYYY-MM-DD)

# 2. Check WASM target is installed
rustup target list | grep wasm32-unknown-unknown
# Should show: wasm32-unknown-unknown (installed)

# 3. Check wasm-pack
wasm-pack --version
# Should show: wasm-pack X.X.X

# 4. Build OTO WASM
cd /Users/cameronscott/dev/code/camsnz-git/projects/oto
./cmd/build-wasm.sh bundler

# 5. Verify output
ls -lh pkg/
# Should show: oto_wasm.js, oto_wasm_bg.wasm, etc.
```

## Quick Start After Setup

```bash
# Build all WASM targets
./cmd/build-wasm.sh all

# Test in browser
# Open examples/wasm/browser.html in a web browser
# (Use a local server for proper MIME types)
python3 -m http.server 8000
# Then open: http://localhost:8000/examples/wasm/browser.html

# Test in Node.js
cd pkg-node
npm link
cd ..
node examples/wasm/nodejs-example.js
```

## Why rustup?

1. **Official Tool**: Recommended by Rust project
2. **Multi-target**: Easy to add WASM, iOS, Android targets
3. **Version Management**: Switch between stable/beta/nightly
4. **Toolchain Components**: Add clippy, rustfmt, rust-src
5. **wasm-pack Support**: Designed to work with rustup
6. **Cross-compilation**: Better support for multiple targets

## Additional Resources

- [rustup.rs](https://rustup.rs/) - Official rustup website
- [wasm-pack Documentation](https://rustwasm.github.io/wasm-pack/)
- [Rust WASM Book](https://rustwasm.github.io/book/)

