# **No Survivors**  

## Play No Survivors

The desktop game and web app use one Rust simulation and pixel renderer. Both include the six original maps, artwork and 16 sound effects. The design document below describes the wider concept, including features beyond the playable Fusion prototype.

### Desktop

Use a current stable Rust toolchain and Python 3.9 or later. On Debian or Ubuntu, install `libasound2-dev` for native audio. Run from the repository root.

```sh
cargo run --release --locked
```

On macOS, `./tools/package-mac.sh` packages the release build as `target/No Survivors.app`. You can move the app anywhere and play offline. The signature is local and ad hoc.

You can also open an original Fusion level or a JSON export from the web editor.

```sh
cargo run --release --locked -- "levels/Tutorial Level.arr"
cargo run --release --locked -- "browser/public/assets/levels/hotel.json"
```

### Web app and editor

Use Node 20 or later alongside Rust and Python.

```sh
rustup target add wasm32-unknown-unknown
cd browser
npm ci
npm run dev
```

Open **Level Editor**, choose a map and click **Load**. **Test** opens the current layout in a separate game tab without changing any files. **Export** downloads a JSON file. **Save** is available on the development server and overwrites the selected browser JSON. It leaves the original `.arr` untouched.

Run `npm run wasm` and refresh after changing Rust or saving a map to update the embedded browser levels. Use `npm run build` to produce the static site in `browser/dist/` and `npm run preview` to serve it. The earlier Phaser version remains available at `phaser.html`.

### Controls and goals

| Action | Input |
| --- | --- |
| Pick a mission | Click, or use ↑ and ↓ then Enter |
| Move | WASD or arrow keys |
| Aim and fire | Mouse and left click. Release to recharge |
| Pause or resume | P |
| Restart or return to menu | R or Esc |
| Mute or toggle fullscreen | M or F |

On a touch screen, drag on the left to move and on the right to aim and fire. Tap the on-screen buttons to pause, retry or leave.

Follow the signs to finish the tutorial. In Alley, Hotel, Maze and Diner, clear the guards before time runs out. Big Run has no guards in its original array and runs as timed practice. The port adds a completion screen for combat and training. A time pickup adds 15 seconds, following the tutorial text. Hotel's three unpaired teleporter labels have no destinations in the source and remain inactive.

### Sources and verification

- `source/NoSurvivors.mfa` contains the original Fusion project. The build reads `editor/GameOffEditor.dat` with `tools/extract_game.py` to recover the playable graphics, hot spots, animation references and audio. The web editor also supplies its tree sprite.
- Native builds read the bundled `levels/*.arr` arrays. WebAssembly embeds the smaller JSON exports. The parity test compares every placement, rotation and text field. Running `python3 tools/convert_levels.py` regenerates all six JSON files and replaces edits, so export custom work first.
- Gameplay advances at 60 ticks per second. Movement, collision and guard routing are Rust implementations of Fusion behavior. The original editor and Windows release are described in the design document below.

From the repository root, run the following checks after installing the web dependencies and Rust target.

```sh
cargo test --locked
python3 -B -m unittest discover -s tools -p 'test_*.py'
npm --prefix browser test
npm --prefix browser run build
```

---

## Original design document

*Created By:*
- Ryan Elwood
- Brad Dougherty
- James Lamping
- Michael Yon-Stark

---

## **Introduction**

### **Game Summary Pitch**  
_No Survivors_ is a top-down action game where players take on the role of a hardened, resourceful ex-special forces operator turned drifter. Set in a dystopian urban sprawl rife with corruption, crime, and greed, the player fights through chaotic levels, scavenging for survival while taking down black-market kingpins and dismantling their operations.

---

## **Game Overview**

### **Inspiration**  
_No Survivors_ draws inspiration from the fast-paced action of *Hotline Miami* and the strategic chaos of speed-running. The game emphasizes resourcefulness, improvisation, and gritty urban environments, setting it apart with its dynamic economy and destructible environments.

---

### **Player Experience**  
Players dive into the high-stakes, high-chaos life of a one-man war against crime. Through quick reflexes, tactical decision-making, and improvisation, they must complete missions, scavenge resources, and survive in a volatile world.

---

## **How to Play**

To run the game:
1. **Download the release** from **[this link](https://github.com/potable-anarchy/No-Survivors/releases)**.
2. Launch `GameOffEditor.exe`.
3. Click "Load" and select the level you wish to play (levels are located in the "levels" directory).
4. Click "Test" to start playing.

*Note: The game is still in pre-alpha, and the final client is not yet ready. Stay tuned for updates!*

For detailed gameplay instructions, consult the **[Game Manual](Game%20Manual.pdf)**.

---

### **Platform**  
- PC (Windows)
- Mac (Whisky)
- Linux (Wine)

---

### **Development Software**  
- **Game Engine**: Clickteam Fusion (for rapid prototyping and user-friendly level editor).  
- **Graphics**: Aseprite (for creating assets and sprite sheets).  
- **Audio**: Royalty-free tracks for sound production.  

---

### **Genre**  
Top-down action game with strategic and improvisational elements.

---

### **Target Audience**  
Players who enjoy fast-paced action games with a gritty, dystopian tone. Perfect for fans of retro aesthetics, chaotic gameplay, and strategic decision-making.

---

## **Concept**

### **Gameplay Overview**  
Players control a former special forces operator turned drifter, embarking on shadowy missions to dismantle a criminal empire. Success depends on scavenging resources, adapting to dynamic situations, and manipulating the volatile underworld economy.

---

### **Theme Interpretation ("Resourcefulness")**  
Resourcefulness is central to the game’s design. Players must scavenge weapons, adapt to their environment, and make every decision count as they navigate increasingly complex challenges.

---

## **Primary Mechanics**

### **Core Mechanics**
1. **Job Selection**  
   Players choose contracts from in-game emails. Objectives include assassination, destruction, and scavenging missions, often tied to time limits and collateral damage bonuses.

2. **Scavenging Mechanics**  
   Players must adapt to their environment by using weapons tailored to the situation. Need crowd control? Use an SMG. Prefer stealth? Equip the silenced pistol.

3. **Time-Limited Objectives**  
   Missions often impose a countdown, forcing players to act quickly and weigh risk vs. reward.

---

## **Secondary Mechanics**

1. **Destructible Environments**  
   Breakable walls, furniture, and objects create dynamic combat and exploration opportunities.  

2. **Collateral Damage Bonuses**  
   Players earn rewards for causing chaos, provided they stay within mission-specific limits.  

3. **Emergent Rivalries**  
   NPCs react dynamically to player actions, escalating missions or complicating future encounters.

---

## **Art and Audio**

### **Art Style**  
- Four-color pixel art with a gritty, retro aesthetic.  
- Minimalistic, expressive characters and chaotic, urban-inspired environments.  

### **Audio**  
- **Music**: Dark, rhythmic beats complement the game’s underground vibe.  
- **Sound Effects**: Explosions, gunfire, item pickups, and environmental destruction enhance immersion.  

---

## **Game Experience**

### **UI**  
- Simple, retro-inspired menus with clear mission details, market updates, and player stats.

### **Controls**  
- **Keyboard**: WASD for movement and mouse for aiming and shooting.  

---

## **Story**

### **Protagonist: The Saint** *(Placeholder Name)*  
A former special forces operative turned drifter, "The Saint" survives by using their military expertise to dismantle corruption and crime. Living off scavenged resources, they aim to make the world a little less broken, one mission at a time.

### **Levels**  

1. **Tutorial**  
Learn the basics of movement, aiming, and combat in this introductory level. Navigate through a simulated environment designed to prepare you for the chaos of the real missions. Practice your skills and prepare for the challenges ahead.

2. **Alley**  
Trapped in a gritty urban corner, you face a barricade swarming with agents ready to take you down. Will you charge headfirst into the chaos, sneak through the shadowy alleyways to pick off stragglers, or blow through walls to uncover hidden secrets and flank your enemies? With dynamic routes, destructible environments, and endless tactical possibilities, “Alley” challenges you to think fast, adapt, and dominate. How will you survive?

3. **Hotel**  
Crash through the front doors of this seedy hotel and face off against the desk staff and their heavily-armed “management.” Clear out the lobby of loitering goons before deciding your next move. Will you search the basement for a hidden key or head upstairs to uncover the shady dealings happening behind closed doors? With multiple floors of enemies and chaos, your mission is clear: leave no one standing. Take them ALL out.

4. **Maze**  
Enter the claustrophobic corridors of a sprawling indoor labyrinth, where every room feels like a trap. Enemies lurk around corners, waiting to ambush, while hidden keys and valuable loot tempt you deeper into the maze. Blast through walls to reveal shortcuts or uncover deadly surprises. With no clear path and danger in every direction, “Maze” challenges you to outwit your opponents, navigate the twisting halls, and fight your way to freedom. Will you conquer the chaos or become another victim of the maze?


---

## **Development Timeline**

### **Week 1: Setup**  
- Finalize core mechanics and scavenging rules.  
- Build the level editor framework.  

### **Week 2: Prototype**  
- Implement core gameplay systems, including scavenging, job selection, and basic combat.  

### **Week 3: Level Creation**  
- Design, refine, and test levels using the editor.  
- Add destructible environments and dynamic mission effects.  

### **Week 4: Polish and Submission**  
- Finalize art, sound, and gameplay balance.  
- Conduct final playtesting and submit by December 1.

---
