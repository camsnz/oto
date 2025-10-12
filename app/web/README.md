# OtO: one-to-one data tool

Interactive web application for converting between `YAML`, `JSON`, and `XML` formats, powered by WebAssembly.

## Features

- 🔄 Convert between JSON, YAML, and XML
- 🟰 Aims for Transitive Conversion
  - `JSON -> YAML -> XML -> JSON` closely match original file
  - 💬 Preserve comments during conversion
- 🎨 Range of applications
  - oto cli
  - oto rust lib
  - oto npm package
    - nodejs
    - [web](https://cams.nz/app/oto) (via wasm)
- ⚡ Fast conversion powered by Rust/WASM
- ⚠️ Display warnings for unsupported features

## Development

### Prerequisites

1. **Node.js** (v18 or later recommended)
2. **Rust toolchain** with `wasm32-unknown-unknown` target
3. **wasm-pack** (`cargo install wasm-pack`)

### Vite WASM Plugins

This web app uses official Vite plugins for WASM support:

- `vite-plugin-wasm` - Handles WASM module loading
- `vite-plugin-top-level-await` - Enables async WASM initialization

These are automatically installed with `npm install`.

### Setup

```bash
# Option 1: Automated (Recommended)
cd ../..  # Go to project root
task setup  # Installs everything + builds WASM + links packages

# Option 2: Manual
# Install dependencies
cd app/npm && npm install
cd ../web && npm install

# Build WASM
cd ../npm && npm run build

# Link packages for local development
cd app/npm && npm link
cd ../web && npm link oto-wasm

# Or use Task
task install  # Install dependencies
task link     # Build WASM + link packages
```

The WASM build will generate:

- `app/npm/dist/bundler/` - For bundlers (Webpack, Vite, Parcel)
- `app/npm/dist/web/` - For direct browser use
- `app/npm/dist/node/` - For Node.js

### Run Development Server

```bash
# From app/web directory
npm run dev

# Or use Task from project root
task web:dev
```

The app will be available at `http://localhost:5173`

### Build for Production

```bash
# From app/web directory
npm run build

# Or use Task from project root
task web:build
```

Output will be in `app/web/dist/`

### Preview Production Build

```bash
# From app/web directory
npm run preview

# Or use Task from project root
task web:preview
```

## Project Structure

```
app/web/
├── src/
│   ├── app.tsx         # Main application component
│   ├── app.css         # Application styles
│   ├── main.tsx        # Entry point
│   ├── index.css       # Global styles
│   └── assets/         # Static assets
├── public/             # Public static files
├── index.html          # HTML template
├── vite.config.ts      # Vite configuration
├── tsconfig.json       # TypeScript configuration
└── package.json        # Dependencies and scripts
```

## Technology Stack

- **Preact** - Fast React alternative (3KB)
- **TypeScript** - Type-safe JavaScript
- **Vite** - Fast build tool and dev server
- **OTO WASM** - Rust-based converter compiled to WebAssembly

## Usage

1. Select source format (JSON, YAML, or XML)
2. Select target format
3. Paste or type input data
4. Click "Convert" or enable auto-convert
5. Copy output or continue editing

### Options

- **Minify**: Remove whitespace from output
- **Preserve Comments**: Maintain comments during conversion

### Example Data

Click "Load Example" to load sample data in the selected format.

## Deployment

### Static Hosting

The web app is a static site that can be deployed to:

- **Netlify**: Drag `dist/` folder or connect Git repo
- **Vercel**: Import project and set build command to `npm run build`
- **GitHub Pages**: Push `dist/` to `gh-pages` branch
- **AWS S3/CloudFront**: Upload `dist/` contents
- **Any static host**: Upload `dist/` contents

### Build Command

```bash
npm run build
```

### Environment Variables

No environment variables required. The app runs entirely client-side.

## Development Tips

### Hot Module Replacement (HMR)

Vite provides instant HMR for fast development. Changes to TypeScript and CSS files will update instantly in the browser.

### WASM Development

When making changes to the Rust code:

1. Rebuild WASM package: `task npm:build`
2. Refresh browser to reload WASM module

### Debugging

Open browser DevTools Console to see:

- WASM module initialization
- Conversion errors
- Performance metrics

### TypeScript

The project uses strict TypeScript. Run type checking:

```bash
npm run build  # Includes `tsc -b`
```

## Browser Support

- Chrome/Edge 90+
- Firefox 89+
- Safari 15+
- Opera 76+

All modern browsers with WebAssembly support.

## Performance

- WASM module size: ~200-500KB (gzipped)
- First load: WASM initialization (~50-100ms)
- Conversion time: <10ms for most documents
- Memory usage: Minimal, handled by Rust/WASM

## License

MIT OR Apache-2.0
