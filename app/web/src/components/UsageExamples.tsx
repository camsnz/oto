interface UsageExample {
  label: string;
  code: string;
}

const examples: UsageExample[] = [
  {
    label: 'CLI',
    code: 'oto convert -i input.yaml -o output.json'
  },
  {
    label: 'JavaScript',
    code: 'const yaml = oto_convert_simple(json, "json", "yaml")'
  },
  {
    label: 'Rust',
    code: 'convert(&input, ConversionOptions { from: Json, to: Yaml, .. })?'
  }
];

export function UsageExamples() {
  return (
    <div className="usage-examples">
      <div className="examples-list">
        {examples.map(({ label, code }) => (
          <div key={label} className="example-row">
            <span className="example-label">{label}</span>
            <code className="example-code">{code}</code>
          </div>
        ))}
      </div>
    </div>
  );
}

