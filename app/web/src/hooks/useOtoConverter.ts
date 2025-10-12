import { useState, useEffect, useCallback, useRef } from 'preact/hooks';
import type { Format } from '../components/Editor';

interface ConversionResult {
  output: string;
  warnings: string[];
}

interface OutputState {
  content: string;
  lastConvertedVersion: number;
  warnings: string[];
}

interface InputState {
  content: string;
  changeCount: number;
  outputs: Record<Format, OutputState>;
}

interface OtoConverterState {
  // WASM state
  wasmLoaded: boolean;
  wasmModule: any;
  version: string;
  
  // Active selections
  activeInputFormat: Format;
  activeOutputFormat: Format;
  
  // Input states for each format
  inputs: Record<Format, InputState>;
  
  // Conversion options
  minify: boolean;
  preserveComments: boolean;
  
  // UI state
  error: string;
}

const DEFAULT_EXAMPLES: Record<Format, string> = {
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

const createDefaultInputState = (content: string): InputState => ({
  content,
  changeCount: 0,
  outputs: {
    json: { content: '', lastConvertedVersion: -1, warnings: [] },
    yaml: { content: '', lastConvertedVersion: -1, warnings: [] },
    xml: { content: '', lastConvertedVersion: -1, warnings: [] }
  }
});

export function useOtoConverter() {
  const [state, setState] = useState<OtoConverterState>({
    wasmLoaded: false,
    wasmModule: null,
    version: '',
    activeInputFormat: 'json',
    activeOutputFormat: 'yaml',
    inputs: {
      json: createDefaultInputState(DEFAULT_EXAMPLES.json),
      yaml: createDefaultInputState(DEFAULT_EXAMPLES.yaml),
      xml: createDefaultInputState(DEFAULT_EXAMPLES.xml)
    },
    minify: false,
    preserveComments: true,
    error: ''
  });

  // Track if we're currently converting to prevent duplicate calls
  const isConverting = useRef(false);

  // Initialize WASM
  useEffect(() => {
    async function initWasm() {
      try {
        const wasm = await import('oto-wasm');
        setState(prev => ({
          ...prev,
          wasmLoaded: true,
          wasmModule: wasm,
          version: wasm.oto_version()
        }));
        console.log('OTO WASM initialized, version:', wasm.oto_version());
      } catch (err) {
        console.error('Failed to load WASM module:', err);
        setState(prev => ({
          ...prev,
          error: `Failed to load WASM module: ${err}`
        }));
      }
    }
    initWasm();
  }, []);

  // Core conversion function
  const convert = useCallback((
    fromFormat: Format,
    toFormat: Format,
    inputContent: string,
    minify: boolean,
    preserveComments: boolean
  ): ConversionResult | null => {
    if (!state.wasmModule) return null;

    try {
      // Disable comments when minify is enabled (known limitation)
      const effectivePreserveComments = minify ? false : preserveComments;
      
      const result = state.wasmModule.oto_convert(
        inputContent,
        fromFormat,
        toFormat,
        minify,
        effectivePreserveComments
      );
      return result;
    } catch (err: any) {
      setState(prev => ({ ...prev, error: err.toString() }));
      return null;
    }
  }, [state.wasmModule]);

  // Handle conversion with change tracking
  const handleConvert = useCallback(() => {
    if (!state.wasmLoaded || isConverting.current) {
      return;
    }

    const currentInput = state.inputs[state.activeInputFormat];
    const currentOutput = currentInput.outputs[state.activeOutputFormat];

    // Only convert if there are new changes
    if (currentOutput.lastConvertedVersion >= currentInput.changeCount) {
      return;
    }

    isConverting.current = true;

    try {
      setState(prev => ({ ...prev, error: '' }));

      const result = convert(
        state.activeInputFormat,
        state.activeOutputFormat,
        currentInput.content,
        state.minify,
        state.preserveComments
      );

      if (result) {
        setState(prev => {
          const newInputs = { ...prev.inputs };
          const inputState = { ...newInputs[prev.activeInputFormat] };
          const outputs = { ...inputState.outputs };
          
          outputs[prev.activeOutputFormat] = {
            content: result.output,
            lastConvertedVersion: inputState.changeCount,
            warnings: result.warnings || []
          };

          inputState.outputs = outputs;
          newInputs[prev.activeInputFormat] = inputState;

          return { ...prev, inputs: newInputs };
        });
      }
    } finally {
      isConverting.current = false;
    }
  }, [
    state.wasmLoaded,
    state.inputs,
    state.activeInputFormat,
    state.activeOutputFormat,
    state.minify,
    state.preserveComments,
    convert
  ]);

  // Update input content and increment change count
  const updateInput = useCallback((content: string) => {
    setState(prev => {
      const newInputs = { ...prev.inputs };
      const inputState = { ...newInputs[prev.activeInputFormat] };
      
      inputState.content = content;
      inputState.changeCount += 1;
      
      newInputs[prev.activeInputFormat] = inputState;
      
      return { ...prev, inputs: newInputs };
    });
  }, [state.activeInputFormat]);

  // Change input format
  const setActiveInputFormat = useCallback((format: Format) => {
    setState(prev => ({ ...prev, activeInputFormat: format }));
  }, []);

  // Change output format
  const setActiveOutputFormat = useCallback((format: Format) => {
    setState(prev => ({ ...prev, activeOutputFormat: format }));
  }, []);

  // Toggle minify
  const setMinify = useCallback((value: boolean) => {
    setState(prev => {
      const newInputs = { ...prev.inputs };
      // Increment change count to force reconversion
      Object.keys(newInputs).forEach(key => {
        const format = key as Format;
        newInputs[format] = {
          ...newInputs[format],
          changeCount: newInputs[format].changeCount + 1
        };
      });
      return { ...prev, minify: value, inputs: newInputs };
    });
  }, []);

  // Toggle preserve comments
  const setPreserveComments = useCallback((value: boolean) => {
    setState(prev => {
      const newInputs = { ...prev.inputs };
      // Increment change count to force reconversion
      Object.keys(newInputs).forEach(key => {
        const format = key as Format;
        newInputs[format] = {
          ...newInputs[format],
          changeCount: newInputs[format].changeCount + 1
        };
      });
      return { ...prev, preserveComments: value, inputs: newInputs };
    });
  }, []);

  // Auto-convert when formats or options change
  useEffect(() => {
    if (state.wasmLoaded) {
      handleConvert();
    }
  }, [
    state.activeInputFormat,
    state.activeOutputFormat,
    state.minify,
    state.preserveComments,
    state.wasmLoaded,
    handleConvert
  ]);

  // Get current state values
  const currentInput = state.inputs[state.activeInputFormat];
  const currentOutput = currentInput.outputs[state.activeOutputFormat];
  const needsConversion = currentOutput.lastConvertedVersion < currentInput.changeCount;

  return {
    // State
    wasmLoaded: state.wasmLoaded,
    version: state.version,
    error: state.error,
    
    // Active selections
    activeInputFormat: state.activeInputFormat,
    activeOutputFormat: state.activeOutputFormat,
    
    // Current content
    inputContent: currentInput.content,
    outputContent: currentOutput.content,
    warnings: currentOutput.warnings,
    
    // Conversion state
    needsConversion,
    changeCount: currentInput.changeCount,
    lastConvertedVersion: currentOutput.lastConvertedVersion,
    
    // Options
    minify: state.minify,
    preserveComments: state.preserveComments,
    
    // Actions
    updateInput,
    setActiveInputFormat,
    setActiveOutputFormat,
    setMinify,
    setPreserveComments,
    handleConvert
  };
}

