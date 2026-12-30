# GameSweep

> Visual storage & leftover cleaner for PC and Steam Deck. Safely find and reclaim gigabytes of orphaned game folders, leftover mods, dead shader caches, and abandoned Proton prefixes — without touching a single save file.

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](./LICENSE)
[![Dioxus 0.7 Desktop](https://img.shields.io/badge/Dioxus-0.7%20Desktop-EB672B)](https://dioxuslabs.com/)
[![Rust/UI](https://img.shields.io/badge/Rust%2FUI-Components-8b5cf6)](https://rust-ui.com/)
[![Backend: Rust](https://img.shields.io/badge/Backend-Rust-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tailwind CSS v4](https://img.shields.io/badge/Tailwind%20CSS-v4-38BDF8?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%C2%B7%20Linux%20%C2%B7%20SteamOS%20%2F%20Steam%20Deck-5c7cfa)](#supported-launchers--paths)

---

## 15-Second Demo

<!-- Replace assets/demo.gif with a real 15-second recording: scan → treemap → Save-File Shield → clean → 1-click Restore -->
<p align="center">
  <a href="assets/demo.gif">
    <img src="assets/demo.gif" alt="GameSweep demo: scan, inspect treemap, Save-File Shield, clean, and 1-click restore" width="900" />
  </a>
</p>

<!-- Optional video placeholder (use instead of / alongside the GIF):
<p align="center">
  <video src="assets/demo.mp4" width="900" controls muted playsinline>
    Demo: scan → treemap → Save-File Shield → clean → 1-click Restore
  </video>
</p>
-->

> **Drop your recording at `assets/demo.gif`** (or `assets/demo.mp4`) to show the full flow: **scan → treemap → Save-File Shield → clean → 1-click Restore**.

---

## Why GameSweep? (Safety-First Architecture)

GameSweep is built around one rule: **reclaim space without risking progress**.

- **100% local-first.** No telemetry, no cloud APIs, no external runtime dependencies. Scans and cleanup run entirely on your machine.
- **Save-File Shield.** Every candidate folder is inspected before cleanup. GameSweep looks for save extensions (`.sav`, `.ess`, `.skse`, `.sl2`, `.co2`, `.rpgsave`, `.save`, `.srm`, `.mcr`, `.dsv`), save directories (`saves/`, `savegames/`, `savedata/`, `save_data/`, `saved/`, `save/`), and files modified within the last 14 days. Flagged items are **locked and unchecked by default**, shown with a **`Contains Save Files`** badge, and the lock is enforced in both the UI and the Rust backend (`src/core/safety.rs` + `src/core/quarantine.rs`).
- **Quarantine & Recycle Bin by default.** GameSweep never permanently `rm -rf`s files by default. Cleaned items are moved to **GameSweep Quarantine** (with atomic manifest tracking and **1-click Restore**) or to the **OS Recycle Bin / Trash** (via the Rust `trash` crate).
- **Cross-library smart.** Steam detection cross-references `libraryfolders.vdf` and `appmanifest_*.acf` across *all* detected Steam libraries, so internal SSD `shadercache/` or `compatdata/` folders for games installed on an SD card or secondary drive are not falsely flagged as orphans.

## Core Features

- **Interactive squarified treemap** to see what is actually using disk space at a glance.
- **Categorized list view** for:
  - **Orphaned Game Folders** (leftovers in game install locations with no matching manifest)
  - **Leftover Mods** (workshop/mod content no longer tied to an installed game)
  - **Dead Shader Caches** (shader caches with no matching installed title)
  - **Orphaned Compatdata** (Proton prefixes with no matching installed Steam game)
- **Save-File Shield badges & locking** so risky candidates stay out of the clean selection.
- **Animated "Space Reclaimed" counter** after cleanup.
- **Undo / Restore drawer** backed by quarantine manifests for 1-click recovery.

## Supported Launchers & Paths

| Launcher / Source | Detection | Scanned / Cross-Referenced Paths |
|---|---|---|
| **Steam** | `libraryfolders.vdf` + `appmanifest_*.acf` across detected libraries | `common/` (orphaned game folders), `workshop/content/` (leftover mods), `shadercache/` (dead shader caches), `compatdata/` (orphaned Proton prefixes) |
| **Epic Games** | `*.item` manifests | Epic install leftovers matched against installed manifests |
| **Heroic (Epic / GOG)** | `installed.json` (Heroic config) | Heroic-installed Epic and GOG titles |
| **GOG Galaxy** | `goggame-*.info` manifests | GOG install leftovers matched against installed manifests |
| **DODI-Repacks** | `DODI-Repacks` root folders (e.g. `C:\Program Files (x86)\DODI-Repacks`, `<Drive>:\DODI-Repacks`, `<Drive>:\Games\DODI-Repacks`) + Windows Uninstall Registry | Installed & leftover DODI-Repacks folders (active installs unchecked by default) |
| **FitGirl Repacks** | `FitGirl Repacks` / `FitGirl-Repacks` root folders + Windows Uninstall Registry | Installed & leftover FitGirl folders (active installs unchecked by default) |
| **Xbox / PC Game Pass** | `<Drive>:\XboxGames` (`MicrosoftGame.config` / `.gamingroot`) | Orphaned Xbox folders + redundant redistributables inside installed titles |
| **EA App / Ubisoft / Battle.net** | Standard library roots + Windows Uninstall Registry | Installed & leftover game folders (active installs unchecked by default) |
| **GPU & Crash Caches (Opt-in)** | `%LOCALAPPDATA%\NVIDIA\DXCache`, `GLCache`, `AMD\DxCache`, `CrashDumps`, Linux `~/.cache/mesa_shader_cache` | Opt-in toggle in UI (`GPU & Crash Caches`) |
| **Duplicate Redistributables** | `_CommonRedist`, `_Redist`, `DirectX`, `vcredist` inside game folders | Flagged under the `Redistributables` category without touching the parent game |
| **Custom folders** | User-added in the app | Any folder you explicitly add for scanning |

**Platforms:** Windows, Linux, and SteamOS / Steam Deck.

## Quickstart & Build from Source

GameSweep's UI is written entirely in Rust with [Dioxus 0.7 Desktop](https://dioxuslabs.com/) and [Rust/UI](https://rust-ui.com/) components, styled with [Tailwind CSS v4](https://tailwindcss.com/) compiled via the `@tailwindcss/cli` npm package and embedded into the binary.

### Prerequisites

- **Rust (stable)** via `rustup` (`rustc` + `cargo`)
- **Node.js 20+** — required for `@tailwindcss/cli` CSS compilation (`npm run css:build`)
- **Dioxus Desktop OS WebView prerequisites**
  - **Windows:** Microsoft Edge WebView2 Runtime (preinstalled on current Windows 10/11) + MSVC Build Tools (Visual Studio C++ build tools)
  - **Linux / SteamOS:** WebKit2GTK and GTK development packages (for example on Debian/Ubuntu/SteamOS: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libsoup-3.0-dev`, and `libxdo-dev` for Dioxus Desktop keyboard/mouse handling)

> See the official Dioxus Desktop getting-started guide for platform setup: https://dioxuslabs.com/learn/0.7/getting_started

### Run locally

```bash
git clone https://github.com/hatimbenayad/gamesweep.git
cd gamesweep
npm install
npm run css:build
cargo run
```

> Run `npm run css:build` after changing Tailwind classes in `.rs` files so the freshly generated `assets/tailwind.css` is embedded on rebuild.

### Build release

```bash
npm run css:build
cargo build --release
```

The release binary is produced at `target/release/gamesweep` (or `target/release/gamesweep.exe` on Windows).

### Verify changes

```bash
npm run css:build
cargo test
cargo clippy --all-targets -- -D warnings
```

## Project Structure

```text
.
├── Cargo.toml                      # Rust crate manifest (library + desktop binary)
├── package.json                    # Node scripts for Tailwind CSS v4 compilation
├── tailwind.css                    # Tailwind v4 entry file & theme tokens
├── assets/
│   └── tailwind.css                # Compiled CSS embedded via include_str!
├── src/
│   ├── main.rs                     # Thin Dioxus Desktop launcher (window size, icon)
│   ├── lib.rs                      # Library crate root and module exports
│   ├── app.rs                      # Root App component, state, and scan/clean flows
│   ├── format.rs                   # Byte/time formatting & squarified treemap layout
│   ├── components/
│   │   ├── mod.rs                  # UI feature component exports
│   │   ├── treemap.rs              # Visual Storage Breakdown treemap + category rail
│   │   ├── candidate_list.rs       # Categorized cleanup candidate list
│   │   ├── confirm_dialog.rs       # Cleanup confirmation dialog
│   │   └── quarantine_sheet.rs     # Quarantine vault sheet (Restore / Purge)
│   ├── ui/                         # Rust/UI component library (Button, Dialog, Tabs, ...)
│   └── core/
│       ├── mod.rs                  # Core backend module exports
│       ├── models.rs               # Shared data models
│       ├── vdf.rs                  # Steam VDF parsing
│       ├── safety.rs               # Save-File Shield & path safety checks
│       ├── launchers.rs            # Launcher/library discovery
│       ├── scanner.rs              # Storage scan & candidate detection
│       └── quarantine.rs           # Quarantine, restore, purge & recycle-bin cleanup
├── README.md
├── CONTRIBUTING.md
└── LICENSE
```

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](./CONTRIBUTING.md) for the GitFlow workflow, local setup, and verification commands.

- **`main`** — release branch
- **`develop`** — default integration branch
- **`feat/*` / `fix/*`** — feature and fix branches; open PRs targeting `develop`

## License

MIT © 2026 Hatim Benayad. See [LICENSE](./LICENSE).
