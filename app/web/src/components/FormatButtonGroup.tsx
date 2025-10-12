import type { Format } from './Editor';

interface FormatButtonGroupProps {
  selectedFormat: Format;
  onFormatChange: (format: Format) => void;
  formats?: Format[];
  disabled?: boolean;
}

export function FormatButtonGroup({ 
  selectedFormat, 
  onFormatChange,
  formats = ['json', 'yaml', 'xml'],
  disabled = false
}: FormatButtonGroupProps) {
  return (
    <div className={`format-buttons ${disabled ? 'loading' : ''}`}>
      {formats.map(format => (
        <button
          key={format}
          className={selectedFormat === format ? 'active' : ''}
          onClick={() => !disabled && onFormatChange(format)}
          disabled={disabled}
        >
          {format.toUpperCase()}
        </button>
      ))}
    </div>
  );
}

