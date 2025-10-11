#!/bin/bash
# Build OTO for all supported platforms
#
# Prerequisites:
#   - cargo cross: cargo install cross
#
# Usage:
#   ./build-all.sh              # Build all targets
#   ./build-all.sh linux        # Build Linux targets only
#   ./build-all.sh macos        # Build macOS targets only
#   ./build-all.sh windows      # Build Windows targets only

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Get version from Cargo.toml
VERSION=$(cargo pkgid | cut -d'#' -f2 | cut -d':' -f2)

echo -e "${BLUE}Building OTO v${VERSION} for all platforms${NC}\n"

# Check if cross is installed
if ! command -v cross &> /dev/null; then
    echo -e "${RED}Error: 'cross' is not installed${NC}"
    echo "Install it with: cargo install cross"
    exit 1
fi

# Define targets
LINUX_TARGETS=(
    "x86_64-unknown-linux-gnu"
    "x86_64-unknown-linux-musl"
)

WINDOWS_TARGETS=(
    "x86_64-pc-windows-msvc"
)

MACOS_TARGETS=(
    "aarch64-apple-darwin"
    "x86_64-apple-darwin"
)

# Function to build a target
build_target() {
    local target=$1
    echo -e "${BLUE}Building for ${target}...${NC}"
    
    cross build --release --target "$target"
    
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ ${target} build successful${NC}\n"
    else
        echo -e "${RED}✗ ${target} build failed${NC}\n"
        return 1
    fi
}

# Function to create archive
create_archive() {
    local target=$1
    local output_dir="dist"
    
    mkdir -p "$output_dir"
    
    if [[ $target == *"windows"* ]]; then
        local archive="${output_dir}/oto-${VERSION}-${target}.zip"
        cd "target/$target/release"
        zip "../../../${archive}" oto.exe
        cd ../../..
        echo -e "${GREEN}Created: ${archive}${NC}"
    else
        local archive="${output_dir}/oto-${VERSION}-${target}.tar.gz"
        cd "target/$target/release"
        tar -czf "../../../${archive}" oto
        cd ../../..
        echo -e "${GREEN}Created: ${archive}${NC}"
    fi
}

# Parse command line argument
TARGETS_TO_BUILD=()
case "${1:-all}" in
    linux)
        TARGETS_TO_BUILD=("${LINUX_TARGETS[@]}")
        ;;
    windows)
        TARGETS_TO_BUILD=("${WINDOWS_TARGETS[@]}")
        ;;
    macos)
        TARGETS_TO_BUILD=("${MACOS_TARGETS[@]}")
        ;;
    all|*)
        TARGETS_TO_BUILD=("${LINUX_TARGETS[@]}" "${WINDOWS_TARGETS[@]}" "${MACOS_TARGETS[@]}")
        ;;
esac

# Build all selected targets
FAILED_BUILDS=()
for target in "${TARGETS_TO_BUILD[@]}"; do
    if build_target "$target"; then
        create_archive "$target"
    else
        FAILED_BUILDS+=("$target")
    fi
done

# Summary
echo ""
echo -e "${BLUE}═══════════════════════════════════════${NC}"
echo -e "${BLUE}Build Summary${NC}"
echo -e "${BLUE}═══════════════════════════════════════${NC}"

if [ ${#FAILED_BUILDS[@]} -eq 0 ]; then
    echo -e "${GREEN}All builds completed successfully!${NC}"
    echo ""
    echo "Archives created in dist/:"
    ls -lh dist/*.{tar.gz,zip} 2>/dev/null | awk '{print "  " $9 " (" $5 ")"}'
    echo ""
    echo "SHA256 checksums:"
    cd dist
    for file in *.{tar.gz,zip} 2>/dev/null; do
        if [ -f "$file" ]; then
            sha256sum "$file" > "$file.sha256"
            echo "  $(cat $file.sha256)"
        fi
    done
    cd ..
else
    echo -e "${RED}Some builds failed:${NC}"
    for target in "${FAILED_BUILDS[@]}"; do
        echo -e "  ${RED}✗ ${target}${NC}"
    done
    exit 1
fi

