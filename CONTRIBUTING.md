# Contributing to GameSweep

Thanks for helping make GameSweep safer and more useful.

## Branching (GitFlow)

- **`main`** is reserved for releases.
- **`develop`** is the default integration branch.
- Create work branches from `develop`:
  - `feat/<short-description>` for features
  - `fix/<short-description>` for bug fixes
- Open pull requests **into `develop`** (not `main`).

## Local development setup

### Prerequisites

- **Node.js 20+**
- **Rust (stable)** (`rustc` + `cargo`) via `rustup`
- **Tauri v2 system prerequisites** for your platform
  - **Windows:** Microsoft Edge WebView2 Runtime + MSVC Build Tools
  - **Linux / SteamOS:** WebKit2GTK and appindicator development packages (e.g. `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`) and the standard Tauri Linux dependencies
  - Reference: https://v2.tauri.app/start/prerequisites/

### Run the app

```bash
git clone https://github.com/hatimbenayad/gamesweep.git
cd gamesweep
npm install
npm run tauri dev
```

## Verification

Run the relevant checks before opening a PR:

```bash
# Frontend typecheck + production build
npm run build

# Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Rust lint (warnings as errors)
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

## Guidelines

- Keep changes focused and aligned with GameSweep's safety-first model (local-only, save-file protection, quarantine/restore by default).
- Do not weaken Save-File Shield or path-safety checks without a clear, reviewed reason.
- Match existing code style and project structure.
- Include a clear PR description with what changed, why, and how it was verified.
