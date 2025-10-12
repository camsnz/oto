import { Editor } from './Editor';
import type { Format } from './Editor';
import { FormatButtonGroup } from './FormatButtonGroup';
import { ConversionOptions } from './ConversionOptions';

interface EditorPanelProps {
  mode: 'input' | 'output';
  format: Format;
  value: string;
  onFormatChange: (format: Format) => void;
  onChange?: (value: string) => void;
  onCopy?: () => void;
  loading?: boolean;
  disabled?: boolean;
  
  // Input panel specific
  convertButton?: {
    enabled: boolean;
    needsConversion: boolean;
    shortcutText: string;
    onClick: () => void;
  };
  
  // Output panel specific
  fromFormat?: Format;
  conversionOptions?: {
    minify: boolean;
    preserveComments: boolean;
    onMinifyChange: (value: boolean) => void;
    onPreserveCommentsChange: (value: boolean) => void;
  };
}

export function EditorPanel({
  mode,
  format,
  value,
  onFormatChange,
  onChange,
  onCopy,
  loading,
  disabled,
  convertButton,
  fromFormat,
  conversionOptions
}: EditorPanelProps) {
  const getFormatLabel = (fmt: Format): string => {
    return fmt.toUpperCase();
  };

  const headerLabel = mode === 'input' 
    ? 'Input' 
    : fromFormat ? `From ${getFormatLabel(fromFormat)} to:` : 'Output';

  return (
    <div className={`editor-panel ${mode}-panel ${loading ? 'panel-loading' : ''}`}>
      <div className="editor-header">
        {mode === 'output' ? (
          <>
            {/* Row 1: Title and checkboxes */}
            <div className="header-row header-row-top">
              <div className="header-label">{headerLabel}</div>
              {conversionOptions && (
                <ConversionOptions {...conversionOptions} />
              )}
            </div>
            {/* Row 2: Format buttons */}
            <div className="header-row header-row-bottom">
              <FormatButtonGroup
                selectedFormat={format}
                onFormatChange={onFormatChange}
                disabled={disabled || loading}
              />
            </div>
          </>
        ) : (
          /* Input panel: single row */
          <div className="header-content">
            <div className="header-label">{headerLabel}</div>
            <FormatButtonGroup
              selectedFormat={format}
              onFormatChange={onFormatChange}
              disabled={disabled || loading}
            />
            <div className={`wasm-loading-indicator ${!loading ? 'loaded' : ''}`}>
              WASM
            </div>
          </div>

        )}
      </div>

      <Editor
        mode={mode}
        format={format}
        value={value}
        onChange={onChange}
        onCopy={onCopy}
        loading={loading}
      />

      {convertButton && (
        <button 
          onClick={convertButton.onClick} 
          disabled={!convertButton.enabled}
          className={`btn-convert-floating ${convertButton.needsConversion ? 'needs-conversion' : ''} ${!convertButton.enabled ? 'disabled' : ''}`}
          title={`Convert (${convertButton.shortcutText})`}
        >
          {convertButton.needsConversion && <span className="change-indicator">●</span>}
          Convert
          <span className="shortcut">{convertButton.shortcutText}</span>
        </button>
      )}
    </div>
  );
}

