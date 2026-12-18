# 🐠 AquaTUI

A pixel-art aquarium for your terminal or browser, written in Rust. Watch tiny
fish swim in schools, jellyfish pulse through the water and crabs scuttle
across the sand. Press `f` to drop food and watch the fish break formation.

**[Open AquaTUI in your browser](https://aq1027.github.io/aquatui/)** · [Run in a terminal](#run-in-a-terminal) · [Controls](#controls)

![AquaTUI in the Warm Study with a strand of Christmas lights above the Sunlit aquarium](docs/aquatui.png)

To get this look from the default view, press `e` twice for Warm Study, `x`
once for steady lights and `h` to hide the status bar.

## Run in a terminal

Install [stable Rust](https://rustup.rs/) and use a terminal with true color
and a monospace font that supports Unicode block and box-drawing characters.

```bash
git clone https://github.com/aq1027/aquatui.git
cd aquatui
cargo run --release --locked
```

Try **80 columns by 24 rows** or larger to see the room and desk accessories.
Resize the terminal to change the tank size.

## Controls

In the browser, click inside the aquarium first to give it keyboard focus.
Resizing the browser window reloads the page and resets the tank.

| Key | Action |
| --- | --- |
| `f` | Drop food |
| `+` or `=` | Add a fish |
| `-` | Remove a fish |
| `b` | Toggle the bubble generator on the seafloor |
| `p` | Pause or resume the aquarium and room animations |
| `v` | Cycle through Diorama, Glass and Immersive views |
| `e` | Cycle rooms and select Diorama |
| `t` | Cycle underwater color themes |
| `l` | Switch the aquarium lamp on or off |
| `x` | Cycle Christmas lights from steady to flashing to off |
| `h` | Hide or show the status bar |
| `c` | Switch between 12-hour and 24-hour time |
| `q` or `Esc` | Quit the terminal app |

## Customize the aquarium

| View | What you see | Minimum size with status bar |
| --- | --- | --- |
| Diorama | A glass tank, lamp, desk and surrounding room | 60×18 |
| Glass | The tank and its rim | 32×12 |
| Immersive | Edge-to-edge water | 15×7 |

Diorama is the default. On smaller screens AquaTUI falls back to a simpler
view. The terminal restores the selected view when there is room again.

**Rooms** change the scene outside the tank. Press `e` to move from Night Desk
to Rainy Window, Warm Study and Sunny Window. Watch rain slide past distant
city lights or clouds drift over the treetops.

**Water themes** work in every view. Press `t` to cycle through Sunlit,
Midnight, Tropical, Kelp Forest and Coral Reef. Try Midnight with the lamp
off at the Rainy Window.

**Christmas lights** start off and work independently of the aquarium lamp.
Press `x` once for a steady glow. Press it again to alternate neighboring
bulbs, then chase light along the cord in both directions. A third press
removes the strand.

## Run the browser version locally

From the cloned repository, install the WebAssembly target and
[Trunk](https://trunkrs.dev/), then start the local server.

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve
```

Open [localhost on port 8080](http://127.0.0.1:8080/).

## Development and deployment

The terminal and browser share the simulation, sprites and rendering code.
Cargo defaults to the `tui` feature (Ratatui and Crossterm).
[Trunk.toml](Trunk.toml) disables the default feature and selects `web`
(Ratzilla). Build the two backends separately.

```bash
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked --no-default-features --features web --target wasm32-unknown-unknown
```

A push to `main` triggers the [GitHub Pages workflow](.github/workflows/deploy-pages.yml).
It runs `trunk build --release --public-url /aquatui/` and deploys the
contents of `dist/`. Generated files stay out of Git.
