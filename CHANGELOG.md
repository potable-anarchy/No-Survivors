# No Survivors release notes

## 2026-12-14 — Random missions

- Choose **Random** for a short map with four to seven furnished rooms, or [play seed 42](https://potable-anarchy.github.io/No-Survivors/?seed=42). You start out of sight of the guards and can reach every room without keys or breaking furniture.
- Retry with **R** or generate another layout with **N** or **New Map**. The timer, completion rules and six original levels are unchanged.
- Share a browser link or use the same seed on desktop and in the editor. **Generate** lets you edit, test and export the layout as JSON.

## 2026-12-14 — Rust desktop and WebAssembly

[Play the game](https://potable-anarchy.github.io/No-Survivors/) · [Open the editor](https://potable-anarchy.github.io/No-Survivors/editor.html) · [Desktop instructions](README.md#run-on-desktop) · [Port commit](https://github.com/potable-anarchy/No-Survivors/commit/0091b80668f80fc1d31e4372983a49319599f006)

The six original maps now run on desktop and in the browser with the same Rust game code. The browser loads WebAssembly directly from GitHub Pages. The desktop executable works offline and can open original Fusion arrays or maps exported from the browser.

![Diner at the start of a run, with the player between the tables and guards behind the counter](docs/diner.png)

### What's new

- Pick a mission from the animated skyline menu. Pause, retry or return to mission select without reloading the page.
- Finish the tutorial at the last sign or clear a combat map to see a completion screen. Big Run has no guards in the source and remains a timed practice map.
- Play with a keyboard and mouse or use the browser's two touch controls. Switching away from the web game pauses the run.
- Test an unsaved editor layout in a separate tab, then export the map as JSON for desktop play.

### Details restored from Fusion

- The renderer uses the compiled gameplay sprites and their original rotation points. Walls join according to their neighbors, windows show damage, and guard icons distinguish suspicion from an alert.
- Guards investigate noise, navigate around obstacles and lose sight behind solid cover. Players open doors, and occupied doorways stay open.
- Furniture hides pickups until the cover breaks. The level converter preserves the final object in each layer, including the tutorial timer and both pairs of stairs in Big Run.
- A fixed 60 Hz simulation keeps movement and recharge timing consistent across display refresh rates. Tests compare the tutorial at 30, 60 and 120 frames per second.

### Map notes

The tutorial starts at 6:40. Other maps start at 1:00. Clock pickups add 15 seconds, following the in-game tutorial. Hotel has three teleporter labels without matching destinations, so those pads stay inactive. Alley contains locked doors but no key pickups. The port preserves those original layouts.

See the [original design document](docs/original-design.md) for the team's early plans and the [README](README.md) for current controls, builds and tests.
