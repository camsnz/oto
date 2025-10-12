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

interface FormatState {
  input: string;
  lastConverted: string;
  output: string;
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
  // Separate state for each input format
  const [formatStates, setFormatStates] = useState<Record<Format, FormatState>>({
    json: { input: examples.json, lastConverted: '', output: '' },
    yaml: { input: examples.yaml, lastConverted: '', output: '' },
    xml: { input: examples.xml, lastConverted: '', output: '' }
  });

  const [activeFormat, setActiveFormat] = useState<Format>('json');
  const [toFormat, setToFormat] = useState<Format>('yaml');
  const [warnings, setWarnings] = useState<string[]>([]);
  const [error, setError] = useState('');
  const [minify, setMinify] = useState(false);
  const [preserveComments, setPreserveComments] = useState(true);
  const [wasmLoaded, setWasmLoaded] = useState(false);
  const [version, setVersion] = useState('');
  
  const outputRef = useRef<HTMLPreElement>(null);

  // Get current format state
  const currentState = formatStates[activeFormat];
  const hasChanges = currentState.input !== currentState.lastConverted;

  // Detect OS for keyboard shortcut
  const isMac = typeof navigator !== 'undefined' && navigator.platform.toUpperCase().indexOf('MAC') >= 0;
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

  // Auto-convert when output format changes
  useEffect(() => {
    if (wasmLoaded && currentState.lastConverted) {
      handleConvert();
    }
  }, [toFormat]);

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
  }, [activeFormat, toFormat, minify, preserveComments, wasmLoaded, formatStates]);

  // Syntax highlight output
  useEffect(() => {
    if (currentState.output && outputRef.current) {
      Prism.highlightElement(outputRef.current);
    }
  }, [currentState.output, toFormat]);

  const handleConvert = () => {
    if (!wasmLoaded || !wasmModule) {
      setError('WASM module not loaded yet');
      return;
    }

    try {
      setError('');
      setWarnings([]);

      const result: ConversionResult = wasmModule.oto_convert(
        currentState.input,
        activeFormat,
        toFormat,
        minify,
        !preserveComments
      );

      // Update the current format's state
      setFormatStates(prev => ({
        ...prev,
        [activeFormat]: {
          ...prev[activeFormat],
          lastConverted: currentState.input,
          output: result.output
        }
      }));
      
      if (result.warnings && result.warnings.length > 0) {
        setWarnings(result.warnings);
      }
    } catch (err: any) {
      setError(err.toString());
    }
  };

  const updateInput = (value: string) => {
    setFormatStates(prev => ({
      ...prev,
      [activeFormat]: {
        ...prev[activeFormat],
        input: value
      }
    }));
  };

  const copyOutput = () => {
    navigator.clipboard.writeText(currentState.output);
  };

  const getFormatLanguage = (format: Format): string => {
    if (format === 'xml') return 'markup';
    return format;
  };

  const getFormatLabel = (format: Format): string => {
    return format.toUpperCase();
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
                className={activeFormat === 'json' ? 'active' : ''}
                onClick={() => setActiveFormat('json')}
              >
                JSON
              </button>
              <button
                className={activeFormat === 'yaml' ? 'active' : ''}
                onClick={() => setActiveFormat('yaml')}
              >
                YAML
              </button>
              <button
                className={activeFormat === 'xml' ? 'active' : ''}
                onClick={() => setActiveFormat('xml')}
              >
                XML
              </button>
            </div>
          </div>

          <div className="editor-body">
            <div className="line-numbers">
              {currentState.input.split('\n').map((_, i) => (
                <div key={i} className="line-number">{i + 1}</div>
              ))}
            </div>
            <textarea
              value={currentState.input}
              onInput={(e) => updateInput((e.target as HTMLTextAreaElement).value)}
              placeholder={`Enter your ${getFormatLabel(activeFormat)} here...`}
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
            <div className="header-content">
              <div className="from-label">From {getFormatLabel(activeFormat)}</div>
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
            </div>
            {currentState.output && (
              <button onClick={copyOutput} className="btn-copy" title="Copy to clipboard">
                📋 Copy
              </button>
            )}
          </div>

          <div className="editor-body output-body">
            {currentState.output ? (
              <pre className="output-content">
                <code ref={outputRef} className={`language-${getFormatLanguage(toFormat)}`}>
                  {currentState.output}
                </code>
              </pre>
            ) : (
              <div className="output-placeholder">
                Click Convert or press {shortcutText} to see output...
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
