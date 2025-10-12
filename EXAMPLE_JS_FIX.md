# example.js - FIXED ✅

**Date**: 2025-10-12  
**Status**: Complete and Verified

## Problem

The `app/npm/example.js` file had incorrect import paths:
- Referenced `nodejs-example.js` in comments but file was `example.js`
- Used hardcoded path `../../pkg-node/oto_wasm.js` which doesn't exist in new structure

## Solution

### Fixed Import Path

**Before:**
```javascript
// In production: const { oto_convert, oto_convert_simple, oto_version } = require('oto-wasm');
const { oto_convert, oto_convert_simple, oto_version } = require('../../pkg-node/oto_wasm.js');
```

**After:**
```javascript
// For local development (from app/npm directory)
const { oto_convert, oto_convert_simple, oto_version } = require('./dist/node/oto.js');

// After installing from npm, use:
// const { oto_convert, oto_convert_simple, oto_version } = require('oto-wasm/node');
```

### Updated Comments

- Fixed filename reference (`nodejs-example.js` → `example.js`)
- Added clear usage instructions for both local dev and npm install
- Shows both import patterns with comments

## File Structure

```
app/npm/
├── example.js           ✅ Fixed imports
├── package.json
└── dist/
    └── node/
        └── oto.js       ✅ Correct import target
```

## How to Run

### Option 1: Using Task (Recommended)

```bash
task npm:example
```

This will:
1. Build Node.js WASM target if needed
2. Run the example
3. Show all 5 example use cases

### Option 2: Directly

```bash
cd app/npm
node example.js
```

### Option 3: After Publishing

```bash
npm install oto-wasm
node node_modules/oto-wasm/example.js
```

## What the Example Demonstrates

The example shows **5 real-world use cases**:

### 1. Simple JSON to YAML Conversion
```javascript
const yamlOutput = oto_convert_simple(jsonInput, 'json', 'yaml');
```

### 2. YAML to JSON with Warning Detection
```javascript
const result = oto_convert(yamlWithAnchor, 'yaml', 'json', false, true);
// Check result.warnings for unsupported features
```

### 3. JSON to XML Conversion
```javascript
const xmlOutput = oto_convert_simple(jsonForXml, 'json', 'xml');
```

### 4. Round-trip Conversion
```javascript
const yaml = oto_convert_simple(originalJson, 'json', 'yaml');
const backToJson = oto_convert_simple(yaml, 'yaml', 'json');
// Verify data integrity
```

### 5. Minified Output
```javascript
const minified = oto_convert(prettyJson, 'json', 'json', true, false);
```

## Verification

### Test Output
```bash
$ task npm:example
OTO WASM Node.js Example
Version: 0.1.0
================================

Example 1: Simple JSON to YAML conversion
...
Example 2: YAML to JSON with warning detection
...
Example 3: JSON to XML conversion
...
Example 4: Round-trip conversion (JSON → YAML → JSON)
✓ Round-trip successful: true
...
Example 5: Minified JSON output
...
================================
All examples completed!

✅ All examples run successfully
```

## Task Added

Added `npm:example` task to `app/npm/Taskfile.yml`:

```yaml
example:
  desc: "Run the Node.js example"
  dir: "{{.TASKFILE_DIR}}"
  deps:
    - build:node  # Ensures Node.js WASM is built first
  cmds:
    - "node example.js"
```

## Documentation Updated

Updated `app/npm/README.md` to include:
- Correct usage instructions
- List of what the example demonstrates
- Both npm and local dev usage patterns

## Files Changed

1. **app/npm/example.js**
   - Fixed import path to `./dist/node/oto.js`
   - Updated comments and usage instructions
   - Added clear distinction between dev and production imports

2. **app/npm/Taskfile.yml**
   - Added `example` task
   - Auto-builds Node.js target before running

3. **app/npm/README.md**
   - Updated example section
   - Listed all 5 use cases
   - Added both usage patterns

## Benefits

### For Users
- ✅ Clear example of all major features
- ✅ Ready-to-run code snippets
- ✅ Real-world use cases
- ✅ Error handling examples

### For Developers
- ✅ Easy to test Node.js WASM target
- ✅ Quick verification after builds
- ✅ Template for documentation

## Quick Commands

```bash
# Run the example
task npm:example

# Just build Node.js target
task npm:build:node

# Build all targets
task npm:build
```

## Related Documentation

- [app/npm/README.md](../app/npm/README.md) - npm package API
- [doc/WASM.md](../doc/WASM.md) - Complete WASM documentation
- [WASM_IMPORT_FIX.md](WASM_IMPORT_FIX.md) - Import resolution details

## Summary

✅ **Fixed** - Import paths corrected (`./dist/node/oto.js`)  
✅ **Verified** - All 5 examples run successfully  
✅ **Task Added** - `task npm:example` for easy testing  
✅ **Documentation** - README updated with example details  

The example is now production-ready and serves as a comprehensive guide for using OTO WASM in Node.js applications! 🎉

