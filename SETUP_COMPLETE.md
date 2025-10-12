# OTO Setup Complete ✅

## Issues Resolved

### 1. ❌ pnpm "No projects found" → ✅ Use npm
**Solution**: Use npm instead of pnpm (or add pnpm workspace config)

### 2. ❌ wasm-opt bulk memory error → ✅ Disabled wasm-opt
**Solution**: Added `wasm-opt = false` to `Cargo.toml`

## Current Status

✅ **WASM package built successfully**
```
app/npm/dist/
├── bundler/  ✅ (for Webpack/Vite/Parcel)
├── web/      ✅ (for browsers)
└── node/     ✅ (for Node.js)
```

✅ **Packages linked successfully**
```
app/web/node_modules/oto-wasm → ../../npm ✅
```

✅ **Web app ready to run**

## Quick Start

### Start Development

```bash
# From project root
task web:dev

# Or manually
cd app/web
npm run dev
```

**Visit:** http://localhost:5173

### Commands Reference

```bash
# Setup (first time only - already done!)
task setup          # Complete setup + build + link

# Development
task web:dev        # Start web app dev server
task dev:cli        # Watch and rebuild CLI
task dev:wasm       # Watch and rebuild WASM

# Build
task build:release  # Build CLI
task npm:build      # Build WASM
task web:build      # Build web app for production

# Testing
task test           # Run Rust tests
task test:all       # Run all tests

# Utility
task --list         # List all tasks
task version        # Show versions
task clean          # Clean builds
```

## Project Structure

```
oto/
├── src/              # Rust source code
├── app/
│   ├── npm/         # WASM npm package ✅ Built & Linked
│   │   └── dist/    # WASM build outputs
│   └── web/         # Preact web app ✅ Ready
│       └── src/     # Web app source
├── Taskfile.yml     # Main task definitions
└── Cargo.toml       # Rust configuration (wasm-opt disabled)
```

## What's Working

✅ CLI tool builds successfully  
✅ WASM builds for all targets (bundler, web, node)  
✅ npm link connects packages correctly  
✅ Web app can import WASM module  
✅ Task system provides consistent commands  

## Package Management Notes

### Use npm (Not pnpm)

```bash
# ✅ Correct
npm install
npm run dev
task web:dev

# ❌ Don't use (unless you add pnpm-workspace.yaml)
pnpm install
```

### WASM Optimization

Currently disabled for compatibility:
- File size: ~643KB (bundler target)
- Would be ~550KB with wasm-opt enabled
- Trade-off: Easier builds vs. smaller files

To re-enable optimization (if you update wasm-pack):
```toml
# In Cargo.toml
[package.metadata.wasm-pack.profile.release]
wasm-opt = ['-O4', '--enable-bulk-memory']
```

## Next Steps

### 1. Start the Web App

```bash
task web:dev
```

Open http://localhost:5173 and try converting between formats!

### 2. Develop the CLI

```bash
# Watch mode
task dev:cli

# Or build and run
task build:release
./target/release/oto convert -i input.json -o output.yaml
```

### 3. Make Changes

**Rust changes:**
```bash
# Edit src/*.rs files
task npm:build     # Rebuild WASM if needed
```

**Web app changes:**
```bash
# Edit app/web/src/*.tsx files
# Hot reload happens automatically!
```

## Documentation

- **[README.md](README.md)** - Main project documentation
- **[QUICK_START.md](QUICK_START.md)** - 5-minute quick start
- **[doc/TASKS.md](doc/TASKS.md)** - Complete task reference
- **[app/web/README.md](app/web/README.md)** - Web app guide
- **[app/npm/README.md](app/npm/README.md)** - npm package API
- **[BUILD_ISSUES_RESOLVED.md](BUILD_ISSUES_RESOLVED.md)** - Issue details

## Troubleshooting

### "Cannot find module 'oto-wasm'"

```bash
task link
```

### Web app won't start

```bash
cd app/web
rm -rf node_modules package-lock.json
npm install
npm link oto-wasm
npm run dev
```

### WASM build fails

```bash
# Check Rust and wasm-pack
rustc --version
wasm-pack --version

# Reinstall if needed
cargo install wasm-pack --force
```

### Want to start fresh

```bash
task clean          # Clean builds
task clean:deps     # Clean + dependencies
task setup          # Rebuild everything
```

## Verification Checklist

- [x] Rust toolchain installed (Homebrew)
- [x] WASM target added (wasm32-unknown-unknown)
- [x] wasm-pack installed
- [x] Node.js and npm installed
- [x] Dependencies installed (Rust + npm)
- [x] WASM built for all targets
- [x] Packages linked correctly
- [x] Web app ready to run

## You're All Set! 🎉

```bash
task web:dev
```

Visit http://localhost:5173 and start converting! 🚀

---

**Need help?**
- Check `task --list` for all commands
- See documentation files above
- Run `task version` to verify setup

