import { useState, useEffect } from 'preact/hooks';
import './app.css';
// await import('oto-wasm')

// WASM module will be initialized on component mount
let wasmModule: any = null;

type Format = 'json' | 'yaml' | 'xml';

interface ConversionResult {
  output: string;
  warnings: string[];
}

const examples: Record<Format, string> = {
  json: `{
  "name": "Alice",
  "age": 30,
  "hobbies": ["reading", "coding", "hiking"],
  "address": {
    "city": "Wellington",
    "country": "New Zealand"
  }
}`,
  yaml: `name: Alice
age: 30
hobbies:
  - reading
  - coding
  - hiking
address:
  city: Wellington
  country: New Zealand`,
  xml: `<?xml version="1.0" encoding="UTF-8"?>
<root>
  <name>Alice</name>
  <age>30</age>
  <hobbies type="list">
    <s>reading</s>
    <s>coding</s>
    <s>hiking</s>
  </hobbies>
  <address>
    <city>Wellington</city>
    <country>New Zealand</country>
  </address>
</root>`
};

export function App() {
  const [fromFormat, setFromFormat] = useState<Format>('json');
  const [toFormat, setToFormat] = useState<Format>('yaml');
  const [input, setInput] = useState(examples.json);
  const [output, setOutput] = useState('');
  const [warnings, setWarnings] = useState<string[]>([]);
  const [error, setError] = useState('');
  const [minify, setMinify] = useState(false);
  const [preserveComments, setPreserveComments] = useState(true);
  const [wasmLoaded, setWasmLoaded] = useState(false);
  const [version, setVersion] = useState('');

  // Initialize WASM module
  useEffect(() => {
    async function initWasm() {
      try {
        // Dynamically import the WASM module (bundler version for Vite)
        const wasm = await import('oto-wasm');
        wasmModule = wasm;
        setVersion(wasm.oto_version());
        setWasmLoaded(true);
        console.log('OTO WASM initialized, version:', wasm.oto_version());
      } catch (err) {
        console.error('Failed to load WASM module:', err);
        setError(`Failed to load WASM module: ${err}`);
      }
    }
    initWasm();
  }, []);

  // Auto-convert on changes
  useEffect(() => {
    if (wasmLoaded && input) {
      handleConvert();
    }
  }, [fromFormat, toFormat, minify, preserveComments, wasmLoaded]);

  const handleConvert = () => {
    if (!wasmLoaded || !wasmModule) {
      setError('WASM module not loaded yet');
      return;
    }

    try {
      setError('');
      setWarnings([]);

      const result: ConversionResult = wasmModule.oto_convert(
        input,
        fromFormat,
        toFormat,
        minify,
        preserveComments
      );

      setOutput(result.output);
      
      if (result.warnings && result.warnings.length > 0) {
        setWarnings(result.warnings);
      }
    } catch (err: any) {
      setError(err.toString());
      setOutput('');
    }
  };

  const loadExample = () => {
    setInput(examples[fromFormat]);
    setError('');
  };

  const clearAll = () => {
    setInput('');
    setOutput('');
    setWarnings([]);
    setError('');
  };

  const copyOutput = () => {
    navigator.clipboard.writeText(output);
  };

  return (
    <div className="app">
      <header>
        <h1>🔄 OTO Converter</h1>
        <p className="subtitle">
          Convert between YAML, JSON, and XML
          {version && <span className="version"> v{version}</span>}
        </p>
      </header>

      <div className="controls">
        <div className="format-selectors">
          <label>
            <span>From:</span>
            <select 
              value={fromFormat} 
              onChange={(e) => setFromFormat((e.target as HTMLSelectElement).value as Format)}
            >
              <option value="json">JSON</option>
              <option value="yaml">YAML</option>
              <option value="xml">XML</option>
            </select>
          </label>

          <span className="arrow">→</span>

          <label>
            <span>To:</span>
            <select 
              value={toFormat} 
              onChange={(e) => setToFormat((e.target as HTMLSelectElement).value as Format)}
            >
              <option value="json">JSON</option>
              <option value="yaml">YAML</option>
              <option value="xml">XML</option>
            </select>
          </label>
        </div>

        <div className="options">
          <label className="checkbox">
            <input
              type="checkbox"
              checked={minify}
              onChange={(e) => setMinify((e.target as HTMLInputElement).checked)}
            />
            <span>Minify</span>
          </label>

          <label className="checkbox">
            <input
              type="checkbox"
              checked={preserveComments}
              onChange={(e) => setPreserveComments((e.target as HTMLInputElement).checked)}
            />
            <span>Preserve Comments</span>
          </label>
        </div>

        <div className="actions">
          <button 
            onClick={handleConvert} 
            disabled={!wasmLoaded}
            className="primary"
          >
            {wasmLoaded ? 'Convert' : 'Loading...'}
          </button>
          <button onClick={loadExample}>Load Example</button>
          <button onClick={clearAll}>Clear</button>
        </div>
      </div>

      {error && (
        <div className="message error">
          <strong>❌ Error:</strong> {error}
        </div>
      )}

      {warnings.length > 0 && (
        <div className="message warning">
          <strong>⚠️ Warnings:</strong>
          <ul>
            {warnings.map((warning, i) => (
              <li key={i}>{warning}</li>
            ))}
          </ul>
        </div>
      )}

      <div className="editors">
        <div className="editor-panel">
          <div className="editor-header">
            <h3>Input ({fromFormat.toUpperCase()})</h3>
          </div>
          <textarea
            value={input}
            onInput={(e) => setInput((e.target as HTMLTextAreaElement).value)}
            placeholder={`Enter your ${fromFormat.toUpperCase()} here...`}
            spellcheck={false}
          />
        </div>

        <div className="editor-panel">
          <div className="editor-header">
            <h3>Output ({toFormat.toUpperCase()})</h3>
            {output && (
              <button onClick={copyOutput} className="copy-btn" title="Copy to clipboard">
                📋 Copy
              </button>
            )}
          </div>
          <textarea
            value={output}
            readOnly
            placeholder="Converted output will appear here..."
            spellcheck={false}
          />
        </div>
      </div>

      <footer>
        <p>
          <a href="https://github.com/camsnz/oto" target="_blank" rel="noopener noreferrer">
            GitHub
          </a>
          {' • '}
          <a href="https://github.com/camsnz/oto/blob/main/doc/WASM.md" target="_blank" rel="noopener noreferrer">
            Documentation
          </a>
        </p>
      </footer>
    </div>
  );
}
