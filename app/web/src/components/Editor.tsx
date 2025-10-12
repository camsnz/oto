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
  loading?: boolean;
}

export function Editor({ mode, format, value, onChange, onCopy, placeholder, loading }: EditorProps) {
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const highlightRef = useRef<HTMLElement>(null);

  // Syntax highlight for output only
  useEffect(() => {
    if (mode === 'output' && value && highlightRef.current) {
      highlightRef.current.textContent = value;
      Prism.highlightElement(highlightRef.current);
    }
  }, [value, format, mode]);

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
    <div className={`editor ${mode}-editor ${loading ? 'loading' : ''}`}>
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
          <textarea
            ref={textareaRef}
            value={value}
            onInput={(e) => onChange?.((e.target as HTMLTextAreaElement).value)}
            placeholder={placeholder || `Enter your ${format.toUpperCase()} here...`}
            spellcheck={false}
            className="editor-input"
          />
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
                {loading ? 'Loading converter...' : 'Output will appear here after conversion...'}
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}

