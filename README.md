# No Survivors

**[Play in your browser](https://potable-anarchy.github.io/No-Survivors/)** · [Level editor](https://potable-anarchy.github.io/No-Survivors/editor.html) · [Run on desktop](#run-on-desktop) · [Release notes](CHANGELOG.md)

One hit ends your run. Clear the guards before the clock runs out, break through cover, and search the furniture for keys and extra time. The desktop game and browser version share the same Rust simulation and pixel renderer.

[![No Survivors mission select with the six original maps and Random](docs/mission-select.png)](https://potable-anarchy.github.io/No-Survivors/)

## First run

Start with **Tutorial** and follow the signs to the final room. Release the mouse button between shots to refill your ammo. Each clock pickup adds 15 seconds. For a short first combat mission, try **Hotel**.

| Mission | Guards | Starting time | Goal |
| --- | ---: | ---: | --- |
| Tutorial | 18 | 6:40 | Reach the final sign |
| Alley | 65 | 1:00 | Clear all guards |
| Hotel | 6 | 1:00 | Clear all guards |
| Maze | 53 | 1:00 | Clear all guards |
| Diner | 41 | 1:00 | Clear all guards |
| Big Run | 0 | 1:00 | Practice movement and explore until time expires |
| Random | 3–10 | 1:00 | Clear all guards in a generated layout |

### Random missions

Choose **Random** at the bottom of mission select. Each map has four to seven rooms. You start out of sight of the guards, with a pickup nearby. Every room is reachable through ordinary doors. Some walls offer breakable shortcuts.

Press **R** to retry the same map or **N** for a fresh one. You can also choose **New Map** while paused or on the results screen. The clock and victory conditions work just like the other combat missions. Advancing is manual.

The number in the top right is the map's **seed**. Copy the browser URL during a run to share the layout, or use the same number on desktop and in the editor. Try [seed 42 in your browser](https://potable-anarchy.github.io/No-Survivors/?seed=42) or run the following command from the repository root.

```sh
cargo run --release --locked -- --seed 42
```

Seeds range from 0 to 4294967295. To keep a layout across future changes to the generator, export it from the editor.

### Controls

| Action | Keyboard and mouse |
| --- | --- |
| Select a mission | Click, or use ↑ / ↓ and Enter |
| Move | WASD or arrow keys |
| Aim and fire | Move the mouse and hold left click |
| Pause or resume | P |
| Restart the current map | R |
| Generate a new map in Random | N |
| Return to mission select | Esc |
| Mute or unmute | M |
| Toggle fullscreen | F |

On a touchscreen, drag on the left to move and on the right to aim and fire. Lift your right thumb to recharge. The web game pauses when the tab loses focus.

## Make a level

1. Open the [level editor](https://potable-anarchy.github.io/No-Survivors/editor.html). Choose an existing map and click **Load**, or click **Generate** with an optional seed. Leave the seed blank for a new layout each time.
2. Choose a layer and tile. Click or drag to paint. Keep one player start on an open floor tile. To connect two teleporters, give them the same unique pair name.
3. Click **Test** to play a snapshot in a new tab. Allow pop-ups if the tab doesn't open. Return to the editor and test again after each change.
4. Click **Export** to download your JSON file before leaving the page. The public editor keeps changes in the current tab only.

Use **P** to paint, **E** to erase, **I** or right-click to pick a tile, and **R** to rotate it. Scroll to zoom. Hold Shift or Space while dragging to pan.

## Run on desktop

From the repository root, use current stable Rust and Python 3.9 or later. On Debian or Ubuntu, install `libasound2-dev` for native audio.

```sh
cargo run --release --locked
```

The executable includes the maps, sprites and audio for offline play. To open a particular map, pass its original Fusion array or an exported JSON file as the first argument.

```sh
cargo run --release --locked -- "levels/Tutorial Level.arr"
cargo run --release --locked -- "browser/public/assets/levels/hotel.json"
```

### Package a Mac app

```sh
cargo build --release --locked
./tools/package-mac.sh
```

Open `target/No Survivors.app` in Finder. The script creates an ad hoc signed bundle for the build machine's architecture. You can move it out of `target/` to keep it across clean builds.

## Run the web app locally

Install Node.js 20 or later alongside Rust and Python. Run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
npm --prefix browser ci
npm --prefix browser run dev
```

Vite serves the game at `/` and the editor at `/editor.html`. After editing Rust or a bundled level, run `npm --prefix browser run wasm` and refresh the game. **Test** in the editor previews an unsaved map immediately.

For bundled maps the development server also offers **Save**, which replaces the selected JSON file in `browser/public/assets/levels/`. The original `.arr` stays untouched. Use **Export** for generated maps and custom edits. The parity test fails if a bundled JSON map differs from its original.

### Test and publish

```sh
cargo test --locked
python3 -B -m unittest discover -s tools -p 'test_*.py'
npm --prefix browser test
npm --prefix browser run build
npm --prefix browser run preview
```

The build writes the static site to `browser/dist/`. The [Pages workflow](.github/workflows/deploy.yml) tests and publishes that directory on pushes to `main`. Check [deployment status](https://github.com/potable-anarchy/No-Survivors/actions/workflows/deploy.yml) if the live game hasn't updated.

### Where the game data comes from

- Native builds read [the original Fusion arrays](levels/). WebAssembly embeds [the JSON conversions](browser/public/assets/levels/). Tests compare every placement, rotation and text field.
- Run `python3 tools/convert_levels.py` to regenerate all six browser maps. This overwrites any local edits to those JSON files.
- [The asset extractor](tools/extract_game.py) reads the compiled Fusion data in `editor/GameOffEditor.dat` at build time. It recovers the gameplay sprites, their rotation points and 16 sound effects.

## Credits and history

Created by **Ryan Elwood, Brad Dougherty, James Lamping and Michael Yon-Stark**.

[Original design document](docs/original-design.md) · [Game manual](Game%20Manual.pdf) · [Fusion project](source/NoSurvivors.mfa) · [Earlier Phaser version](https://potable-anarchy.github.io/No-Survivors/phaser.html)
