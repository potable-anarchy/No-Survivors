use crate::{
    guard::Guard,
    level::Level,
    map::{grid, overlaps, Map},
    sound::Sound,
    weapon::{Magazine, Weapon},
    Rng,
};
use glam::Vec2;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Dead,
    Timeout,
    Cleared,
    Trained,
}

pub struct Shot {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub weapon: Weapon,
    life: u32,
}

impl Shot {
    fn new(pos: Vec2, angle: f32, weapon: Weapon) -> Self {
        let stats = weapon.profile();
        Self {
            pos,
            velocity: Vec2::from_angle(angle) * stats.speed as f32,
            weapon,
            life: stats.lifetime,
        }
    }
}

pub struct Particle {
    pub pos: Vec2,
    vel: Vec2,
    pub color: u32,
    life: u32,
}

fn burst(out: &mut Vec<Particle>, rng: &mut Rng, pos: Vec2, color: u32) {
    for _ in 0..10 {
        let vel = Vec2::from_angle(rng.next_float() * std::f32::consts::TAU)
            * (0.5 + rng.next_float() * 2.);
        out.push(Particle {
            pos,
            vel,
            color,
            life: 5 + (rng.next_float() * 10.) as u32,
        });
    }
}

pub struct Game {
    pub map: Map,
    pub guards: Vec<Guard>,
    pub player: Vec2,
    pub angle: f32,
    pub moving: bool,
    speed: f32,
    direction: Vec2,
    pub gun: Magazine,
    pub flash: u32,
    pub shots: Vec<Shot>,
    pub particles: Vec<Particle>,
    pub tick: u32,
    pub remaining: u32,
    pub keys: u32,
    pub kills: usize,
    pub outcome: Option<Outcome>,
    pub message: String,
    message_time: u32,
    pub sounds: u32,
    pads: Vec<(Vec2, Vec2)>,
    pub wipe: u32,
    just_warped: bool,
    tutorial: bool,
    rng: Rng,
    effects_rng: Rng,
}

const FINISH: &str = "Congratulations, you've completed the tutorial";

impl Game {
    pub fn new(level: &Level) -> Self {
        let l = &level.layers;
        let seconds = l
            .furniture
            .iter()
            .find(|o| o.kind == "Tile_Timer")
            .and_then(|o| o.text.parse::<u32>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(60);
        let mut groups = HashMap::<&str, Vec<Vec2>>::new();
        for pad in &l.teleporters {
            if !pad.text.is_empty() {
                groups.entry(&pad.text).or_default().push(pad.pos);
            }
        }
        // Iterate in file order, independent of HashMap's seed.
        let mut pads = vec![];
        for pad in &l.teleporters {
            if let Some([a, b]) = groups.get(pad.text.as_str()).map(Vec::as_slice) {
                pads.push((pad.pos, if pad.pos == *a { *b } else { *a }));
            }
        }
        Self {
            map: Map::new(level),
            guards: l
                .enemies
                .iter()
                .map(|o| Guard::new(o.pos, o.rotation))
                .collect(),
            player: l.player[0].pos,
            angle: 0.,
            speed: 0.,
            direction: Vec2::ZERO,
            moving: false,
            gun: Magazine::new(Weapon::Pistol),
            flash: 0,
            shots: vec![],
            particles: vec![],
            tick: 0,
            remaining: seconds.saturating_mul(60),
            keys: 0,
            kills: 0,
            outcome: None,
            message: String::new(),
            message_time: 0,
            sounds: 0,
            pads,
            just_warped: false,
            wipe: 0,
            tutorial: l.messages.iter().any(|m| m.text == FINISH),
            rng: Rng::default(),
            effects_rng: Rng(12345),
        }
    }

    pub fn step(&mut self, level: &Level, motion: Vec2, aim: Vec2, trigger: bool) {
        self.sounds = 0;
        if self.outcome.is_some() {
            return;
        }
        self.tick += 1;
        self.flash = self.flash.saturating_sub(1);
        self.wipe = self.wipe.saturating_sub(1);
        self.map.close_doors(self.player, &self.guards);
        if motion != Vec2::ZERO {
            self.direction = motion.normalize();
            self.speed = (self.speed + 35.).min(150.);
        } else {
            self.speed = (self.speed - 50.).max(0.);
        }
        let next = self.map.step_player(
            self.player,
            self.direction * self.speed / 60.,
            &mut self.keys,
        );
        self.moving = self.player != next;
        self.player = next;
        if self.moving && self.tick.is_multiple_of(11) {
            self.sounds |= Sound::Step.bit();
        }
        self.triggers(level);
        if aim.length_squared() > 0.1 {
            self.angle = aim.to_angle();
        }
        if self.gun.tick(trigger && self.tick > 25, &mut self.sounds) {
            self.map.aim(self.player + aim, self.tick);
            self.flash = 3;
            let profile = self.gun.weapon.profile();
            for guard in &mut self.guards {
                guard.hear(self.player, profile.noise);
            }
            for i in 0..profile.pellets {
                let spread = if profile.pellets > 1 && i == 0 {
                    0.
                } else {
                    (self.rng.next_float() * 2. - 1.) * profile.spread
                };
                self.shots.push(Shot::new(
                    self.player,
                    self.angle + spread.to_radians(),
                    self.gun.weapon,
                ));
            }
        }
        for guard in &mut self.guards {
            if guard.tick(&mut self.map, self.player, &mut self.rng) {
                self.shots.push(Shot::new(
                    guard.pos,
                    (self.player - guard.pos).to_angle(),
                    Weapon::Enemy,
                ));
                self.sounds |= Sound::Pistol.bit();
            }
        }
        self.advance_shots();
        self.sounds |= std::mem::take(&mut self.map.sounds);
        self.remaining = self.remaining.saturating_sub(1);
        if self.outcome.is_none() {
            self.outcome = if self.tutorial && self.message == FINISH {
                Some(Outcome::Trained)
            } else if !self.tutorial && self.kills > 0 && self.kills == self.guards.len() {
                Some(Outcome::Cleared)
            } else if self.remaining == 0 {
                Some(Outcome::Timeout)
            } else {
                None
            };
        }
    }

    fn triggers(&mut self, level: &Level) {
        if self.just_warped {
            self.just_warped = self
                .pads
                .iter()
                .any(|(pad, _)| pad.distance(self.player) <= 22.);
        } else if let Some((_, dest)) = self
            .pads
            .iter()
            .find(|(pad, _)| pad.distance(self.player) < 14.5)
        {
            self.player = *dest;
            self.just_warped = true;
            self.wipe = 12;
            self.sounds |= Sound::Open.bit();
        }
        for item in self.map.collect(self.player) {
            match item {
                107 => {
                    self.keys += 1;
                    self.sounds |= Sound::Key.bit();
                }
                89 => {
                    self.remaining = self.remaining.saturating_add(15 * 60);
                    self.sounds |= Sound::Time.bit();
                }
                _ => {
                    let weapon = match item {
                        154 => Weapon::Silenced,
                        111 => Weapon::Auto,
                        129 => Weapon::Rifle,
                        113 => Weapon::Shotgun,
                        _ => continue,
                    };
                    self.gun = Magazine::new(weapon);
                    self.sounds |= Sound::Pickup.bit();
                }
            }
        }
        if let Some(sign) = level
            .layers
            .messages
            .iter()
            .find(|o| overlaps(o.pos - self.player, 13., 6.5) && !o.text.is_empty())
        {
            self.message.clone_from(&sign.text);
            self.message_time = 60;
        } else if self.map.locked {
            self.message = "KEY REQUIRED".into();
            self.message_time = 45;
        } else {
            self.message_time = self.message_time.saturating_sub(1);
            if self.message_time == 0 {
                self.message.clear();
            }
        }
    }

    fn advance_shots(&mut self) {
        self.particles.retain_mut(|p| {
            p.pos += p.vel;
            p.vel *= 0.9;
            p.life -= 1;
            p.life > 0
        });
        self.shots.retain_mut(|s| {
            // Pixel substeps keep 15 px/frame shots from skipping small guards
            // and ensure impacts occur in travel order, even through glass.
            let steps = s.weapon.profile().speed;
            let delta = s.velocity / steps as f32;
            for _ in 0..steps {
                let last = grid(s.pos);
                s.pos += delta;
                let tile = grid(s.pos);
                if tile != last {
                    let before = self.map.sounds;
                    let stop = self.map.hit(tile, s.weapon, self.tick, &mut self.rng);
                    if stop || before != self.map.sounds {
                        burst(&mut self.particles, &mut self.effects_rng, s.pos, 0xffdc83);
                    }
                    if stop {
                        return false;
                    }
                }
                if s.weapon == Weapon::Enemy {
                    if self.player.distance_squared(s.pos) < 8. * 8. {
                        self.sounds |= Sound::Hit.bit();
                        self.outcome = Some(Outcome::Dead);
                        return false;
                    }
                } else {
                    for guard in &mut self.guards {
                        if guard.alive && guard.pos.distance_squared(s.pos) < 6. * 6. {
                            guard.alive = false;
                            self.kills += 1;
                            self.sounds |= Sound::Hit.bit();
                            burst(
                                &mut self.particles,
                                &mut self.effects_rng,
                                guard.pos,
                                0xd62828,
                            );
                            if s.weapon != Weapon::Rifle {
                                return false;
                            }
                        }
                    }
                }
            }
            s.life -= 1;
            s.life > 0
        });
    }
}

#[cfg(test)]
mod tests;
