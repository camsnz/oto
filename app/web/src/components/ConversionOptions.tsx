interface ConversionOptionsProps {
  minify: boolean;
  preserveComments: boolean;
  onMinifyChange: (value: boolean) => void;
  onPreserveCommentsChange: (value: boolean) => void;
}

export function ConversionOptions({ 
  minify, 
  preserveComments, 
  onMinifyChange, 
  onPreserveCommentsChange 
}: ConversionOptionsProps) {
  return (
    <div className="conversion-options">
      <label className="checkbox">
        <input
          type="checkbox"
          checked={minify}
          onChange={(e) => onMinifyChange((e.target as HTMLInputElement).checked)}
        />
        <span>Minify</span>
      </label>
      <label className={`checkbox ${minify ? 'disabled' : ''}`} title={minify ? 'Comments cannot be preserved with minified output' : ''}>
        <input
          type="checkbox"
          checked={preserveComments}
          onChange={(e) => onPreserveCommentsChange((e.target as HTMLInputElement).checked)}
          disabled={minify}
        />
        <span>Preserve Comments {minify && <span className="hint">(unavailable)</span>}</span>
      </label>
    </div>
  );
}

