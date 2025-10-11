# OTO WebAssembly

Run OTO in web browsers and Node.js using WebAssembly!

## Table of Contents

- [Installation](#installation)
- [Quick Start](#quick-start)
- [Building from Source](#building-from-source)
- [API Reference](#api-reference)
- [Usage Examples](#usage-examples)
- [Framework Integration](#framework-integration)
- [Performance](#performance)
- [Troubleshooting](#troubleshooting)

## Installation

### From npm (once published)

```bash
npm install oto-wasm
```

### From Source

```bash
# Install wasm-pack
cargo install wasm-pack

# Build for your target environment
npm run build         # For bundlers (webpack, vite, parcel)
npm run build:web     # For direct browser use
npm run build:node    # For Node.js
npm run build:all     # Build all targets
```

## Quick Start

### Browser (with module bundler)

```javascript
import { oto_convert_simple } from 'oto-wasm';

const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
console.log(yaml);
// Output:
// name: Alice
```

### Browser (ES modules, no bundler)

```html
<script type="module">
  import init, { oto_convert_simple } from './pkg-web/oto_wasm.js';
  
  async function run() {
    await init(); // Initialize WASM
    
    const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
    console.log(yaml);
  }
  
  run();
</script>
```

### Node.js

```javascript
const { oto_convert_simple } = require('oto-wasm');

const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
console.log(yaml);
```

## Building from Source

### Prerequisites

- Rust toolchain (1.70+)
- wasm-pack: `cargo install wasm-pack`
- Node.js and npm (for testing and packaging)

### Build Commands

```bash
# Quick build for bundlers
./cmd/build-wasm.sh bundler

# Build for web (no bundler)
./cmd/build-wasm.sh web

# Build for Node.js
./cmd/build-wasm.sh node

# Build all targets
./cmd/build-wasm.sh all
```

### Build Outputs

- `pkg/` - Bundler target (webpack, rollup, parcel, vite)
- `pkg-web/` - Web target (direct browser use via `<script type="module">`)
- `pkg-node/` - Node.js target (CommonJS)

## API Reference

### `oto_convert(input, fromFormat, toFormat, minify, processComments)`

Full-featured conversion with options.

**Parameters:**
- `input: string` - The input data
- `fromFormat: string` - Source format: "json", "yaml", or "xml"
- `toFormat: string` - Target format: "json", "yaml", or "xml"
- `minify: boolean` - Minify output (no whitespace)
- `processComments: boolean` - Preserve comments during conversion

**Returns:** `{ output: string, warnings: string[] }`

**Example:**
```javascript
const result = oto_convert(
  '{"name": "Alice"}',
  'json',
  'yaml',
  false,  // don't minify
  true    // preserve comments
);

console.log(result.output);     // YAML output
console.log(result.warnings);   // Array of warning messages
```

### `oto_convert_simple(input, fromFormat, toFormat)`

Simplified conversion with default options.

**Parameters:**
- `input: string` - The input data
- `fromFormat: string` - Source format: "json", "yaml", or "xml"
- `toFormat: string` - Target format: "json", "yaml", or "xml"

**Returns:** `string` - The converted output

**Example:**
```javascript
const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
```

### `oto_version()`

Get the OTO version.

**Returns:** `string` - Version number

**Example:**
```javascript
console.log(oto_version()); // "0.1.0"
```

### `oto_validate_json(input)`

Validate JSON input.

**Parameters:**
- `input: string` - JSON string to validate

**Returns:** `boolean` - true if valid

### `oto_validate_yaml(input)`

Validate YAML input.

**Parameters:**
- `input: string` - YAML string to validate

**Returns:** `boolean` - true if valid

### `oto_validate_xml(input)`

Validate XML input.

**Parameters:**
- `input: string` - XML string to validate

**Returns:** `boolean` - true if valid

## Usage Examples

### React Component

```jsx
import React, { useState } from 'react';
import { oto_convert, oto_version } from 'oto-wasm';

function Converter() {
  const [input, setInput] = useState('{"name": "Alice"}');
  const [output, setOutput] = useState('');
  const [warnings, setWarnings] = useState([]);
  
  const handleConvert = () => {
    try {
      const result = oto_convert(input, 'json', 'yaml', false, true);
      setOutput(result.output);
      setWarnings(result.warnings);
    } catch (error) {
      alert('Error: ' + error);
    }
  };
  
  return (
    <div>
      <h2>OTO Converter v{oto_version()}</h2>
      <textarea value={input} onChange={e => setInput(e.target.value)} />
      <button onClick={handleConvert}>Convert to YAML</button>
      <pre>{output}</pre>
      {warnings.map((w, i) => <div key={i}>⚠️ {w}</div>)}
    </div>
  );
}
```

### Vue Component

```vue
<template>
  <div>
    <h2>OTO Converter v{{ version }}</h2>
    <textarea v-model="input"></textarea>
    <button @click="convert">Convert</button>
    <pre>{{ output }}</pre>
  </div>
</template>

<script>
import { oto_convert_simple, oto_version } from 'oto-wasm';

export default {
  data() {
    return {
      input: '{"name": "Alice"}',
      output: '',
      version: oto_version()
    };
  },
  methods: {
    convert() {
      try {
        this.output = oto_convert_simple(this.input, 'json', 'yaml');
      } catch (error) {
        alert('Error: ' + error);
      }
    }
  }
};
</script>
```

### Svelte Component

```svelte
<script>
  import { oto_convert_simple } from 'oto-wasm';
  
  let input = '{"name": "Alice"}';
  let output = '';
  
  function convert() {
    try {
      output = oto_convert_simple(input, 'json', 'yaml');
    } catch (error) {
      alert('Error: ' + error);
    }
  }
</script>

<textarea bind:value={input} />
<button on:click={convert}>Convert</button>
<pre>{output}</pre>
```

### Node.js CLI Tool

```javascript
#!/usr/bin/env node
const { oto_convert_simple } = require('oto-wasm');
const fs = require('fs');

const [,, inputFile, outputFile, fromFormat, toFormat] = process.argv;

if (!inputFile || !outputFile || !fromFormat || !toFormat) {
  console.error('Usage: node convert.js <input> <output> <from> <to>');
  process.exit(1);
}

const input = fs.readFileSync(inputFile, 'utf8');
const output = oto_convert_simple(input, fromFormat, toFormat);
fs.writeFileSync(outputFile, output);

console.log(`✓ Converted ${inputFile} (${fromFormat}) to ${outputFile} (${toFormat})`);
```

### Express.js API

```javascript
const express = require('express');
const { oto_convert } = require('oto-wasm');

const app = express();
app.use(express.json());
app.use(express.text({ type: ['text/yaml', 'application/xml'] }));

app.post('/convert', (req, res) => {
  try {
    const { input, from, to, minify = false } = req.body;
    
    const result = oto_convert(input, from, to, minify, true);
    
    res.json({
      success: true,
      output: result.output,
      warnings: result.warnings
    });
  } catch (error) {
    res.status(400).json({
      success: false,
      error: error.toString()
    });
  }
});

app.listen(3000, () => {
  console.log('OTO API server running on port 3000');
});
```

## Framework Integration

### Webpack

No special configuration needed. Just import and use:

```javascript
import { oto_convert_simple } from 'oto-wasm';
```

### Vite

Add to `vite.config.js`:

```javascript
export default {
  optimizeDeps: {
    exclude: ['oto-wasm']
  }
}
```

### Next.js

Add to `next.config.js`:

```javascript
module.exports = {
  webpack: (config) => {
    config.experiments = {
      ...config.experiments,
      asyncWebAssembly: true,
    };
    return config;
  },
};
```

### Create React App

Works out of the box with CRA 5+. For older versions, you may need to eject or use CRACO.

## Performance

### Benchmark Results

Conversion times for a 10KB JSON file:

| Format | Browser (Chrome) | Node.js | Native CLI |
|--------|------------------|---------|------------|
| JSON→YAML | ~5ms | ~3ms | ~2ms |
| YAML→JSON | ~8ms | ~5ms | ~3ms |
| JSON→XML | ~6ms | ~4ms | ~2ms |
| XML→JSON | ~12ms | ~8ms | ~4ms |

*Note: WASM performance is typically 1.5-3x slower than native Rust due to overhead, but still very fast for most use cases.*

### Bundle Size

- **WASM Module**: ~200-300 KB (gzipped: ~80-120 KB)
- **JavaScript Glue**: ~10-20 KB
- **Total**: ~220-320 KB (gzipped: ~90-130 KB)

### Optimization Tips

1. **Lazy Loading**: Load WASM only when needed
   ```javascript
   const oto = await import('oto-wasm');
   ```

2. **Web Workers**: Run conversions in a worker to avoid blocking UI
   ```javascript
   // worker.js
   import { oto_convert_simple } from 'oto-wasm';
   self.onmessage = (e) => {
     const result = oto_convert_simple(e.data.input, e.data.from, e.data.to);
     self.postMessage(result);
   };
   ```

3. **Caching**: Cache the WASM module
   ```javascript
   // Service worker
   self.addEventListener('fetch', (event) => {
     if (event.request.url.endsWith('.wasm')) {
       event.respondWith(
         caches.match(event.request).then(response => {
           return response || fetch(event.request);
         })
       );
     }
   });
   ```

## Troubleshooting

### "WebAssembly is not defined"

Make sure your environment supports WebAssembly. All modern browsers and Node.js 8+ support it.

### "Cannot find module 'oto-wasm'"

Ensure you've built the WASM package:
```bash
npm run build
```

### CORS errors in browser

Serve WASM files from the same origin, or configure CORS headers:
```
Access-Control-Allow-Origin: *
Content-Type: application/wasm
```

### Import errors in TypeScript

Add to `tsconfig.json`:
```json
{
  "compilerOptions": {
    "types": ["oto-wasm"]
  }
}
```

### Memory errors with large files

WASM has memory limits. For very large files (>100MB), consider:
1. Using the native CLI instead
2. Splitting the file
3. Streaming the data

## Examples

See the `examples/wasm/` directory for complete examples:
- `browser.html` - Interactive browser demo
- `nodejs-example.js` - Node.js examples
- `bundler-example.js` - React/Vue/Svelte examples

## License

Same as OTO: MIT OR Apache-2.0

