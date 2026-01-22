#!/bin/bash
# Turing CLI Installer
# Usage: curl -fsSL https://raw.githubusercontent.com/mason0510/turing-cli/main/install.sh | sh

set -e

REPO="mason0510/turing-cli"
BINARY_NAME="turing"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

# Detect OS and architecture
detect_platform() {
    OS=$(uname -s | tr '[:upper:]' '[:lower:]')
    ARCH=$(uname -m)

    case "$OS" in
        linux)
            case "$ARCH" in
                x86_64) PLATFORM="linux-x86_64" ;;
                aarch64|arm64) PLATFORM="linux-aarch64" ;;
                *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
            esac
            ;;
        darwin)
            case "$ARCH" in
                x86_64) PLATFORM="macos-x86_64" ;;
                arm64) PLATFORM="macos-aarch64" ;;
                *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
            esac
            ;;
        *)
            echo "Unsupported OS: $OS"
            exit 1
            ;;
    esac
}

# Get latest release version
get_latest_version() {
    curl -sL "https://api.github.com/repos/$REPO/releases/latest" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/'
}

# Download and install
install() {
    detect_platform
    VERSION=$(get_latest_version)

    if [ -z "$VERSION" ]; then
        echo "Error: Could not determine latest version"
        exit 1
    fi

    DOWNLOAD_URL="https://github.com/$REPO/releases/download/$VERSION/$BINARY_NAME-$PLATFORM"

    echo "Turing CLI Installer"
    echo "===================="
    echo "Version:  $VERSION"
    echo "Platform: $PLATFORM"
    echo "Install:  $INSTALL_DIR/$BINARY_NAME"
    echo ""

    # Create install directory
    mkdir -p "$INSTALL_DIR"

    # Download binary
    echo "Downloading..."
    curl -fsSL "$DOWNLOAD_URL" -o "$INSTALL_DIR/$BINARY_NAME"
    chmod +x "$INSTALL_DIR/$BINARY_NAME"

    echo ""
    echo "Installation complete!"
    echo ""

    # Check if install dir is in PATH
    if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
        echo "Add the following to your shell profile (.bashrc, .zshrc, etc.):"
        echo ""
        echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
        echo ""
    fi

    echo "Run 'turing --help' to get started."
}

# Build from source (fallback)
build_from_source() {
    echo "Building from source..."

    if ! command -v cargo &> /dev/null; then
        echo "Error: Rust is not installed. Install from https://rustup.rs"
        exit 1
    fi

    TEMP_DIR=$(mktemp -d)
    git clone "https://github.com/$REPO.git" "$TEMP_DIR"
    cd "$TEMP_DIR"
    cargo build --release

    mkdir -p "$INSTALL_DIR"
    cp "target/release/$BINARY_NAME" "$INSTALL_DIR/"

    rm -rf "$TEMP_DIR"

    echo "Installation complete!"
}

# Main
main() {
    case "${1:-}" in
        --from-source)
            build_from_source
            ;;
        *)
            install
            ;;
    esac
}

main "$@"
