/**
 * OTO WebAssembly - Bundler Example (Webpack, Vite, Parcel, etc.)
 * 
 * This example shows how to use OTO in a modern JavaScript build setup.
 * 
 * Installation:
 *   npm install oto-wasm
 * 
 * Usage in your app:
 */

import { oto_convert, oto_convert_simple, oto_version, oto_validate_json, oto_validate_yaml, oto_validate_xml } from 'oto-wasm';

// Simple conversion function
export async function convertFormat(input, fromFormat, toFormat, options = {}) {
    const {
        minify = false,
        preserveComments = true
    } = options;
    
    try {
        const result = oto_convert(input, fromFormat, toFormat, minify, preserveComments);
        return {
            success: true,
            output: result.output,
            warnings: result.warnings || []
        };
    } catch (error) {
        return {
            success: false,
            error: error.toString()
        };
    }
}

// Validation utilities
export function validateInput(input, format) {
    switch (format.toLowerCase()) {
        case 'json':
            return oto_validate_json(input);
        case 'yaml':
        case 'yml':
            return oto_validate_yaml(input);
        case 'xml':
            return oto_validate_xml(input);
        default:
            return false;
    }
}

// Example React component
export function ConversionExample() {
    const [input, setInput] = React.useState('{"name": "Alice"}');
    const [output, setOutput] = React.useState('');
    const [fromFormat, setFromFormat] = React.useState('json');
    const [toFormat, setToFormat] = React.useState('yaml');
    const [warnings, setWarnings] = React.useState([]);
    
    const handleConvert = async () => {
        const result = await convertFormat(input, fromFormat, toFormat);
        
        if (result.success) {
            setOutput(result.output);
            setWarnings(result.warnings);
        } else {
            alert('Conversion error: ' + result.error);
        }
    };
    
    return (
        <div>
            <h2>OTO Converter v{oto_version()}</h2>
            
            <div>
                <label>
                    From:
                    <select value={fromFormat} onChange={e => setFromFormat(e.target.value)}>
                        <option value="json">JSON</option>
                        <option value="yaml">YAML</option>
                        <option value="xml">XML</option>
                    </select>
                </label>
                
                <label>
                    To:
                    <select value={toFormat} onChange={e => setToFormat(e.target.value)}>
                        <option value="json">JSON</option>
                        <option value="yaml">YAML</option>
                        <option value="xml">XML</option>
                    </select>
                </label>
                
                <button onClick={handleConvert}>Convert</button>
            </div>
            
            <textarea 
                value={input} 
                onChange={e => setInput(e.target.value)}
                placeholder="Input"
            />
            
            <textarea 
                value={output} 
                readOnly 
                placeholder="Output"
            />
            
            {warnings.length > 0 && (
                <div className="warnings">
                    <strong>Warnings:</strong>
                    <ul>
                        {warnings.map((w, i) => <li key={i}>{w}</li>)}
                    </ul>
                </div>
            )}
        </div>
    );
}

// Example Vue component
export const VueConversionComponent = {
    data() {
        return {
            input: '{"name": "Alice"}',
            output: '',
            fromFormat: 'json',
            toFormat: 'yaml',
            warnings: [],
            version: oto_version()
        };
    },
    methods: {
        async convert() {
            const result = await convertFormat(
                this.input, 
                this.fromFormat, 
                this.toFormat
            );
            
            if (result.success) {
                this.output = result.output;
                this.warnings = result.warnings;
            } else {
                alert('Conversion error: ' + result.error);
            }
        }
    },
    template: `
        <div>
            <h2>OTO Converter v{{ version }}</h2>
            <select v-model="fromFormat">
                <option value="json">JSON</option>
                <option value="yaml">YAML</option>
                <option value="xml">XML</option>
            </select>
            <select v-model="toFormat">
                <option value="json">JSON</option>
                <option value="yaml">YAML</option>
                <option value="xml">XML</option>
            </select>
            <button @click="convert">Convert</button>
            <textarea v-model="input" placeholder="Input"></textarea>
            <textarea v-model="output" readonly placeholder="Output"></textarea>
            <div v-if="warnings.length">
                <strong>Warnings:</strong>
                <ul><li v-for="w in warnings" :key="w">{{ w }}</li></ul>
            </div>
        </div>
    `
};

// Utility: Convert file
export async function convertFile(file, toFormat, options = {}) {
    return new Promise((resolve, reject) => {
        const reader = new FileReader();
        
        reader.onload = async (e) => {
            const content = e.target.result;
            const fileExt = file.name.split('.').pop().toLowerCase();
            
            // Determine input format from file extension
            const fromFormat = {
                'json': 'json',
                'yaml': 'yaml',
                'yml': 'yaml',
                'xml': 'xml'
            }[fileExt] || 'json';
            
            const result = await convertFormat(content, fromFormat, toFormat, options);
            resolve(result);
        };
        
        reader.onerror = reject;
        reader.readAsText(file);
    });
}

// Export version for logging
export { oto_version };

console.log('OTO WASM module loaded, version:', oto_version());

