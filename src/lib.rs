mod art;
mod guard;
pub mod level;
mod map;
pub mod sound;
mod weapon;

mod city;
mod font;
mod game;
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
        let game = Game::new(&level);
        self.run = Some((level, game));
        self.fraction = 0.;
        self.paused = false;
        self.fire_pending = false;
    }

    pub fn frame(&mut self, dt: f32, w: i32, h: i32, buttons: u32, mx: f32, my: f32) {
        self.screen.resize(w, h);
        let mouse = vec2(mx, my);
        let pressed = buttons & !self.previous;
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
        if pressed & MENU != 0 {
            self.run = None;
        }
        if self.run.is_none() {
            self.menu(mouse, if pressed & MENU != 0 { 0 } else { pressed });
        } else {
            let mode = self.mode();
            let (level, g) = self.run.as_mut().unwrap();
            let mid = vec2((w / 2) as f32, (h / 2) as f32);
            let aim = if self.touch && buttons & TOUCH_AIM == 0 {
                Vec2::from_angle(g.angle) * 40.
            } else if buttons & TOUCH_AIM != 0 {
                mouse
            } else {
                mouse - mid
            };
            let hit = mouse - mid;
            let button = mode >= 2 && pressed & FIRE != 0 && (12.0..34.).contains(&hit.y);
            if button && (3.0..78.).contains(&hit.x) {
                self.run = None;
                self.menu(mouse, 0);
            } else {
                let confirm = pressed & ENTER != 0 || (button && (-78.0..-3.).contains(&hit.x));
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
                self.screen.play(g, aim, mouse, self.paused, self.touch);
            }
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
