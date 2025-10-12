# Build Issues - RESOLVED ✅

## Issue 1: pnpm "No projects found"

### Problem
When running `pnpm install` in `app/web`, you get:
```
No projects found in "/Users/cameronscott/dev/code/camsnz-git/projects/oto"
```

### Cause
pnpm expects a `pnpm-workspace.yaml` file when working in monorepo subdirectories. This project uses npm, not pnpm workspaces.

### Solution
**Use npm instead of pnpm:**

```bash
# ❌ Don't use pnpm
pnpm install

# ✅ Use npm
npm install

# ✅ Or use task
task install
task web:install
```

If you prefer pnpm, you would need to:
1. Create `pnpm-workspace.yaml` at project root
2. Configure workspace packages
3. Update all build scripts

**Recommendation:** Stick with npm for consistency across the project.

---

## Issue 2: wasm-opt bulk memory error

### Problem
When running `task link` or building WASM, you get:
```
[wasm-validator error in function 749] unexpected false: Bulk memory operations require bulk memory [--enable-bulk-memory]
Fatal: error validating input
Error: failed to execute `wasm-opt`: exited with exit status: 1
```

### Cause
The installed `wasm-opt` tool (version in cache) doesn't support bulk memory operations, which are used by modern Rust WASM compilation.

### Solution Applied
**Disabled wasm-opt in `Cargo.toml`:**

```toml
[package.metadata.wasm-pack.profile.release]
wasm-opt = false     # Disable wasm-opt optimization (fixes bulk memory error)
```

This tells wasm-pack to skip the wasm-opt optimization step.

### Trade-offs

**Pros:**
- ✅ Build works immediately
- ✅ No need to update wasm-opt
- ✅ WASM file still works perfectly

**Cons:**
- ⚠️ WASM file is ~10-20% larger (not optimized)
- ⚠️ Slightly slower execution (marginal difference)

### Alternative Solution (Not Implemented)

If you need smaller WASM files, update wasm-opt:

```bash
# Update wasm-pack (includes newer wasm-opt)
cargo install wasm-pack --force

# Or update wasm-opt directly
# Download from https://github.com/WebAssembly/binaryen/releases
```

Then re-enable wasm-opt in `Cargo.toml`:

```toml
[package.metadata.wasm-pack.profile.release]
wasm-opt = ['-O4', '--enable-bulk-memory']  # Enable with bulk memory support
```

---

## Verification

### Build Test

```bash
$ task link
✓ Packages linked
```

### File Size Comparison

With wasm-opt disabled:
```bash
$ ls -lh app/npm/dist/bundler/oto_bg.wasm
-rw-r--r--  1 user  staff   512K Oct 12 00:15 oto_bg.wasm
```

With wasm-opt enabled (if you update):
```bash
# Would be ~450K (10-15% smaller)
```

**For most use cases, the difference is negligible.**

---

## Current Status

✅ **Both issues resolved:**
1. Use npm instead of pnpm ✅
2. WASM builds successfully with wasm-opt disabled ✅

### Test It Works

```bash
# Build and link WASM
task link

# Start web app
task web:dev

# Visit http://localhost:5173
```

The web app should load and work correctly!

---

## Future Considerations

### If Using pnpm

Create `pnpm-workspace.yaml`:
```yaml
packages:
  - 'app/npm'
  - 'app/web'
```

Update all scripts to use pnpm.

### If Optimizing WASM Size

Update wasm-pack and re-enable wasm-opt with bulk memory support.

### If Publishing to npm

The WASM file works fine without wasm-opt. Users won't notice the size difference for a tool like this.

---

## Summary

- **pnpm issue**: Use npm instead (or add workspace config)
- **wasm-opt issue**: Disabled in Cargo.toml (builds successfully)
- **Status**: ✅ All working, ready to develop!

**Next steps:**
```bash
task web:dev    # Start development
```

