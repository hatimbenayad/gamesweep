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

GameSweep is a pure Rust desktop app built with [Dioxus 0.7 Desktop](https://dioxuslabs.com/) and [Rust/UI](https://rust-ui.com/) components (`src/ui/`), styled with [Tailwind CSS v4](https://tailwindcss.com/).

### Prerequisites

- **Rust (stable)** (`rustc` + `cargo`) via `rustup`
- **Node.js 20+** for `@tailwindcss/cli` CSS compilation
- **Dioxus Desktop OS WebView prerequisites** for your platform
  - **Windows:** Microsoft Edge WebView2 Runtime + MSVC Build Tools
  - **Linux / SteamOS:** WebKit2GTK and GTK development packages (e.g. `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libsoup-3.0-dev`, `libxdo-dev`)
  - Reference: https://dioxuslabs.com/learn/0.7/getting_started

### Run the app

```bash
git clone https://github.com/hatimbenayad/gamesweep.git
cd gamesweep
npm install
npm run css:build
cargo run
```

`npm run css:build` compiles `tailwind.css` into `assets/tailwind.css`, which is embedded into the binary via `include_str!` and injected with `dangerous_inner_html` (no external CSS files or Node runtime are needed at runtime). Re-run it whenever you add or change Tailwind utility classes in Rust source files so Tailwind's `@source "./src/**/*.rs"` scanner picks them up.

## Verification

Run these checks before opening a PR:

```bash
# Compile Tailwind CSS v4 styles
npm run css:build

# Rust unit tests
cargo test

# Rust lint (warnings as errors)
cargo clippy --all-targets -- -D warnings
```

## Guidelines

- Keep changes focused and aligned with GameSweep's safety-first model (local-only, save-file protection, quarantine/restore by default).
- Do not weaken Save-File Shield or path-safety checks without a clear, reviewed reason.
- Match existing code style and project structure: feature components live in `src/components/`, reusable Rust/UI primitives in `src/ui/`, pure formatting/layout helpers in `src/format.rs`, and backend scanning/safety/quarantine logic in `src/core/`.
- Include a clear PR description with what changed, why, and how it was verified.
