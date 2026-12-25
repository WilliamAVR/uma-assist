# Uma Assist — Grandmasters Career Planner

A pure **Rust + WebAssembly (Leptos + Trunk)** career planner for **Umamusume: Pretty Derby (Global)** matched to the **Grandmasters: Legacies Immortal** scenario, with a pure-Rust scraper for [GameTora](https://gametora.com/umamusume/races).

## Features

- **78-Turn Grandmasters Timeline** (`Y1 · Junior`, `Y2 · Classic`, `Y3 · Senior`, `Ext · Finale`) laid out as a tabbed 4×6 grid per year.
- **Turn Editor Popup**: Double-click any turn to log actions, stat deltas, energy/mood/fans, `2×` fragment toggle, Goddess Training extra fragment, GameTora race selection, and notes. Right-click or click outside to close.
- **Grandmasters Burst Engine**:
  - Locks `GUR` (T24), `WBC` (T48), `SWBC` (T72), and `Grandmasters Race` (T78) to Race-only.
  - Blocks bursts that cannot mathematically accumulate 8 fragments (fragments unlock on Turn 3).
  - Highlights the **Slot 1** and **Slot 5** critical turns with a diagonal gradient fading into the card background, adjusting dynamically for `2×` and Goddess Training bonus fragments.
  - Implements the **Slot 1 vs Slot 5 majority / 50-50** rule: shows dual-color gradients for contested bursts, `!` warning badges on wrong critical slots, `FIX` highlights on recovery turns, and locks ruined bursts.
- **Three Goddesses & Insight Board**: Tracks Insight levels, 8-slot fragment tree preview, and dynamic projected scenario race distance (`Sprint` / `Mile` / `Medium` / `Long` / `Dirt`).
- **GameTora Race Database**: 404 scraped scheduled races with search, grade/terrain/year filters, `Course` (track + exact distance), `Type / Ground` (`Sprint/Turf`, etc.), fan requirements, fan rewards, and one-click `Plan TXX`.
- **Multiple Career Plans**: Saved automatically in browser `localStorage`, with JSON export and `Full Reset`.

## Tech Stack

- **Frontend**: Rust + WASM (`leptos` `0.6` CSR, `trunk`)
- **Scraper**: Rust (`ureq` + `rustls` + `serde_json`)

## Prerequisites

- Rust (`rustup`) with `wasm32-unknown-unknown` target
- [Trunk](https://trunkrs.dev/) (`cargo install trunk` or prebuilt binary)

## Usage

### Re-scrape race data from GameTora
```bash
cargo run -p scraper
```
Updates `src/data/races.json` and `src/data/grandmasters.json` directly from GameTora's public manifest.

### Run locally
```bash
trunk serve --port 8080
```

### Build for production
```bash
trunk build --release
```
Output is written to `dist/`.
