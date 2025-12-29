# LLM Face

A Chrome extension for interacting with local LLMs via LMStudio, built with Rust and Leptos.

## 📚 Documentation

- **[Architecture & Design](docs/ARCHITECTURE.md)**: Detailed explanation of Clean Architecture layers, MVVM pattern, and project structure.
- **[Development Guide](docs/DEVELOPMENT.md)**: Setup, building, and debugging instructions.
- **[Troubleshooting](docs/TROUBLESHOOTING.md)**: Solutions for common issues (CORS, connection errors).
- **[Roadmap](docs/ROADMAP.md)**: Future features and plans.

## 🚀 Getting Started

### Prerequisites
- Rust (latest stable)
- `trunk` (WASM bundler): `cargo install trunk`
- LMStudio (running locally on port 1234)

### Development
1. Run the development server:
   ```bash
   trunk serve
   ```
2. Open `http://localhost:8080` in your browser.

### Build for Extension
1. Build release version:
   ```bash
   trunk build --release
   ```
2. Load the `dist` folder as an unpacked extension in Chrome.
