# 🐠 AquaTUI

A relaxing virtual aquarium for your terminal — or your browser. Watch fish swim, bubbles rise, and seaweed sway. Perfect for leaving on a screen for some ambient zen.

![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust)

## Try It Now

**Browser:** [**aquatui on GitHub Pages**](https://aq1027.github.io/aquatui/) — no install needed.

**Terminal:** see install instructions below.

## Features

- 7 species of fish with unique ASCII art animations (tiny, standard, fancy, puffer, angelfish, jellyfish, crab)
- Tiny fish swim in loose schools and break formation to chase food
- Jellyfish pulse upward and drift down, while crabs scuttle and rest on the sand
- Fish slow down for turns and eat when their mouths reach a pellet
- Swaying kelp gardens, branching coral and distant silhouettes around an open swimming lane
- Rolling sand banks with a castle, rocks and treasure chest
- Rising bubbles with pop splashes at the surface
- Drifting plankton, shifting rays of light and rippling highlights on the sand
- 5 color themes: Sunlit, Midnight, Tropical, Kelp Forest, Coral Reef
- Built-in clock (12h/24h toggle)
- Runs in the terminal **or** the browser from the same codebase

## Views

Press `v` to cycle through **Diorama** (a lit glass aquarium on a wooden desk),
**Glass** (just the tank and its rim), and **Immersive** (edge-to-edge water).
Press `h` to hide or restore the status bar. The water theme works in every view.

Diorama is the default at 60×18 cells or larger. Smaller screens fall back to
Glass at 32×12 or larger, then Immersive. The terminal restores your selected
view when there is room again.

## Rooms and lighting

Press `e` to cycle through **Night Desk**, **Rainy Window**, **Warm Study**
and **Sunny Window**.
This selects Diorama, which needs at least 60×18 cells. Rain slides down the
window above distant city lights. The study adds books and a potted plant when
there is enough space on the desk (80 columns or more). Sunny Window adds a
golden sun, drifting clouds and green treetops. Daylight stays on when you
switch off the aquarium lamp.

Press `l` to switch the lamp on or off in any view. The water, glass and sand
dim together while the fish stay visible. Press `p` to freeze the rain, clouds and
reflections along with the aquarium.

## Controls

| Key | Action |
|-----|--------|
| `+` / `=` | Add a fish |
| `-` | Remove a fish |
| `f` | Drop food |
| `b` | Toggle bubble generator |
| `p` | Pause / resume |
| `t` | Cycle through themes |
| `v` | Cycle aquarium views |
| `e` | Cycle rooms and select Diorama |
| `l` | Toggle aquarium lamp |
| `h` | Hide / show the status bar |
| `c` | Toggle 12h / 24h clock |
| `q` / `Esc` | Quit *(terminal only)* |

## Themes

| Theme | Vibe |
|-------|------|
| **Sunlit** | Bright aqua surface, deep navy, light rays |
| **Midnight** | Dark blues/purples, bioluminescent |
| **Tropical** | Warm turquoise/emerald, saturated |
| **Kelp Forest** | Green murky water, moody |
| **Coral Reef** | Warm blue with pink/purple tints |

Press `t` to cycle through them.

## Install & Run

### Terminal (TUI)

Requires [Rust](https://rustup.rs/) (nightly, for edition 2024).

```bash
git clone https://github.com/aq1027/aquatui.git
cd aquatui
cargo build --release
./target/release/aquatui
```

Resize your terminal window to change the tank size.

### Browser (WASM)

Requires [Rust](https://rustup.rs/) + [trunk](https://trunkrs.dev/).

```bash
# One-time setup
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Clone and serve
git clone https://github.com/aq1027/aquatui.git
cd aquatui
trunk serve
```

Then open [http://127.0.0.1:8080](http://127.0.0.1:8080) in your browser. Click the page first so it captures keyboard input.

## How It Works

The project uses Cargo **features** to build for two targets from one codebase:

| Feature | Default | What it builds |
|---------|---------|----------------|
| `tui` | Yes | Terminal app via `ratatui` + `crossterm` |
| `web` | No | Browser app via `ratzilla` (WASM) |

- `cargo build` / `cargo run` uses the `tui` feature by default.
- `trunk serve` / `trunk build` reads `Trunk.toml` which activates the `web` feature instead.
- All game logic, rendering, sprites, and themes are shared — only the entry point differs.
