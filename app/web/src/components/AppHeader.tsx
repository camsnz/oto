interface AppHeaderProps {
  version?: string;
}

export function AppHeader({ version }: AppHeaderProps) {
  return (
    <header className="main-header">
      <h1>OTO Converter {version && <span className="version"> v{version}</span>}</h1>
      <h4>one-to-one conversion between <code>json</code>, <code>yaml</code>, <code>xml</code></h4>
    </header>
  );
}

