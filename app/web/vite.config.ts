import { defineConfig } from 'vite'
import preact from '@preact/preset-vite'
import wasm from 'vite-plugin-wasm'
import topLevelAwait from 'vite-plugin-top-level-await'

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    preact(),
    wasm(),
    topLevelAwait()
  ],
  optimizeDeps: {
    exclude: ['oto-wasm']
  },
  server: {
    fs: {
      // Allow serving files from npm package
      allow: ['..']
    }
  }
})
