import type { Format } from './Editor';

interface FormatButtonGroupProps {
  selectedFormat: Format;
  onFormatChange: (format: Format) => void;
  formats?: Format[];
}

export function FormatButtonGroup({ 
  selectedFormat, 
  onFormatChange,
  formats = ['json', 'yaml', 'xml']
}: FormatButtonGroupProps) {
  return (
    <div className="format-buttons">
      {formats.map(format => (
        <button
          key={format}
          className={selectedFormat === format ? 'active' : ''}
          onClick={() => onFormatChange(format)}
        >
          {format.toUpperCase()}
        </button>
      ))}
    </div>
  );
}

