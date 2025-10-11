# Building OTO

This document describes how to build OTO from source for different platforms.

## Quick Start

### Build for your current platform

```bash
cargo build --release
```

The binary will be at `target/release/oto` (or `oto.exe` on Windows).

### Run tests

```bash
cargo test
```

## Cross-Compilation

OTO supports building for multiple platforms from a single development machine.

### Prerequisites

1. **Install Rust** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Install cross** (recommended for easy cross-compilation):
   ```bash
   cargo install cross
   ```

### Supported Targets

- **Linux x86_64**: `x86_64-unknown-linux-gnu`
- **Linux x86_64 (static)**: `x86_64-unknown-linux-musl`
- **Windows x86_64**: `x86_64-pc-windows-msvc`
- **macOS Apple Silicon**: `aarch64-apple-darwin`
- **macOS Intel**: `x86_64-apple-darwin`

### Building for Linux

#### Linux x86_64 (from any platform)

```bash
# Using cross (easiest)
cross build --release --target x86_64-unknown-linux-gnu

# Or using cargo with the target installed
rustup target add x86_64-unknown-linux-gnu
cargo build --release --target x86_64-unknown-linux-gnu
```

#### Linux x86_64 (static binary with musl)

```bash
# Using cross
cross build --release --target x86_64-unknown-linux-musl

# Or on Linux with musl-tools installed
sudo apt-get install musl-tools
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

Static binaries are useful for containers and systems without glibc.

### Building for Windows

#### Windows x86_64 (from any platform)

```bash
# Using cross (from Linux/macOS)
cross build --release --target x86_64-pc-windows-msvc

# Or on Windows with Visual Studio installed
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

**Note:** Building Windows targets from Linux/macOS is easier with `cross`.

### Building for macOS

#### macOS Apple Silicon (ARM64)

```bash
# On macOS (any architecture)
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# From Linux (requires osxcross)
cross build --release --target aarch64-apple-darwin
```

#### macOS Intel (x86_64)

```bash
# On macOS (any architecture)
rustup target add x86_64-apple-darwin
cargo build --release --target x86_64-apple-darwin

# From Linux (requires osxcross)
cross build --release --target x86_64-apple-darwin
```

### Universal Binary (macOS only)

Create a universal binary that works on both Apple Silicon and Intel Macs:

```bash
# Build for both architectures
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

# Create universal binary
lipo -create \
  target/aarch64-apple-darwin/release/oto \
  target/x86_64-apple-darwin/release/oto \
  -output target/release/oto-universal

# Verify
file target/release/oto-universal
# Should show: Mach-O universal binary with 2 architectures
```

## Platform-Specific Notes

### Linux

**Dependencies:**
- Standard C library (glibc or musl)
- No additional runtime dependencies

**Recommended:** Use `musl` target for maximum compatibility.

### Windows

**Dependencies:**
- Visual C++ Redistributable (usually already installed)
- No additional runtime dependencies

**Note:** The MSVC target produces smaller binaries and better optimization.

### macOS

**Dependencies:**
- macOS 10.7+ (Intel) or macOS 11+ (Apple Silicon)
- No additional runtime dependencies

**Code Signing:** For distribution, you may want to sign the binary:
```bash
codesign -s "Developer ID Application: Your Name" target/release/oto
```

## Build Scripts

### Build all targets (requires cross)

OTO includes automated build scripts for all platforms:
- **Unix/Linux/macOS**: `cmd/ci-build-all.sh`
- **Windows (PowerShell)**: `cmd/ci-build-all.ps1`

**Usage:**
```bash
# Build all platforms
./cmd/ci-build-all.sh

# Build specific platform
./cmd/ci-build-all.sh linux    # Linux only
./cmd/ci-build-all.sh macos    # macOS only
./cmd/ci-build-all.sh windows  # Windows only
```

**Windows (PowerShell):**
```powershell
.\cmd\ci-build-all.ps1
.\cmd\ci-build-all.ps1 -Platform linux
```

The scripts automatically:
- Build for all specified targets using `cross`
- Create distributable archives (`.tar.gz` or `.zip`)
- Generate SHA256 checksums
- Place everything in the `dist/` directory

## Troubleshooting

### "linker not found" error

Install the appropriate linker:
- **Linux**: `sudo apt-get install gcc`
- **Windows**: Install Visual Studio with C++ tools
- **macOS**: Install Xcode Command Line Tools: `xcode-select --install`

### Cross-compilation issues

Use `cross` instead of `cargo` for easier cross-compilation:
```bash
cargo install cross
cross build --release --target <target>
```

### "cannot find -lc" on musl

Install musl tools:
```bash
sudo apt-get install musl-tools
```

### macOS cross-compilation from Linux

For macOS targets from Linux, you need `osxcross`:
1. Follow instructions at https://github.com/tpoechtrager/osxcross
2. Or use `cross` which handles this automatically

### Binary size optimization

For smaller binaries, add to `Cargo.toml`:

```toml
[profile.release]
opt-level = "z"     # Optimize for size
lto = true          # Enable link-time optimization
codegen-units = 1   # Better optimization
strip = true        # Strip symbols
```

Then rebuild:
```bash
cargo build --release
```

## Continuous Integration

OTO uses GitHub Actions for automated builds and releases:

- **CI Workflow** (`.github/workflows/ci.yml`): Runs tests on every push/PR
- **Release Workflow** (`.github/workflows/release.yml`): Builds for all platforms on version tags

### Creating a Release

1. Update version in `Cargo.toml`
2. Commit and tag:
   ```bash
   git commit -am "Release v0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```
3. GitHub Actions will automatically build and create a release

## Benchmarking

Run benchmarks (if implemented):

```bash
cargo bench
```

## Documentation

Generate and view API documentation:

```bash
cargo doc --open
```

## Development

### Format code

```bash
cargo fmt
```

### Run linter

```bash
cargo clippy -- -D warnings
```

### Watch for changes

Install cargo-watch:
```bash
cargo install cargo-watch
cargo watch -x test
```

## Additional Resources

- [Rust Cross-Compilation](https://rust-lang.github.io/rustup/cross-compilation.html)
- [cross tool](https://github.com/cross-rs/cross)
- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)

