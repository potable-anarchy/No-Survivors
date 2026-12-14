mod art;
mod guard;
pub mod level;
mod map;
pub mod sound;
mod weapon;

mod city;
mod font;
mod game;
pub mod generator;
mod menu;
mod render;
#[cfg(target_arch = "wasm32")]
mod web;

use art::Canvas;
use game::Game;
use glam::{vec2, Vec2};
use input::*;
use level::Level;

struct Rng(u32);
impl Default for Rng {
    fn default() -> Self {
        Self(0x956a71d9)
    }
}
impl Rng {
    fn next_float(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16777216.
    }
}

pub mod input {
    pub const LEFT: u32 = 1;
    pub const RIGHT: u32 = 2;
    pub const UP: u32 = 4;
    pub const DOWN: u32 = 8;
    pub const FIRE: u32 = 16;
    pub const ENTER: u32 = 32;
    pub const MENU: u32 = 64;
    pub const RETRY: u32 = 128;
    pub const PAUSE: u32 = 256;
    pub const MUTE: u32 = 512;
    pub const FULLSCREEN: u32 = 1024;
    pub const BLUR: u32 = 2048;
    pub const TOUCH_AIM: u32 = 4096;
    pub const TOUCH: u32 = 8192;
    pub const NEW_MAP: u32 = 16384;
}

// Native uses the original arrays. Web packs the smaller JSON exports,
// checked for exact equality in level::tests.
macro_rules! mission {
    ($file:literal, $name:literal) => {{
        #[cfg(not(target_arch = "wasm32"))]
        let data = include_bytes!(concat!("../levels/", $file, ".arr"));
        #[cfg(target_arch = "wasm32")]
        let data = include_bytes!(concat!("../browser/public/assets/levels/", $file, ".json"));
        ($file, $name, data)
    }};
}

const MISSIONS: &[(&str, &str, &[u8])] = &[
    mission!("Tutorial Level", "TUTORIAL"),
    mission!("alley", "ALLEY"),
    mission!("hotel", "HOTEL"),
    mission!("maze2", "MAZE"),
    mission!("diner", "DINER"),
    mission!("Big run", "BIG RUN"),
];

fn bundled(i: usize) -> Level {
    #[cfg(not(target_arch = "wasm32"))]
    let result = Level::from_arr(MISSIONS[i].0, MISSIONS[i].2);
    #[cfg(target_arch = "wasm32")]
    let result = Level::from_json(MISSIONS[i].2);
    result.expect("Invalid bundled mission")
}

#[derive(Default)]
pub struct App {
    pub screen: Canvas,
    sky: Canvas,
    run: Option<(Level, Game)>,
    next_seed: u32,
    active_seed: Option<u32>,
    selected: usize,
    previous_mouse: Vec2,
    previous: u32,
    fire_pending: bool,
    clock: f32,
    fraction: f32,
    paused: bool,
    muted: bool,
    touch: bool,
    pub actions: u32,
    pub sounds: u32,
}

impl App {
    pub fn mode(&self) -> u32 {
        match &self.run {
            None => 0,
            Some((_, g)) if g.outcome.is_some() => 3,
            _ if self.paused => 2,
            _ => 1,
        }
    }

    pub fn start(&mut self, level: Level) {
        self.active_seed = None;
        let game = Game::new(&level);
        self.run = Some((level, game));
        self.fraction = 0.;
        self.paused = false;
        self.fire_pending = false;
    }

    pub fn set_next_seed(&mut self, seed: u32) {
        self.next_seed = seed;
    }

    pub fn new_map(&mut self) {
        let seed = self.next_seed;
        self.next_seed = seed.wrapping_add(1);
        self.start(generator::generate(seed));
        self.active_seed = Some(seed);
        self.selected = MISSIONS.len();
    }

    pub fn frame(&mut self, dt: f32, w: i32, h: i32, buttons: u32, mx: f32, my: f32) {
        self.screen.resize(w, h);
        let mouse = vec2(mx, my);
        let mut pressed = buttons & !self.previous;
        self.previous = buttons;
        self.touch = buttons & TOUCH != 0;
        self.actions = 0;
        self.sounds = 0;
        let elapsed = dt.clamp(0., 0.1) * 60.;
        self.clock += elapsed;
        if pressed & MUTE != 0 {
            self.muted = !self.muted;
        }
        if pressed & FULLSCREEN != 0 {
            self.actions |= 2;
        }
        let mid = vec2((w / 2) as f32, (h / 2) as f32);
        if self.mode() >= 2 && pressed & FIRE != 0 {
            pressed |= menu::dialog_click(mouse - mid, self.active_seed.is_some());
        }
        if pressed & MENU != 0 {
            self.run = None;
            self.active_seed = None;
        }
        if self.run.is_none() {
            self.menu(mouse, if pressed & MENU != 0 { 0 } else { pressed });
        } else {
            let fresh = self.active_seed.is_some() && pressed & NEW_MAP != 0;
            if fresh {
                self.new_map();
            }
            let mode = self.mode();
            let (level, g) = self.run.as_mut().unwrap();
            let aim = if self.touch && buttons & TOUCH_AIM == 0 {
                Vec2::from_angle(g.angle) * 40.
            } else if buttons & TOUCH_AIM != 0 {
                mouse
            } else {
                mouse - mid
            };
            if !fresh {
                let confirm = pressed & ENTER != 0;
                if pressed & RETRY != 0 || (mode == 3 && confirm) {
                    *g = Game::new(level);
                    self.paused = false;
                    self.fraction = 0.;
                    self.fire_pending = false;
                } else if buttons & BLUR != 0 || dt > 0.75 {
                    self.paused = true;
                } else if pressed & PAUSE != 0 || (mode == 2 && confirm) {
                    self.paused = !self.paused;
                } else if mode == 1 {
                    let axis = |positive, negative| {
                        (i32::from(buttons & positive != 0) - i32::from(buttons & negative != 0))
                            as f32
                    };
                    let motion = vec2(axis(RIGHT, LEFT), axis(DOWN, UP));
                    self.fire_pending |= pressed & FIRE != 0;
                    self.fraction += elapsed;
                    while self.fraction >= 1. {
                        g.step(level, motion, aim, self.fire_pending || buttons & FIRE != 0);
                        self.fire_pending = false;
                        self.sounds |= g.sounds;
                        self.fraction -= 1.;
                    }
                }
            }
            self.screen
                .play(g, aim, mouse, self.paused, self.touch, self.active_seed);
        }
        if self.muted {
            self.sounds = 0;
            self.actions |= 4;
        }
        self.previous_mouse = mouse;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_mission_retries_and_rerolls_only_on_request() {
        let mut app = App::default();
        app.set_next_seed(u32::MAX);
        let key = |app: &mut App, mask| app.frame(1. / 60., 512, 288, mask, 310., 72.);
        key(&mut app, UP);
        key(&mut app, ENTER);
        let initial = generator::generate(u32::MAX);
        assert!(app.run.as_ref().unwrap().0 == initial);
        key(&mut app, RIGHT);
        key(&mut app, RETRY);
        let (level, g) = app.run.as_ref().unwrap();
        assert!(*level == initial);
        assert_eq!((g.tick, g.remaining), (0, 3600));
        app.run.as_mut().unwrap().1.outcome = Some(game::Outcome::Cleared);
        key(&mut app, 0);
        assert_eq!(app.mode(), 3);
        assert_eq!(app.active_seed, Some(u32::MAX));
        key(&mut app, NEW_MAP);
        assert!(app.run.as_ref().unwrap().0 == generator::generate(0));
        assert_eq!(app.mode(), 1);
        key(&mut app, NEW_MAP); // Holding the key must not keep generating.
        assert_eq!(app.active_seed, Some(0));
        key(&mut app, MENU);
        key(&mut app, DOWN);
        key(&mut app, ENTER);
        key(&mut app, NEW_MAP);
        assert!(app.run.as_ref().unwrap().0 == bundled(0));
        assert_eq!(app.active_seed, None);
    }

    #[test]
    fn tutorial_motion_is_independent_of_display_refresh() {
        let mut results = vec![];
        for fps in [30, 60, 120] {
            let mut app = App::default();
            app.frame(0., 512, 288, ENTER, 360., 144.);
            for _ in 0..fps {
                app.frame(1. / fps as f32, 512, 288, UP, 360., 144.);
            }
            let (_, g) = app.run.as_ref().unwrap();
            assert_eq!(g.tick, 60);
            assert!(g.message.starts_with("Aim the cursor"));
            results.push((g.player, g.remaining, app.screen.pixels));
        }
        assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
    }

    #[test]
    fn short_click_between_ticks_fires_once_and_pause_freezes_the_run() {
        let mut app = App::default();
        app.start(bundled(0));
        let mut draw = |dt, buttons| {
            app.frame(dt, 512, 288, buttons, 360., 144.);
            let g = &app.run.as_ref().unwrap().1;
            (app.mode(), g.tick, g.gun.ammo)
        };
        for _ in 0..30 {
            draw(1. / 60., 0);
        }
        assert_eq!(draw(1. / 120., FIRE), (1, 30, 5));
        assert_eq!(draw(1. / 120., 0), (1, 31, 4));
        assert_eq!(draw(0., PAUSE), (2, 31, 4));
        assert_eq!(draw(0.1, UP | FIRE), (2, 31, 4));
        assert_eq!(draw(0., ENTER), (1, 31, 4));
        assert_eq!(draw(0., RETRY), (1, 0, 5));
    }
}
