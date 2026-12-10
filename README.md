# Can This Steam Run ?

A lightweight, standalone Windows Terminal User Interface (TUI) tool written in Rust to check if your PC can run Steam games—without opening a browser or running heavy background launchers.

## Preview

![Can This Steam Run TUI](assets/banner-v0.2.0.png)

### Popups & Transparency

| Benchmark Methodology (`[?]`) | Raw Steam Store Specs (`[D]`) |
| :---: | :---: |
| <img src="assets/modal-methodology.png" width="420" alt="Benchmark Methodology Modal"> | <img src="assets/modal-raw-specs.png" width="420" alt="Raw Steam Store Specs Modal"> |

## Data Transparency & Benchmark Methodology

- **100% Live Steam Store Data:** All game search results, cover thumbnails, VR flags, and Minimum/Recommended PC hardware requirements are fetched directly in real time from the official public **Steam Store APIs** (`storesearch` and `appdetails`).
- **GPU Gaming Index:** Embedded reference scores normalized from 1080p rasterization benchmarks (**3DMark Time Spy Graphics** & **TechPowerUp Relative Performance**), calibrated separately for **Laptop/Mobile** vs. **Desktop** GPUs.
- **CPU Gaming Index:** Embedded reference scores curated from **PassMark CPU Mark** and **3DMark CPU Profile**, weighted toward gaming workloads rather than raw multi-core rendering throughput.
- **Local-Only Hardware Scan:** Your PC's CPU, GPU, RAM, and available disk space are read locally via Windows WMI and `sysinfo`. No telemetry or hardware data leaves your machine.

## Features

- **Automatic Hardware Detection:** Reads your CPU, dedicated/integrated GPU, total RAM, and available storage across all active drives.
- **Clear Percentage Comparison:** Compares your hardware against Steam requirements using straightforward percentage ratios (e.g., `190% of i5-6600k`, `86% of rx 580`) with toggleable Minimum/Recommended gauges (`M` / `R` / `Space`).
- **Micro Cover Art Preview:** Renders a compact ANSI half-block (`▀`) preview of the game's Steam Store header image directly inside the terminal.
- **Raw Specs (`D`) & Methodology (`?`) Popups:** View the unparsed Steam Store requirements side-by-side or inspect the benchmark methodology directly inside the TUI.

## Keyboard Controls

| Key | Action |
| :--- | :--- |
| `Type` + `Enter` | Search the Steam Store catalog (supports shortcuts like `gta`, `rdr2`, `cs2`) |
| `Ctrl + A` / `Ctrl + U` | Select all or clear the search input |
| `↑` / `↓` | Browse search results |
| `Enter` *(in list)* | Fetch Steam specs & cover preview |
| `M` / `R` or `Space` | Switch performance gauges between Minimum and Recommended |
| `D` | Open/close the Raw Steam Store Specs popup |
| `?` | Open/close the Data Sources & Benchmark Methodology popup |
| `Tab` or `/` | Jump back to the search box (auto-selects previous query) |
| `Esc` | Quit the application |

## Build from Source

Requires [Rust](https://www.rust-lang.org/tools/install) and Microsoft C++ Build Tools on Windows:

```powershell
git clone [https://github.com/SlowlyFailingSchool/Can-this-Steam-Run.git](https://github.com/SlowlyFailingSchool/Can-this-Steam-Run.git)
cd can-this-steam-run
cargo build --release