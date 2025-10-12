import { useState, useEffect, useCallback, useRef } from 'preact/hooks';
import './app.css';
import type { Format } from './components/Editor';
import { AppHeader } from './components/AppHeader';
import { AppFooter } from './components/AppFooter';
import { MessageDisplay } from './components/MessageDisplay';
import { EditorPanel } from './components/EditorPanel';
import { Divider } from './components/Divider';
import { UsageExamples } from './components/UsageExamples';

// WASM module will be initialized on component mount
let wasmModule: any = null;

interface ConversionResult {
  output: string;
  warnings: string[];
}

interface FormatOutputs {
  json: string;
  yaml: string;
  xml: string;
}

interface FormatState {
  input: string;
  lastConverted: Record<Format, string>; // Track last converted input per output format
  outputs: FormatOutputs;
}

const examples: Record<Format, string> = {
  json: `{
  // User profile data
  "name": "Alice",
  "age": 30,
  "hobbies": ["reading", "coding", "hiking"],
  /* Address information
     Multi-line comment example */
  "address": {
    "city": "Wellington",
    "country": "New Zealand"
  }
}`,
  yaml: `# User profile data
name: Alice
age: 30
hobbies:
  - reading
  - coding
  - hiking
# Address information
address:
  city: Wellington
  country: New Zealand`,
  xml: `<?xml version="1.0" encoding="UTF-8"?>
<!-- User profile data -->
<root>
  <name>Alice</name>
  <age>30</age>
  <hobbies type="list">
    <s>reading</s>
    <s>coding</s>
    <s>hiking</s>
  </hobbies>
  <!-- Address information -->
  <address>
    <city>Wellington</city>
    <country>New Zealand</country>
  </address>
</root>`
};

export function App() {
  // Separate state for each input format
  const [formatStates, setFormatStates] = useState<Record<Format, FormatState>>({
    json: {
      input: examples.json,
      lastConverted: { json: '', yaml: '', xml: '' },
      outputs: { json: '', yaml: '', xml: '' }
    },
    yaml: {
      input: examples.yaml,
      lastConverted: { json: '', yaml: '', xml: '' },
      outputs: { json: '', yaml: '', xml: '' }
    },
    xml: {
      input: examples.xml,
      lastConverted: { json: '', yaml: '', xml: '' },
      outputs: { json: '', yaml: '', xml: '' }
    }
  });

  const [activeFormat, setActiveFormat] = useState<Format>('json');
  const [toFormat, setToFormat] = useState<Format>('yaml');
  const [warnings, setWarnings] = useState<string[]>([]);
  const [error, setError] = useState('');
  const [minify, setMinify] = useState(false);
  const [preserveComments, setPreserveComments] = useState(true);
  const [wasmLoaded, setWasmLoaded] = useState(false);
  const [version, setVersion] = useState('');

  // Track previous values for auto-convert detection
  const prevToFormatRef = useRef<Format>(toFormat);
  const prevMinifyRef = useRef<boolean>(minify);
  const prevPreserveCommentsRef = useRef<boolean>(preserveComments);

  // Get current format state
  const currentState = formatStates[activeFormat];
  const currentOutput = currentState.outputs[toFormat];
  const hasChanges = currentState.input !== currentState.lastConverted[toFormat];

  // Detect OS for keyboard shortcut
  const isMac = typeof navigator !== 'undefined' && navigator.platform.toUpperCase().indexOf('MAC') >= 0;
  const shortcutText = isMac ? '⌘+Enter' : 'Ctrl+Enter';

  // Convert function (defined early so effects can use it)
  const handleConvert = useCallback(() => {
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

      // Update the current format's state with output for specific target format
      setFormatStates(prev => ({
        ...prev,
        [activeFormat]: {
          ...prev[activeFormat],
          lastConverted: {
            ...prev[activeFormat].lastConverted,
            [toFormat]: currentState.input
          },
          outputs: {
            ...prev[activeFormat].outputs,
            [toFormat]: result.output
          }
        }
      }));

      if (result.warnings && result.warnings.length > 0) {
        setWarnings(result.warnings);
      }
    } catch (err: any) {
      setError(err.toString());
    }
  }, [wasmLoaded, currentState.input, activeFormat, toFormat, minify, preserveComments]);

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

  // Auto-convert when output format changes (if input has changed for that format)
  useEffect(() => {
    const formatChanged = prevToFormatRef.current !== toFormat;
    prevToFormatRef.current = toFormat;

    const inputHasChanged = currentState.input !== currentState.lastConverted[toFormat];

    if (formatChanged && wasmLoaded && currentState.input.trim() && inputHasChanged) {
      handleConvert();
    }
  }, [toFormat, wasmLoaded, currentState.input, currentState.lastConverted, handleConvert]);

  // Re-convert when minify or preserveComments changes (if we already have output)
  useEffect(() => {
    const minifyChanged = prevMinifyRef.current !== minify;
    const preserveCommentsChanged = prevPreserveCommentsRef.current !== preserveComments;

    prevMinifyRef.current = minify;
    prevPreserveCommentsRef.current = preserveComments;

    const hasOutput = currentOutput.trim().length > 0;

    if ((minifyChanged || preserveCommentsChanged) && hasOutput && wasmLoaded) {
      handleConvert();
    }
  }, [minify, preserveComments, currentOutput, wasmLoaded, handleConvert]);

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
  }, [handleConvert]);

  const updateInput = (value: string) => {
    setFormatStates(prev => ({
      ...prev,
      [activeFormat]: {
        ...prev[activeFormat],
        input: value
      }
    }));
  };

  const handleInputCopy = () => {
    // Copy notification could be added here
  };

  const handleOutputCopy = () => {
    // Copy notification could be added here
  };

  return (
    <div className="app">
      <AppHeader version={version} />

      <Divider />
      <UsageExamples />
      <Divider />

      <MessageDisplay type="error" message={error} />
      <MessageDisplay type="warning" items={warnings} />

      <div className="editors">
        <EditorPanel
          mode="input"
          format={activeFormat}
          value={currentState.input}
          onFormatChange={setActiveFormat}
          onChange={updateInput}
          onCopy={handleInputCopy}
          convertButton={{
            wasmLoaded,
            hasChanges,
            shortcutText,
            onClick: handleConvert
          }}
        />

        <EditorPanel
          mode="output"
          format={toFormat}
          value={currentOutput}
          onFormatChange={setToFormat}
          onCopy={handleOutputCopy}
          fromFormat={activeFormat}
          conversionOptions={{
            minify,
            preserveComments,
            onMinifyChange: setMinify,
            onPreserveCommentsChange: setPreserveComments
          }}
        />
      </div>

      <AppFooter />
    </div>
  );
}
