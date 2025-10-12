import { useRef, useEffect } from 'preact/hooks';
import Prism from 'prismjs';
import 'prismjs/themes/prism-tomorrow.css';
import 'prismjs/components/prism-json';
import 'prismjs/components/prism-yaml';
import 'prismjs/components/prism-markup';

export type Format = 'json' | 'yaml' | 'xml';

interface EditorProps {
  mode: 'input' | 'output';
  format: Format;
  value: string;
  onChange?: (value: string) => void;
  onCopy?: () => void;
  placeholder?: string;
}

export function Editor({ mode, format, value, onChange, onCopy, placeholder }: EditorProps) {
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const highlightRef = useRef<HTMLElement>(null);

  // Syntax highlight for both input and output modes
  useEffect(() => {
    if (value && highlightRef.current) {
      highlightRef.current.textContent = value;
      Prism.highlightElement(highlightRef.current);
    }
  }, [value, format]);

  const getFormatLanguage = (fmt: Format): string => {
    if (fmt === 'xml') return 'markup';
    return fmt;
  };

  const handleCopy = () => {
    if (value) {
      navigator.clipboard.writeText(value);
      if (onCopy) onCopy();
    }
  };

  return (
    <div className={`editor ${mode}-editor`}>
      {value && (
        <button 
          className="copy-button-floating" 
          onClick={handleCopy}
          title="Copy to clipboard"
        >
          📋 Copy
        </button>
      )}
      
      <div className={`editor-body ${mode === 'output' ? 'output-body' : ''}`}>
        {mode === 'input' && (
          <>
            <textarea
              ref={textareaRef}
              value={value}
              onInput={(e) => onChange?.((e.target as HTMLTextAreaElement).value)}
              placeholder={placeholder || `Enter your ${format.toUpperCase()} here...`}
              spellcheck={false}
              className="editor-input"
            />
            <pre className="editor-highlight" aria-hidden="true">
              <code 
                ref={highlightRef}
                className={`language-${getFormatLanguage(format)}`}
              />
            </pre>
          </>
        )}
        
        {mode === 'output' && (
          <>
            {value ? (
              <pre className="output-content">
                <code 
                  ref={highlightRef}
                  className={`language-${getFormatLanguage(format)}`}
                />
              </pre>
            ) : (
              <div className="output-placeholder">
                Output will appear here after conversion...
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}

