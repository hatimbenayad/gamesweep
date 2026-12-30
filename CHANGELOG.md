# Changelog

All notable changes to **GameSweep** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-30

### Added
- **Broader Launcher & Repack Support:** Auto-detection for **DODI-Repacks**, **FitGirl Repacks**, **Xbox / PC Game Pass (`XboxGames`)**, **EA App**, **Ubisoft Connect**, and **Battle.net**, with **Windows Uninstall Registry** cross-referencing so active registered installs stay unchecked by default.
- **Opt-In GPU & Crash Caches:** Toggleable scanning for NVIDIA `DXCache`/`GLCache`, AMD `DxCache`, Windows `CrashDumps`, Unreal `DerivedDataCache`, and Linux `mesa_shader_cache`.
- **Duplicate Redistributables:** New `Redistributables` category flagging redundant `_CommonRedist`, `_Redist`, `DirectX`, and `vcredist` subfolders inside game libraries without touching the parent game.
- **First-Time Onboarding Guide:** Skippable 4-step walkthrough modal with persistent completion state (`onboarding.json`) and a **Guide** header button.
- **Steam Deck / Keyboard Navigation:** Arrow-key (`↑/↓`), `Space` (select), and `Enter` (expand) navigation in `CandidateList`.
- **GitHub Actions CI & Auto-Releases:** Automated Windows + Linux/SteamOS CI (`.github/workflows/ci.yml`) and `v*` tag release builds (`.github/workflows/release.yml`).

## [0.1.0] - 2026-12-30

First public release of **GameSweep** — a 100% local-first visual storage and leftover cleaner for PC and SteamOS / Steam Deck gamers.

### Added
- **Multi-Launcher Auto-Scanner (`src/core/scanner.rs`, `src/core/launchers.rs`, `src/core/vdf.rs`):**
  - Auto-detects Steam libraries via `libraryfolders.vdf`, cross-referencing `appmanifest_*.acf` across all libraries so shared SSD `shadercache/` and `compatdata/` folders for games installed on secondary drives or SD cards are not falsely flagged.
  - Detects Epic Games (`*.item`), Heroic (`installed.json`), and GOG Galaxy (`goggame-*.info`), plus user-added custom folders.
  - Categorizes cleanup candidates into **Orphaned Game Folders**, **Leftover Mods**, **Dead Shader Caches**, and **Orphaned Compatdata**.
- **Save-File Shield & Path Guardrails (`src/core/safety.rs`):**
  - Inspects candidates for save extensions (`.sav`, `.ess`, `.skse`, `.sl2`, `.co2`, `.rpgsave`, `.save`, `.srm`, `.mcr`, `.dsv`), save directories (`saves/`, `savegames/`, `savedata/`, `save_data/`, `saved/`, `save/`), and recent modifications (within 14 days).
  - Automatically locks and excludes save-bearing candidates by default with a `Contains Save Files` badge, enforced in both the UI and backend unless explicitly unlocked.
- **Reversible Quarantine Vault & Recycle Bin Cleanup (`src/core/quarantine.rs`):**
  - Default **GameSweep Quarantine** mode moves cleaned items into a local manifest-tracked vault for **1-click Restore**, with two-step permanent **Purge**.
  - Optional **OS Recycle Bin / Trash** mode via the Rust `trash` crate.
- **Native Dioxus 0.7 Desktop + Rust/UI Interface (`src/app.rs`, `src/components/`, `src/ui/`):**
  - Dark monochrome Zinc UI powered by Dioxus 0.7 Desktop, Rust/UI primitives, and compiled Tailwind CSS v4 tokens.
  - Interactive squarified storage **Treemap** (`src/format.rs`, `src/components/treemap.rs`) with 4-category share rail and save-shield reveal.
  - Searchable, sortable **Candidate List** (`src/components/candidate_list.rs`) with per-row metadata expansion and Save-File Shield unlock/re-lock controls.
  - Cleanup **Confirmation Dialog**, slide-over **Quarantine Vault Sheet**, native folder picker (`rfd`), and animated live **Space Reclaimed** session counter.
