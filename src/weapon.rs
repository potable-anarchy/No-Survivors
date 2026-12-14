use crate::sound::Sound;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weapon {
    Pistol,
    Silenced,
    Auto,
    Rifle,
    Shotgun,
    Enemy,
}

pub struct Profile {
    pub name: &'static str,
    pub sound: Sound,
    pub capacity: u32,
    pub interval: u32,
    pub recharge: u32,
    pub speed: u32,
    pub lifetime: u32,
    pub noise: f32,
    pub spread: f32,
    pub pellets: u32,
}

impl Weapon {
    // Fusion BulletCounter defaults and the four pickup event groups.
    // All durations are 60 Hz ticks, rounded up for millisecond cooldowns.
    pub fn profile(self) -> Profile {
        let (name, sound, capacity, interval, recharge, speed, lifetime, noise, spread, pellets) =
            match self {
                Self::Pistol => ("PISTOL", Sound::Pistol, 5, 23, 30, 12, 12, 90., 0., 1),
                Self::Silenced => ("SILENCED", Sound::Silenced, 5, 23, 45, 12, 12, 24., 0., 1),
                Self::Auto => ("SMG", Sound::Auto, 11, 8, 15, 9, 19, 120., 5., 1),
                Self::Rifle => ("RIFLE", Sound::Rifle, 6, 26, 45, 15, 22, 180., 0., 1),
                Self::Shotgun => ("SHOTGUN", Sound::Shotgun, 2, 27, 45, 6, 17, 160., 15., 7),
                Self::Enemy => ("GUARD", Sound::Pistol, 0, 0, 0, 6, 240, 0., 0., 1),
            };
        Profile {
            name,
            sound,
            capacity,
            interval,
            recharge,
            speed,
            lifetime,
            noise,
            spread,
            pellets,
        }
    }
}

pub struct Magazine {
    pub weapon: Weapon,
    pub ammo: u32,
    pub charge: u32,
    cooldown: u32,
}

impl Magazine {
    pub fn new(weapon: Weapon) -> Self {
        Self {
            weapon,
            ammo: weapon.profile().capacity,
            charge: 0,
            cooldown: 0,
        }
    }

    pub fn tick(&mut self, held: bool, sounds: &mut u32) -> bool {
        self.cooldown = self.cooldown.saturating_sub(1);
        let stats = self.weapon.profile();
        if held && self.cooldown == 0 {
            self.cooldown = stats.interval;
            if self.ammo > 0 {
                self.ammo -= 1;
                *sounds |= stats.sound.bit();
                return true;
            }
            *sounds |= Sound::Empty.bit();
        } else if !held && self.ammo < stats.capacity {
            self.charge += 1;
            if self.charge >= stats.recharge {
                self.charge = 0;
                self.ammo += 1;
                *sounds |= Sound::Reload.bit();
            }
        }
        false
    }
}
