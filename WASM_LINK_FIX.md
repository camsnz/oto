# WASM Package Linking Fix

## Problem

The web app had `"oto-wasm": "link:../npm"` in `package.json`, which caused errors because:
1. The `link:` protocol doesn't work with npm before the package is built
2. The package needs to be built and linked properly using `npm link`

## Solution Applied

### Changes Made

1. **Removed dependency from `app/web/package.json`**
   - Removed `"oto-wasm": "link:../npm"` from dependencies
   - This dependency will be provided via `npm link` instead

2. **Updated setup script (`app/setup.sh`)**
   - Added `npm link` steps to link the WASM package

3. **Added `task link` command**
   - Builds WASM package
   - Links it for local development
   - Available via `task link`

4. **Updated `task setup`**
   - Now includes the link step automatically

## How to Fix Your Current Setup

### Quick Fix (Recommended)

```bash
# From project root
cd /Users/cameronscott/dev/code/camsnz-git/projects/oto

# Run the link task
task link
```

This will:
1. Build the WASM package
2. Create a global npm link for `oto-wasm`
3. Link it to the web app

### Manual Fix (Alternative)

```bash
# 1. Clean any existing installs
cd app/web
rm -rf node_modules package-lock.json

# 2. Install web app dependencies (without oto-wasm)
npm install

# 3. Build WASM package
cd ../npm
npm run build

# 4. Link WASM package globally
npm link

# 5. Link in web app
cd ../web
npm link oto-wasm
```

## Verify It Works

```bash
# Start web app
cd app/web
npm run dev

# Or use task
task web:dev
```

The app should start at `http://localhost:5173` without errors.

## How It Works

### npm link Explained

1. **`npm link` in package directory**: Creates a global symlink
   ```bash
   cd app/npm
   npm link  # Creates ~/.npm/lib/node_modules/oto-wasm -> app/npm/dist/bundler
   ```

2. **`npm link <package>` in consumer**: Links the global package
   ```bash
   cd app/web
   npm link oto-wasm  # Creates node_modules/oto-wasm -> global oto-wasm
   ```

3. **Result**: Web app can import `oto-wasm` as if it were a regular npm package

### Why This Approach?

- ✅ **Works before publishing**: Test locally without publishing to npm
- ✅ **Auto-updates**: Changes to WASM rebuild automatically available
- ✅ **Standard workflow**: Same as published packages
- ✅ **Clean**: No file:// or link:// in package.json

## Future Workflow

### After Initial Setup

```bash
# Start development (WASM already built and linked)
task web:dev
```

### After Changing Rust Code

```bash
# Rebuild WASM (link remains valid)
task npm:build

# Restart web app (if running)
# Ctrl+C then task web:dev
```

### After Fresh Clone

```bash
# Complete setup
task setup

# Or manually
task install
task link
```

## Troubleshooting

### "Cannot find module 'oto-wasm'"

**Cause**: WASM package not built or linked

**Fix**:
```bash
task link
```

### "WASM module not loading"

**Cause**: Vite dev server needs restart after WASM rebuild

**Fix**:
```bash
# Ctrl+C to stop dev server
task web:dev  # Restart
```

### "npm link oto-wasm" fails

**Cause**: WASM package not built yet

**Fix**:
```bash
cd app/npm
npm run build
npm link
```

### Want to unlink

```bash
cd app/web
npm unlink oto-wasm

cd ../npm
npm unlink
```

## Summary

- ✅ Fixed `app/web/package.json` (removed `link:` dependency)
- ✅ Added `task link` command
- ✅ Updated `task setup` to include linking
- ✅ Updated all documentation

**To fix your current setup:**
```bash
task link
```

**To start development:**
```bash
task web:dev
```

