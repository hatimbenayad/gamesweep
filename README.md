# GameSweep

> Visual storage & leftover cleaner for PC and Steam Deck. Safely find and reclaim gigabytes of orphaned game folders, leftover mods, dead shader caches, and abandoned Proton prefixes — without touching a single save file.

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](./LICENSE)
[![Built with Tauri](https://img.shields.io/badge/Built%20with-Tauri%20v2-24C8D8?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Backend: Rust](https://img.shields.io/badge/Backend-Rust-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Frontend: React + TypeScript](https://img.shields.io/badge/Frontend-React%20%2B%20TypeScript-3178C6?logo=react&logoColor=white)](https://react.dev/)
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
- **Save-File Shield.** Every candidate folder is inspected before cleanup. GameSweep looks for save extensions (`.sav`, `.ess`, `.skse`, `.sl2`, `.co2`, `.rpgsave`, `.save`, `.srm`, `.mcr`, `.dsv`), save directories (`saves/`, `savegames/`, `savedata/`, `save_data/`, `saved/`, `save/`), and files modified within the last 14 days. Flagged items are **locked and unchecked by default**, shown with a **`Contains Save Files`** badge, and the lock is enforced in both the UI and the Rust backend (`src-tauri/src/safety.rs` + `src-tauri/src/quarantine.rs`).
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
| **Custom folders** | User-added in the app | Any folder you explicitly add for scanning |

**Platforms:** Windows, Linux, and SteamOS / Steam Deck.

## Quickstart & Build from Source

### Prerequisites

- **Node.js 20+**
- **Rust (stable)** via `rustup` (`rustc` + `cargo`)
- **Tauri v2 system prerequisites**
  - **Windows:** Microsoft Edge WebView2 Runtime + MSVC Build Tools (Visual Studio C++ build tools)
  - **Linux / SteamOS:** WebKit2GTK and appindicator development packages (for example on Debian/Ubuntu/SteamOS: `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, plus the standard Tauri Linux build dependencies)

> See the official Tauri prerequisites for your OS: https://v2.tauri.app/start/prerequisites/

### Run locally

```bash
git clone https://github.com/hatimbenayad/gamesweep.git
cd gamesweep
npm install
npm run tauri dev
```

### Build a release bundle

```bash
npm run tauri build
```

### Verify changes

```bash
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

## Project Structure

```text
.
├── src/                        # React + TypeScript frontend
│   ├── components/
│   │   ├── CandidateList.tsx   # Categorized cleanup candidate list
│   │   ├── ConfirmCleanModal.tsx
│   │   ├── QuarantinePanel.tsx # Undo / Restore drawer (quarantine)
│   │   └── Treemap.tsx         # Squarified space-usage treemap
│   ├── lib/                    # Frontend utilities
│   ├── App.tsx                 # App shell and scan/clean flow
│   ├── main.tsx                # Frontend entry point
│   ├── types.ts                # Shared UI types
│   └── index.css               # Styles
├── src-tauri/                  # Tauri v2 + Rust backend
│   ├── src/
│   │   ├── lib.rs              # Tauri command registration
│   │   ├── main.rs             # Desktop entry point
│   │   ├── scanner.rs          # Launcher detection & storage scan
│   │   ├── safety.rs           # Save-File Shield & path safety checks
│   │   ├── quarantine.rs       # Quarantine, restore, purge, recycle-bin cleanup
│   │   ├── launchers.rs        # Launcher/library discovery
│   │   ├── vdf.rs              # Steam VDF parsing
│   │   └── models.rs           # Shared data models
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── LICENSE
```

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](./CONTRIBUTING.md) for the GitFlow workflow, local setup, and verification commands.

- **`main`** — release branch
- **`develop`** — default integration branch
- **`feat/*` / `fix/*`** — feature and fix branches; open PRs targeting `develop`

## License

MIT © 2026 Hatim Benayad. See [LICENSE](./LICENSE).
