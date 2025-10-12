interface AppHeaderProps {
  version?: string;
}

export function AppHeader({ version }: AppHeaderProps) {
  return (
    <header className="main-header">
      <h1>🔄 OTO Converter</h1>
      <p className="subtitle">
        Convert between YAML, JSON, and XML
        {version && <span className="version"> v{version}</span>}
      </p>
    </header>
  );
}

