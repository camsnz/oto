interface MessageDisplayProps {
  type: 'error' | 'warning';
  message?: string;
  items?: string[];
}

export function MessageDisplay({ type, message, items }: MessageDisplayProps) {
  if (!message && (!items || items.length === 0)) {
    return null;
  }

  const icon = type === 'error' ? '❌' : '⚠️';
  const label = type === 'error' ? 'Error' : 'Warnings';

  return (
    <div className={`message ${type}`}>
      <strong>{icon} {label}:</strong>
      {message && <span> {message}</span>}
      {items && items.length > 0 && (
        <ul>
          {items.map((item, i) => (
            <li key={i}>{item}</li>
          ))}
        </ul>
      )}
    </div>
  );
}

