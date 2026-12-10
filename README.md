# Can This Game Run ?

A lightweight, standalone Windows Terminal User Interface (TUI) tool written in Rust to check if your PC can run Steam games—without opening a browser or running heavy Electron apps.

## Features

- **Automatic Hardware Detection:** Instantly reads your CPU, dedicated/integrated GPU (via Windows WMI), total RAM, and available storage across all active drives.
- **Direct Steam Integration:** Search any game by title and fetch official Minimum and Recommended PC requirements directly from the Steam Store API.
- **Relative Performance Scoring:** Evaluates your CPU and GPU against game requirements using an embedded hardware benchmark database (`hardware_db.json`) with smart name normalization and `OR`/`/` fallback handling.
- **Interactive Ratatui Dashboard:** Navigate search results with arrow keys, view performance percentage gauges, and compare Minimum vs. Recommended specs side by side.
- **Single-Binary Portable Executable:** Compiles down to a ~3–4 MB standalone `.exe` with zero runtime dependencies.

## Keyboard Controls

| Key | Action |
| :--- | :--- |
| `Type` + `Enter` | Search for a game on Steam |
| `↑` / `↓` | Navigate through search results |
| `Enter` *(in list)* | Fetch requirements and run compatibility analysis |
| `Tab` or `/` | Switch focus back to the search bar |
| `Esc` | Exit the application |

## Quick Start

### Option 1: Run Pre-built Executable
Download `can-this-game-run.exe` from the [Releases](../../releases) page and double-click it, or run it directly from Command Prompt / PowerShell.

### Option 2: Build from Source
Requires [Rust](https://www.rust-lang.org/tools/install) and Microsoft C++ Build Tools on Windows:

```powershell
git clone [https://github.com/SlowlyFailingSchool/can-this-game-run.git](https://github.com/SlowlyFailingSchool/can-this-game-run.git)
cd can-this-game-run
cargo build --release