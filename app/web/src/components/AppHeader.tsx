import logoFace from '../assets/logo-face.svg';
interface AppHeaderProps {
  version?: string;
}

export function AppHeader({ version }: AppHeaderProps) {
  return (
    <header className="main-header">
      <div className="logo-container">
        <img src={logoFace} alt="OTO Logo" />
      </div>
      <div className="header-text">
        <h1>
          OTO Converter
          {version && <span className="version">v{version}</span>}
        </h1>
        <h4>one-to-one conversion between <code>json</code>, <code>yaml</code>, <code>xml</code></h4>
      </div>
    </header>
  );
}

