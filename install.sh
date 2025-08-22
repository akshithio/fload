#!/bin/bash
set -e

echo "🚀 Installing fload..."

if ! command -v cargo &> /dev/null; then
    echo "❌ Error: Rust/Cargo is not installed."
    echo "Please install Rust from https://rustup.rs/ and try again."
    exit 1
fi

echo "🔨 Building fload..."
cargo build --release

if [ ! -f "target/release/fload" ]; then
    echo "❌ Error: Build failed. Please check the output above."
    exit 1
fi

if [ -d "$HOME/.local/bin" ]; then
    INSTALL_DIR="$HOME/.local/bin"
elif [ -d "$HOME/bin" ]; then
    INSTALL_DIR="$HOME/bin"
else
    echo "📁 Creating ~/.local/bin directory..."
    mkdir -p "$HOME/.local/bin"
    INSTALL_DIR="$HOME/.local/bin"
fi

echo "📦 Installing to $INSTALL_DIR..."
cp target/release/fload "$INSTALL_DIR/"
chmod +x "$INSTALL_DIR/fload"

if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo ""
    echo "⚠️  Warning: $INSTALL_DIR is not in your PATH."
    echo "Add the following line to your shell configuration file:"
    echo ""
    if [[ "$SHELL" == *"zsh"* ]]; then
        echo "echo 'export PATH=\"$INSTALL_DIR:\$PATH\"' >> ~/.zshrc"
        echo "source ~/.zshrc"
    elif [[ "$SHELL" == *"bash"* ]]; then
        echo "echo 'export PATH=\"$INSTALL_DIR:\$PATH\"' >> ~/.bashrc"
        echo "source ~/.bashrc"
    else
        echo "export PATH=\"$INSTALL_DIR:\$PATH\""
    fi
    echo ""
fi

if command -v fload &> /dev/null; then
    echo "✅ fload installed successfully!"
    echo ""
    echo "Usage examples:"
    echo "  fload Inter                    # Load Inter font family"
    echo "  fload \"Source Code Pro\" -v    # Load with verbose output"
    echo "  fload Roboto --help           # Show help"
    echo ""
    echo "Run 'fload --help' for more information."
else
    echo "⚠️  Installation complete, but fload is not in PATH."
    echo "You can run it directly from: $INSTALL_DIR/fload"
fi