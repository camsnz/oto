#!/bin/bash
# Build OTO WebAssembly packages
#
# Prerequisites:
#   - wasm-pack: cargo install wasm-pack
#   - Node.js and npm (for testing)
#
# Usage:
#   ./cmd/build-wasm.sh              # Build all targets to app/npm/dist/
#   ./cmd/build-wasm.sh bundler      # Build for bundler only
#   ./cmd/build-wasm.sh web          # Build for web only
#   ./cmd/build-wasm.sh node         # Build for Node.js only
#
# Note: This script now outputs to app/npm/dist/ directories.
#       Use 'cd app/npm && npm run build' for the same result.

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${BLUE}Building OTO WebAssembly packages${NC}\n"

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo -e "${RED}Error: 'wasm-pack' is not installed${NC}"
    echo "Install it with: cargo install wasm-pack"
    exit 1
fi

# Get version from Cargo.toml
VERSION=$(cargo pkgid | cut -d'#' -f2 | cut -d':' -f2)
echo -e "${BLUE}Building version: ${VERSION}${NC}\n"

# Determine which targets to build
TARGET="${1:-all}"

build_target() {
    local target_name=$1
    local target_dir=$2
    local wasm_target=$3
    
    echo -e "${BLUE}Building for ${target_name}...${NC}"
    
    if wasm-pack build \
        --target "$wasm_target" \
        --out-dir "$target_dir" \
        --features wasm \
        --release; then
        
        echo -e "${GREEN}✓ ${target_name} build successful${NC}"
        echo -e "${GREEN}  Output: ${target_dir}/${NC}\n"
        return 0
    else
        echo -e "${RED}✗ ${target_name} build failed${NC}\n"
        return 1
    fi
}

# Build for different targets
FAILED_BUILDS=()

case "$TARGET" in
    bundler)
        build_target "Bundler (webpack, rollup, parcel)" "app/npm/dist/bundler" "bundler" || FAILED_BUILDS+=("bundler")
        ;;
    web)
        build_target "Web (browser without bundler)" "app/npm/dist/web" "web" || FAILED_BUILDS+=("web")
        ;;
    node|nodejs)
        build_target "Node.js" "app/npm/dist/node" "nodejs" || FAILED_BUILDS+=("nodejs")
        ;;
    all|*)
        build_target "Bundler (webpack, rollup, parcel)" "app/npm/dist/bundler" "bundler" || FAILED_BUILDS+=("bundler")
        build_target "Web (browser without bundler)" "app/npm/dist/web" "web" || FAILED_BUILDS+=("web")
        build_target "Node.js" "app/npm/dist/node" "nodejs" || FAILED_BUILDS+=("nodejs")
        ;;
esac

# Summary
echo ""
echo -e "${BLUE}═══════════════════════════════════════${NC}"
echo -e "${BLUE}Build Summary${NC}"
echo -e "${BLUE}═══════════════════════════════════════${NC}"

if [ ${#FAILED_BUILDS[@]} -eq 0 ]; then
    echo -e "${GREEN}All builds completed successfully!${NC}"
    echo ""
    echo "Package outputs:"
    [ -d "app/npm/dist/bundler" ] && echo -e "  ${GREEN}✓${NC} app/npm/dist/bundler/  (Bundler target)"
    [ -d "app/npm/dist/web" ] && echo -e "  ${GREEN}✓${NC} app/npm/dist/web/      (Web target)"
    [ -d "app/npm/dist/node" ] && echo -e "  ${GREEN}✓${NC} app/npm/dist/node/     (Node.js target)"
    echo ""
    echo "Next steps:"
    echo "  ${YELLOW}cd app/npm && npm link${NC}           # Link npm package locally"
    echo "  ${YELLOW}cd app/web && npm run dev${NC}        # Start web app dev server"
    echo "  ${YELLOW}cd app/npm && npm publish${NC}        # Publish to npm"
    echo ""
    echo "Or use Task:"
    echo "  ${YELLOW}task web:dev${NC}                     # Start web app"
    echo "  ${YELLOW}task npm:pack${NC}                    # Create tarball"
else
    echo -e "${RED}Some builds failed:${NC}"
    for target in "${FAILED_BUILDS[@]}"; do
        echo -e "  ${RED}✗ ${target}${NC}"
    done
    exit 1
fi

