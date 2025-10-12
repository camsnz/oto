import { useState, useEffect, useRef } from 'preact/hooks';
import './app.css';
import Prism from 'prismjs';
import 'prismjs/themes/prism-tomorrow.css';
import 'prismjs/components/prism-json';
import 'prismjs/components/prism-yaml';
import 'prismjs/components/prism-markup'; // For XML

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
  const [lastConvertedInput, setLastConvertedInput] = useState(examples.json);
  const [output, setOutput] = useState('');
  const [warnings, setWarnings] = useState<string[]>([]);
  const [error, setError] = useState('');
  const [minify, setMinify] = useState(false);
  const [preserveComments, setPreserveComments] = useState(true);
  const [wasmLoaded, setWasmLoaded] = useState(false);
  const [version, setVersion] = useState('');
  const [hasChanges, setHasChanges] = useState(false);
  
  const inputRef = useRef<HTMLTextAreaElement>(null);
  const outputRef = useRef<HTMLPreElement>(null);

  // Detect OS for keyboard shortcut
  const isMac = typeof navigator !== 'undefined' && navigator.platform.toUpperCase().indexOf('MAC') >= 0;
  const shortcutKey = isMac ? '⌘' : 'Ctrl';
  const shortcutText = isMac ? '⌘+Enter' : 'Ctrl+Enter';

  // Initialize WASM module
  useEffect(() => {
    async function initWasm() {
      try {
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

  // Track input changes
  useEffect(() => {
    setHasChanges(input !== lastConvertedInput);
  }, [input, lastConvertedInput]);

  // Keyboard shortcut handler
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
        e.preventDefault();
        handleConvert();
      }
    };

    document.addEventListener('keydown', handleKeyDown);
    return () => document.removeEventListener('keydown', handleKeyDown);
  }, [input, fromFormat, toFormat, minify, preserveComments, wasmLoaded]);

  // Syntax highlight output
  useEffect(() => {
    if (output && outputRef.current) {
      Prism.highlightElement(outputRef.current);
    }
  }, [output, toFormat]);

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
        !preserveComments
      );

      setOutput(result.output);
      setLastConvertedInput(input);
      
      if (result.warnings && result.warnings.length > 0) {
        setWarnings(result.warnings);
      }
    } catch (err: any) {
      setError(err.toString());
      setOutput('');
    }
  };

  const loadExample = () => {
    const exampleText = examples[fromFormat];
    setInput(exampleText);
    setError('');
  };

  const clearInput = () => {
    setInput('');
    setOutput('');
    setWarnings([]);
    setError('');
  };

  const copyOutput = () => {
    navigator.clipboard.writeText(output);
  };

  const getFormatLanguage = (format: Format): string => {
    if (format === 'xml') return 'markup';
    return format;
  };

  return (
    <div className="app">
      <header className="main-header">
        <h1>🔄 OTO Converter</h1>
        <p className="subtitle">
          Convert between YAML, JSON, and XML
          {version && <span className="version"> v{version}</span>}
        </p>
      </header>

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
        {/* Input Editor */}
        <div className="editor-panel input-panel">
          <div className="editor-header">
            <div className="format-buttons">
              <button
                className={fromFormat === 'json' ? 'active' : ''}
                onClick={() => setFromFormat('json')}
              >
                JSON
              </button>
              <button
                className={fromFormat === 'yaml' ? 'active' : ''}
                onClick={() => setFromFormat('yaml')}
              >
                YAML
              </button>
              <button
                className={fromFormat === 'xml' ? 'active' : ''}
                onClick={() => setFromFormat('xml')}
              >
                XML
              </button>
            </div>
            <div className="header-actions">
              <button onClick={loadExample} className="btn-secondary" title="Load example">
                📄 Example
              </button>
              <button onClick={clearInput} className="btn-danger" title="Clear input">
                🗑️ Clear
              </button>
            </div>
          </div>

          <div className="editor-body">
            <div className="line-numbers">
              {input.split('\n').map((_, i) => (
                <div key={i} className="line-number">{i + 1}</div>
              ))}
            </div>
            <textarea
              ref={inputRef}
              value={input}
              onInput={(e) => setInput((e.target as HTMLTextAreaElement).value)}
              placeholder={`Enter your ${fromFormat.toUpperCase()} here...`}
              spellcheck={false}
              className="editor-input"
            />
          </div>

          <div className="editor-footer">
            <div className="footer-options">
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

            <button 
              onClick={handleConvert} 
              disabled={!wasmLoaded}
              className={`btn-convert ${hasChanges ? 'has-changes' : ''}`}
              title={`Convert (${shortcutText})`}
            >
              {hasChanges && <span className="change-indicator">●</span>}
              {wasmLoaded ? 'Convert' : 'Loading...'}
              <span className="shortcut">{shortcutText}</span>
            </button>
          </div>
        </div>

        {/* Output Display */}
        <div className="editor-panel output-panel">
          <div className="editor-header">
            <div className="format-buttons">
              <button
                className={toFormat === 'json' ? 'active' : ''}
                onClick={() => setToFormat('json')}
              >
                JSON
              </button>
              <button
                className={toFormat === 'yaml' ? 'active' : ''}
                onClick={() => setToFormat('yaml')}
              >
                YAML
              </button>
              <button
                className={toFormat === 'xml' ? 'active' : ''}
                onClick={() => setToFormat('xml')}
              >
                XML
              </button>
            </div>
            {output && (
              <button onClick={copyOutput} className="btn-copy" title="Copy to clipboard">
                📋 Copy
              </button>
            )}
          </div>

          <div className="editor-body output-body">
            {output ? (
              <pre className="output-content">
                <code ref={outputRef} className={`language-${getFormatLanguage(toFormat)}`}>
                  {output}
                </code>
              </pre>
            ) : (
              <div className="output-placeholder">
                Converted output will appear here...
              </div>
            )}
          </div>
        </div>
      </div>

      <footer className="main-footer">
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
