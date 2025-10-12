// Quick test to verify oto-wasm can be imported
try {
  const oto = await import('oto-wasm');
  console.log('✅ Import successful!');
  console.log('✅ oto_version:', oto.oto_version());
  console.log('✅ oto_convert_simple available:', typeof oto.oto_convert_simple === 'function');
  process.exit(0);
} catch (err) {
  console.error('❌ Import failed:', err.message);
  process.exit(1);
}

