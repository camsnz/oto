#!/usr/bin/env node
/**
 * OTO WebAssembly - Node.js Example
 * 
 * Usage:
 *   node example.js
 * 
 * After publishing:
 *   npm install oto-wasm
 *   node node_modules/oto-wasm/example.js
 */

// Import the OTO WASM module (Node.js target)
// For local development (from app/npm directory)
const { oto_convert, oto_convert_simple, oto_version } = require('./dist/node/oto.js');

// After installing from npm, use:
// const { oto_convert, oto_convert_simple, oto_version } = require('oto-wasm/node');

console.log('OTO WASM Node.js Example');
console.log('Version:', oto_version());
console.log('================================\n');

// Example 1: Simple conversion
console.log('Example 1: Simple JSON to YAML conversion');
console.log('-'.repeat(40));

const jsonInput = JSON.stringify({
    name: 'Alice',
    age: 30,
    hobbies: ['reading', 'coding', 'hiking'],
    address: {
        city: 'Wellington',
        country: 'New Zealand'
    }
}, null, 2);

console.log('Input (JSON):');
console.log(jsonInput);

try {
    const yamlOutput = oto_convert_simple(jsonInput, 'json', 'yaml');
    console.log('\nOutput (YAML):');
    console.log(yamlOutput);
} catch (error) {
    console.error('Error:', error);
}

// Example 2: Conversion with warnings
console.log('\n\nExample 2: YAML to JSON with warning detection');
console.log('-'.repeat(40));

const yamlWithAnchor = `
base: &defaults
  timeout: 30
  retries: 3

production:
  <<: *defaults
  host: prod.example.com
`;

console.log('Input (YAML with anchor):');
console.log(yamlWithAnchor);

try {
    const result = oto_convert(yamlWithAnchor, 'yaml', 'json', false, true);
    console.log('\nOutput (JSON):');
    console.log(result.output);
    
    if (result.warnings && result.warnings.length > 0) {
        console.log('\n⚠️  Warnings:');
        result.warnings.forEach(warning => {
            console.log('  -', warning);
        });
    }
} catch (error) {
    console.error('Error:', error);
}

// Example 3: XML conversion
console.log('\n\nExample 3: JSON to XML conversion');
console.log('-'.repeat(40));

const jsonForXml = JSON.stringify({
    catalog: {
        products: [
            { id: 1, name: 'Widget', price: 19.99 },
            { id: 2, name: 'Gadget', price: 29.99 }
        ]
    }
}, null, 2);

console.log('Input (JSON):');
console.log(jsonForXml);

try {
    const xmlOutput = oto_convert_simple(jsonForXml, 'json', 'xml');
    console.log('\nOutput (XML):');
    console.log(xmlOutput);
} catch (error) {
    console.error('Error:', error);
}

// Example 4: Round-trip conversion
console.log('\n\nExample 4: Round-trip conversion (JSON → YAML → JSON)');
console.log('-'.repeat(40));

const originalJson = '{"test": "data", "number": 42}';
console.log('Original JSON:', originalJson);

try {
    const yaml = oto_convert_simple(originalJson, 'json', 'yaml');
    console.log('Converted to YAML:', yaml.trim());
    
    const backToJson = oto_convert_simple(yaml, 'yaml', 'json');
    console.log('Converted back to JSON:', backToJson);
    
    const originalParsed = JSON.parse(originalJson);
    const roundTripParsed = JSON.parse(backToJson);
    
    const isEqual = JSON.stringify(originalParsed) === JSON.stringify(roundTripParsed);
    console.log('\n✓ Round-trip successful:', isEqual);
} catch (error) {
    console.error('Error:', error);
}

// Example 5: Minified output
console.log('\n\nExample 5: Minified JSON output');
console.log('-'.repeat(40));

const prettyJson = JSON.stringify({ a: 1, b: 2, c: [3, 4, 5] }, null, 2);
console.log('Input:', prettyJson);

try {
    const minified = oto_convert(prettyJson, 'json', 'json', true, false);
    console.log('Minified:', minified.output);
} catch (error) {
    console.error('Error:', error);
}

console.log('\n================================');
console.log('All examples completed!');

