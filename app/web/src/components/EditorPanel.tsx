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
  
  // Input panel specific
  convertButton?: {
    wasmLoaded: boolean;
    hasChanges: boolean;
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
  convertButton,
  fromFormat,
  conversionOptions
}: EditorPanelProps) {
  const getFormatLabel = (fmt: Format): string => {
    return fmt.toUpperCase();
  };

  const headerLabel = mode === 'input' 
    ? 'Input' 
    : fromFormat ? `From ${getFormatLabel(fromFormat)}` : 'Output';

  return (
    <div className={`editor-panel ${mode}-panel`}>
      <div className="editor-header">
        <div className="header-content">
          <div className="header-label">{headerLabel}</div>
          <FormatButtonGroup
            selectedFormat={format}
            onFormatChange={onFormatChange}
          />
        </div>
        {conversionOptions && (
          <ConversionOptions {...conversionOptions} />
        )}
      </div>

      <Editor
        mode={mode}
        format={format}
        value={value}
        onChange={onChange}
        onCopy={onCopy}
      />

      {convertButton && (
        <button 
          onClick={convertButton.onClick} 
          disabled={!convertButton.wasmLoaded}
          className={`btn-convert-floating ${convertButton.hasChanges ? 'has-changes' : ''}`}
          title={`Convert (${convertButton.shortcutText})`}
        >
          {convertButton.hasChanges && <span className="change-indicator">●</span>}
          {convertButton.wasmLoaded ? 'Convert' : 'Loading...'}
          <span className="shortcut">{convertButton.shortcutText}</span>
        </button>
      )}
    </div>
  );
}

