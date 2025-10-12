import { useEffect } from 'preact/hooks';
import './app.css';
import './loading-animations.css';
import { AppHeader } from './components/AppHeader';
import { AppFooter } from './components/AppFooter';
import { MessageDisplay } from './components/MessageDisplay';
import { EditorPanel } from './components/EditorPanel';
import { Divider } from './components/Divider';
import { UsageExamples } from './components/UsageExamples';
import { useOtoConverter } from './hooks/useOtoConverter';

export function App() {
  const {
    // State
    wasmLoaded,
    version,
    error,
    
    // Active selections
    activeInputFormat,
    activeOutputFormat,
    
    // Current content
    inputContent,
    outputContent,
    warnings,
    
    // Conversion state
    needsConversion,
    
    // Options
    minify,
    preserveComments,
    
    // Actions
    updateInput,
    setActiveInputFormat,
    setActiveOutputFormat,
    setMinify,
    setPreserveComments,
    handleConvert
  } = useOtoConverter();

  // Detect OS for keyboard shortcut
  const isMac = typeof navigator !== 'undefined' && navigator.platform.toUpperCase().indexOf('MAC') >= 0;
  const shortcutText = isMac ? '⌘+Enter' : 'Ctrl+Enter';

  // Keyboard shortcut handler
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
        e.preventDefault();
        if (wasmLoaded && needsConversion) {
          handleConvert();
        }
      }
    };

    document.addEventListener('keydown', handleKeyDown);
    return () => document.removeEventListener('keydown', handleKeyDown);
  }, [wasmLoaded, needsConversion, handleConvert]);

  return (
    <div className="app">
      <AppHeader version={version} />

      <Divider />
      <UsageExamples />
      <Divider />

      <MessageDisplay type="error" message={error} />
      <MessageDisplay type="warning" items={warnings} />

      <div className="editors">
        <EditorPanel
          mode="input"
          format={activeInputFormat}
          value={inputContent}
          onFormatChange={setActiveInputFormat}
          onChange={updateInput}
          loading={!wasmLoaded}
          disabled={!wasmLoaded}
          convertButton={{
            enabled: wasmLoaded && needsConversion,
            needsConversion,
            shortcutText,
            onClick: handleConvert
          }}
        />

        <EditorPanel
          mode="output"
          format={activeOutputFormat}
          value={outputContent}
          onFormatChange={setActiveOutputFormat}
          fromFormat={activeInputFormat}
          loading={false}
          disabled={!wasmLoaded}
          conversionOptions={{
            minify,
            preserveComments,
            onMinifyChange: setMinify,
            onPreserveCommentsChange: setPreserveComments
          }}
        />
      </div>

      <AppFooter />
    </div>
  );
}

