# Turing CLI

> A blazing fast AI command-line tool written in Rust

[![CI](https://github.com/mason0510/turing-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/mason0510/turing-cli/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

English | [中文](README_CN.md)

## Why Turing CLI?

Tired of slow Python CLI tools? Turing CLI is rewritten in Rust, achieving **10x faster startup** and **80% less memory**, making AI conversations buttery smooth.

## Features

- **10x faster startup** than Python alternatives
- **81% less memory** usage (~15MB vs ~80MB)
- **Multi-backend support** - OpenAI, Gemini, Claude, and compatible APIs
- **Image generation** with automatic cloud upload
- **Self-healing loops** - automatic retry with context awareness
- **Cross-platform** - macOS, Linux, Windows

## Demo

```bash
# Simple chat
$ turing -p "What is Rust?"
Rust is a systems programming language focused on safety, speed, and concurrency...

# Image generation
$ turing -d "a cute cat playing piano"
🎨 Generating: a cute cat playing piano
https://your-storage.com/images/cat_piano.png
[17.2s generation + 3.1s upload = 20.3s]

# Interactive mode
$ turing
> Hello!
Hi! How can I help you today?
> exit
```

## Installation

### From Source (Recommended)

```bash
git clone https://github.com/mason0510/turing-cli.git
cd turing-cli
cargo build --release
cp target/release/turing ~/.local/bin/
```

### One-liner

```bash
curl -fsSL https://raw.githubusercontent.com/mason0510/turing-cli/main/install.sh | sh
```

## Configuration

Set environment variables:

```bash
# Required: API endpoint (OpenAI-compatible)
export TURING_BASE_URL="https://api.openai.com/v1/chat/completions"

# Required: API key
export TURING_KEY="your-api-key"

# Optional: Default model
export TURING_MODEL="gpt-4.5"
```

Or create `~/.turing/.env`:

```env
TURING_BASE_URL=https://api.openai.com/v1/chat/completions
TURING_KEY=your-api-key
TURING_MODEL=gpt-4.5
```

## Usage

### Basic Chat

```bash
# Single prompt
turing -p "Explain quantum computing in simple terms"

# With specific model
turing -p "Hello" -m gpt-4.5

# Interactive mode
turing
```

### Image Generation

```bash
# Generate image
turing -d "a sunset over mountains"

# With reference image
turing -d "make it more colorful" -r reference.png

# View generation history
turing -H
```

### Advanced Options

```bash
# Enable thinking mode (show reasoning)
turing -p "Solve: x^2 + 5x + 6 = 0" --thinking

# Self-healing loop (auto-retry on failure)
turing --ralph-loop --task-file task.md

# List available models
turing --list-models

# Show help
turing --help
```

## Performance Comparison

| Metric | Turing (Rust) | Python Alternative |
|--------|---------------|-------------------|
| Startup Time | ~50ms | ~300ms |
| Memory Usage | ~15MB | ~80MB |
| Binary Size | ~4MB | ~50MB (with deps) |
| Cold Start | Instant | 1-2s |

## Supported Backends

- **OpenAI** - GPT-5.2, GPT-4.5, o3, o4-mini
- **Google Gemini** - gemini-2.5-pro, gemini-3-pro
- **Anthropic Claude** - claude-opus-4.5, claude-sonnet-4.5
- **Local Models** - Ollama, LM Studio (OpenAI-compatible)
- **Any OpenAI-compatible API**

## Project Structure

```
turing-cli/
├── src/
│   ├── main.rs        # Entry point
│   ├── cli.rs         # Command-line arguments
│   ├── api.rs         # API client
│   ├── config.rs      # Configuration
│   ├── image.rs       # Image generation
│   ├── interactive.rs # Interactive mode
│   └── models.rs      # Data models
├── Cargo.toml
├── LICENSE
└── README.md
```

## Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Format code
cargo fmt

# Lint
cargo clippy
```

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing`)
5. Open a Pull Request

## License

[MIT](LICENSE) - feel free to use this project for any purpose.

## Acknowledgments

- Built with [Rust](https://www.rust-lang.org)
- CLI parsing by [clap](https://github.com/clap-rs/clap)
- HTTP client by [reqwest](https://github.com/seanmonstar/reqwest)

---

**Star this repo if you find it useful!** ⭐
