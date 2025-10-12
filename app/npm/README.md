# oto-wasm

WebAssembly build of OTO - Convert between YAML, JSON, and XML formats.

## Installation

```bash
npm install oto-wasm
```

## Quick Start

### Bundler (Webpack, Vite, Parcel, Rollup)

```javascript
import { oto_convert_simple } from 'oto-wasm';

const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
console.log(yaml);
// Output:
// name: Alice
```

### Node.js

```javascript
const { oto_convert_simple } = require('oto-wasm/node');

const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
console.log(yaml);
```

### Browser (ES Modules)

```javascript
import init, { oto_convert_simple } from 'oto-wasm/web';

await init();
const yaml = oto_convert_simple('{"name": "Alice"}', 'json', 'yaml');
```

## API

### `oto_convert_simple(input, fromFormat, toFormat)`

Simple conversion with default options.

- **input**: `string` - The input data
- **fromFormat**: `"json" | "yaml" | "xml"` - Source format
- **toFormat**: `"json" | "yaml" | "xml"` - Target format
- **Returns**: `string` - Converted output

### `oto_convert(input, fromFormat, toFormat, minify, processComments)`

Full-featured conversion with options.

- **input**: `string` - The input data
- **fromFormat**: `"json" | "yaml" | "xml"` - Source format
- **toFormat**: `"json" | "yaml" | "xml"` - Target format
- **minify**: `boolean` - Minify output (no whitespace)
- **processComments**: `boolean` - Preserve comments
- **Returns**: `{ output: string, warnings: string[] }`

### Validation Functions

- `oto_validate_json(input: string): boolean`
- `oto_validate_yaml(input: string): boolean`
- `oto_validate_xml(input: string): boolean`

### `oto_version()`

Returns the OTO version string.

## Example

See `example.js` for a complete Node.js example with 5 different use cases:

```bash
# After installing oto-wasm
cd node_modules/oto-wasm
node example.js

# Or for local development
cd app/npm
node example.js
```

The example demonstrates:
1. Simple JSON to YAML conversion
2. YAML to JSON with warning detection
3. JSON to XML conversion
4. Round-trip conversion (JSON → YAML → JSON)
5. Minified output

## Documentation

Full documentation: https://github.com/camsnz/oto/blob/main/doc/WASM.md

## License

MIT OR Apache-2.0

