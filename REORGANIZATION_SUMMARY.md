# OTO App Structure Reorganization - Complete ✅

**Date**: 2025-10-11  
**Status**: Complete

## What Changed

The OTO project has been reorganized to properly separate distribution formats under `app/` directories. This creates a clean, scalable structure for multiple distribution targets.

## New Structure

```
app/
├── README.md           - Apps overview and quick start
├── setup.sh            - Automated setup script
├── npm/                - npm package (WASM)
│   ├── package.json    - Build scripts and exports
│   ├── README.md       - npm API documentation
│   ├── example.js      - Node.js usage example
│   └── dist/           - Build outputs (gitignored)
│       ├── bundler/    - For Webpack/Vite/Parcel
│       ├── web/        - For browser ES modules
│       └── node/       - For Node.js/CommonJS
└── web/                - Interactive web application
    ├── package.json    - Vite + Preact dependencies
    ├── README.md       - Web app documentation
    ├── vite.config.ts  - Vite configuration
    ├── index.html      - Entry HTML
    └── src/
        ├── main.tsx    - App entry point
        ├── app.tsx     - Main OTO converter UI
        ├── app.css     - Application styles
        └── index.css   - Global styles
```

## What Was Done

### 1. NPM Package (`app/npm/`)

✅ **Moved**:
- `package.json` → `app/npm/package.json`
- `examples/wasm/nodejs-example.js` → `app/npm/example.js`

✅ **Updated**:
- Build outputs now go to `app/npm/dist/{bundler,web,node}/`
- Modern `exports` field for ESM/CommonJS resolution
- Build scripts run from project root with relative paths
- Added `prepublishOnly` hook

✅ **Created**:
- `app/npm/README.md` with full API documentation

### 2. Web Application (`app/web/`)

✅ **Created**:
- Full Preact + TypeScript + Vite application
- Modern, responsive converter UI
- WASM integration via dynamic import
- Features:
  - Format selection (JSON ↔ YAML ↔ XML)
  - Minify and preserve comments options
  - Example data loading
  - Copy to clipboard
  - Warning display
  - Error handling
  - Auto-convert on input changes

✅ **Files**:
- `src/app.tsx` - Main converter component
- `src/app.css` - Beautiful gradient styling
- `src/main.tsx` - Entry point
- `src/index.css` - Global styles
- `vite.config.ts` - WASM-aware configuration
- `README.md` - Development and deployment guide

### 3. Task Runner (`Taskfile.yml`)

✅ **Added tasks**:
```yaml
npm:build      # Build WASM package (all targets)
npm:clean      # Clean build artifacts
npm:pack       # Create npm tarball

web:dev        # Start dev server (localhost:5173)
web:build      # Build for production
web:preview    # Preview production build

app:install    # Install all app dependencies
app:build      # Build all apps
```

### 4. Documentation

✅ **Created**:
- `app/README.md` - Apps overview
- `app/setup.sh` - Automated setup script
- `app/npm/README.md` - npm package docs
- `app/web/README.md` - Web app docs
- `doc/WASM_SETUP.md` - rustup setup guide
- `doc/llm/APP_STRUCTURE_REORGANIZATION.llm` - Technical details

✅ **Updated**:
- `README.md` - Added web app section
- `AGENTS.md` - Updated file organization
- `.gitignore` - Added `app/npm/dist/` and `app/web/dist/`
- `cmd/build-wasm.sh` - Updated to use new paths

### 5. Cleanup

✅ **Removed**:
- Old `pkg/`, `pkg-web/`, `pkg-node/` directories
- `examples/wasm/browser.html` (replaced by full web app)
- `examples/wasm/bundler-example.js` (docs in npm README)

## How to Use

### Quick Start (Recommended)

```bash
# Automated setup (checks prerequisites, installs deps, builds WASM)
cd app
./setup.sh

# Start web app
cd web
npm run dev
# Visit http://localhost:5173
```

### Using Task (Alternative)

```bash
# From project root
task app:install    # Install dependencies
task npm:build      # Build WASM
task web:dev        # Start web app
```

### Manual Setup

```bash
# 1. Build WASM package
cd app/npm
npm install
npm run build  # Creates dist/bundler/, dist/web/, dist/node/

# 2. Set up web app
cd ../web
npm install
npm run dev    # Starts dev server at localhost:5173
```

## Development Workflow

### Working on Rust Code

```bash
# 1. Make changes to src/*.rs
# 2. Rebuild WASM
cd app/npm
npm run build

# 3. Restart web app if running
```

### Working on Web App

```bash
# 1. Ensure WASM is built
cd app/npm && npm run build && cd ../web

# 2. Start dev server
npm run dev

# 3. Edit files in src/
# Changes hot-reload automatically
```

## What You Get

### NPM Package Features

- ✅ WebAssembly build for browser and Node.js
- ✅ TypeScript definitions
- ✅ Multiple entry points (bundler/web/node)
- ✅ Example usage in `example.js`
- ✅ Full API documentation

### Web App Features

- ✅ Beautiful, modern UI with gradient accents
- ✅ Responsive design (works on mobile)
- ✅ Real-time format conversion
- ✅ Comment preservation toggle
- ✅ Minify output option
- ✅ Load example data
- ✅ Copy output to clipboard
- ✅ Warning display for unsupported features
- ✅ Error handling with user-friendly messages

## Next Steps

### For Users

1. **Try the web app**:
   ```bash
   ./app/setup.sh
   cd app/web && npm run dev
   ```

2. **Use in Node.js**:
   ```bash
   npm install oto-wasm
   # See app/npm/example.js
   ```

3. **Use in browser**:
   ```javascript
   import init, { oto_convert_simple } from 'oto-wasm/web';
   await init();
   const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
   ```

### For Developers

1. **Build everything**:
   ```bash
   task app:build
   ```

2. **Run tests**:
   ```bash
   cargo test
   ```

3. **Publish npm package**:
   ```bash
   cd app/npm
   npm version patch
   npm publish
   ```

4. **Deploy web app**:
   ```bash
   cd app/web
   npm run build
   # Deploy dist/ to Netlify, Vercel, GitHub Pages, etc.
   ```

## Future Distribution Targets

The `app/` structure is designed to accommodate future distribution formats:

- **app/brew/** - Homebrew formula
- **app/go/** - Go library bindings (CGO)
- **app/java/** - Java library bindings (JNI)
- **app/python/** - Python bindings (PyO3)
- **app/ruby/** - Ruby gem
- **app/docker/** - Docker image

## Migration Notes

If you were using the old structure:

### Old Paths → New Paths

```
package.json              → app/npm/package.json
pkg/                      → app/npm/dist/bundler/
pkg-web/                  → app/npm/dist/web/
pkg-node/                 → app/npm/dist/node/
examples/wasm/*.html      → app/web/ (full Preact app)
examples/wasm/*.js        → app/npm/example.js
```

### Old Commands → New Commands

```
npm run build             → cd app/npm && npm run build
./cmd/build-wasm.sh       → cd app/npm && npm run build
                            (or: task npm:build)
```

## Documentation

- [app/README.md](app/README.md) - Apps overview
- [app/npm/README.md](app/npm/README.md) - npm package API
- [app/web/README.md](app/web/README.md) - Web app guide
- [doc/WASM.md](doc/WASM.md) - WASM technical docs
- [doc/WASM_SETUP.md](doc/WASM_SETUP.md) - Development setup
- [README.md](README.md) - Main project docs
- [AGENTS.md](AGENTS.md) - Project guidelines

## Verification

All files are in place:

```
✅ app/README.md
✅ app/setup.sh
✅ app/npm/package.json
✅ app/npm/README.md
✅ app/npm/example.js
✅ app/web/package.json
✅ app/web/README.md
✅ app/web/vite.config.ts
✅ app/web/src/app.tsx
✅ app/web/src/app.css
✅ app/web/src/main.tsx
✅ app/web/src/index.css
✅ Taskfile.yml (updated)
✅ README.md (updated)
✅ AGENTS.md (updated)
✅ .gitignore (updated)
✅ cmd/build-wasm.sh (updated)
```

## Status

🎉 **Reorganization Complete!**

The OTO project now has a clean, scalable structure for multiple distribution formats. The interactive web app provides a modern way to try OTO, while the restructured npm package offers a professional interface for programmatic use.

Next: Install dependencies and try the web app!

```bash
cd app
./setup.sh
```

