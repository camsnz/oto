import { useRef, useEffect } from 'preact/hooks';
import Prism from 'prismjs';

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
  const codeRef = useRef<HTMLElement>(null);

  // Syntax highlight for output mode
  useEffect(() => {
    if (mode === 'output' && value && codeRef.current) {
      Prism.highlightElement(codeRef.current);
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
      
      <div className="editor-body">
        {mode === 'input' && (
          <>
            <div className="line-numbers">
              {value.split('\n').map((_, i) => (
                <div key={i} className="line-number">{i + 1}</div>
              ))}
            </div>
            <textarea
              ref={textareaRef}
              value={value}
              onInput={(e) => onChange?.((e.target as HTMLTextAreaElement).value)}
              placeholder={placeholder || `Enter your ${format.toUpperCase()} here...`}
              spellcheck={false}
              className="editor-input"
            />
          </>
        )}
        
        {mode === 'output' && (
          <>
            {value ? (
              <pre className="output-content">
                <code 
                  ref={codeRef} 
                  className={`language-${getFormatLanguage(format)}`}
                >
                  {value}
                </code>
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

