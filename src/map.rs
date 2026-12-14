//! The Fusion grid uses tile centers at multiples of 16. Keep all the layers
//! at a position together so collision, sight, drawing and hidden loot agree.
use crate::{art, guard::Guard, level::Level, sound::Sound, weapon::Weapon, Rng};
use glam::{ivec2, IVec2, Vec2};
use std::collections::HashMap;

pub fn grid(p: Vec2) -> IVec2 {
    (p / 16.).round().as_ivec2()
}
pub fn center(k: IVec2) -> Vec2 {
    k.as_vec2() * 16.
}
pub fn overlaps(offset: Vec2, half: f32, radius: f32) -> bool {
    (offset.abs() - Vec2::splat(half))
        .max(Vec2::ZERO)
        .length_squared()
        < radius * radius
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Block {
    #[default]
    Clear,
    Wall,
    Window,
    Fragile,
    Cracked,
    Door,
    Locked,
    Elevator,
    Furniture,
    Tall,
    Dummy,
}

#[derive(Default)]
pub struct Cell {
    pub floor: u8,
    pub floor_angle: f32,
    pub item: u8,
    pub sprite: u8,
    pub angle: f32,
    block: Block,
    open: u32,
    aimed_until: u32,
}

impl Cell {
    fn solid(&self) -> bool {
        self.block != Block::Clear && self.open == 0
    }
    fn opaque(&self) -> bool {
        self.solid() && !matches!(self.block, Block::Window | Block::Furniture | Block::Dummy)
    }
    fn structural(&self) -> bool {
        !matches!(
            self.block,
            Block::Clear | Block::Furniture | Block::Dummy | Block::Tall
        )
    }
    pub fn frame(&self) -> u8 {
        if self.open == 0 {
            return self.sprite;
        }
        match self.sprite {
            90 => 94,
            95 => 105,
            100 => 104,
            108 => 102,
            _ => 0,
        }
    }
}

pub struct Map {
    cells: HashMap<IVec2, Cell>,
    opened: Vec<IVec2>,
    pub sounds: u32,
    pub locked: bool,
}

impl Map {
    pub fn new(level: &Level) -> Self {
        let l = &level.layers;
        let mut cells = HashMap::<IVec2, Cell>::with_capacity(l.floors.len() + l.walls.len());
        for o in &l.floors {
            let c = cells.entry(grid(o.pos)).or_default();
            c.floor = art::tile(&o.kind);
            c.floor_angle = -o.rotation.to_radians();
        }
        for o in &l.items {
            cells.entry(grid(o.pos)).or_default().item = art::tile(&o.kind);
        }
        for o in l.furniture.iter().chain(&l.walls) {
            if o.kind == "Tile_Timer" {
                continue;
            }
            let c = cells.entry(grid(o.pos)).or_default();
            c.sprite = art::tile(&o.kind);
            c.angle = -o.rotation.to_radians();
            c.block = match o.kind.as_str() {
                "Tile_Invisible Wall" => {
                    c.sprite = 0;
                    Block::Wall
                }
                "Tile_Wall" => Block::Wall,
                "Tile_Window" => Block::Window,
                "Tile_Destructible Wall" => Block::Fragile,
                "Tile_Door Locked" => Block::Locked,
                "Tile_Door Elevator" => Block::Elevator,
                "Tile_Door_Manhole" => Block::Clear,
                "Tile_Dummy" => Block::Dummy,
                "Tile_Refrigerator" | "Tile_Bookshelf" => Block::Tall,
                name if name.starts_with("Tile_Door") => Block::Door,
                _ => Block::Furniture,
            };
            if c.floor == 0 && matches!(c.block, Block::Door | Block::Elevator | Block::Locked) {
                c.floor = 4;
            }
        }
        for o in &l.walls {
            let p = grid(o.pos);
            let wall = |d| cells.get(&(p + d)).is_some_and(Cell::structural);
            let h = wall(IVec2::X) as u8 + wall(IVec2::NEG_X) as u8;
            let v = wall(IVec2::Y) as u8 + wall(IVec2::NEG_Y) as u8;
            let c = cells.get_mut(&p).unwrap();
            c.sprite = match (c.sprite, h, v) {
                (37, 2, 0) => 33,
                (37, 0, 2) => 31,
                (65, 2, 0) => 66,
                (65, 0, 2) => 67,
                (34, _, _) => {
                    if v > h {
                        36
                    } else {
                        35
                    }
                }
                _ => c.sprite,
            };
        }
        Self {
            cells,
            opened: vec![],
            sounds: 0,
            locked: false,
        }
    }

    pub fn cell(&self, k: IVec2) -> Option<&Cell> {
        self.cells.get(&k)
    }

    pub fn walkable(&self, pos: Vec2) -> bool {
        self.cell(grid(pos)).is_some_and(|c| !c.solid())
    }

    pub fn visible(&self, a: Vec2, b: Vec2) -> bool {
        // Visit each cell boundary along the segment, including very short
        // crossings at corners. Axial rays never step on their zero axis.
        let mut k = grid(a);
        let end = grid(b);
        let d = b - a;
        let step = d.signum().as_ivec2();
        let mut next = (center(k) + step.as_vec2() * 8. - a) / d;
        let increment = Vec2::splat(16.) / d.abs();
        while k != end {
            if k.x != end.x && k.y != end.y && next.x == next.y {
                if self.cell(k + ivec2(step.x, 0)).is_some_and(Cell::opaque)
                    || self.cell(k + ivec2(0, step.y)).is_some_and(Cell::opaque)
                {
                    return false;
                }
                k += step;
                next += increment;
            } else if k.y == end.y || (k.x != end.x && next.x < next.y) {
                k.x += step.x;
                next.x += increment.x;
            } else {
                k.y += step.y;
                next.y += increment.y;
            }
            if self.cell(k).is_some_and(Cell::opaque) {
                return false;
            }
        }
        true
    }

    pub fn step_guard(&mut self, p: Vec2, d: Vec2) -> Vec2 {
        self.slide(p, d, 4.5, None)
    }
    pub fn step_player(&mut self, p: Vec2, d: Vec2, keys: &mut u32) -> Vec2 {
        self.locked = false;
        self.slide(p, d, 6.5, Some(keys))
    }

    fn slide(&mut self, mut p: Vec2, d: Vec2, r: f32, mut keys: Option<&mut u32>) -> Vec2 {
        for axis in 0..2 {
            if d[axis] == 0. {
                continue;
            }
            p[axis] += d[axis];
            let here = grid(p);
            for y in -1..=1 {
                for x in -1..=1 {
                    let k = here + ivec2(x, y);
                    let offset = p - center(k);
                    if !overlaps(offset, 8., r) {
                        continue;
                    }
                    if let Some(c) = self.cells.get_mut(&k) {
                        if !c.solid() {
                            continue;
                        }
                        if let Some(count) = keys.as_deref_mut() {
                            if c.block == Block::Locked {
                                if *count > 0 {
                                    *count -= 1;
                                    c.block = Block::Door;
                                    c.sprite = 90;
                                } else {
                                    self.locked = true;
                                }
                            }
                            if matches!(c.block, Block::Door | Block::Elevator) {
                                c.open = 125;
                                self.opened.push(k);
                                self.sounds |= Sound::Open.bit();
                                continue;
                            }
                        }
                    }
                    // A missing cell is outside the floor plan.
                    let edge = (offset[1 - axis].abs() - 8.).max(0.);
                    let gap = 8. + (r * r - edge * edge).max(0.).sqrt();
                    if offset[axis] * d[axis] < 0. {
                        p[axis] = center(k)[axis] - d[axis].signum() * gap;
                    }
                }
            }
        }
        p
    }

    pub fn close_doors(&mut self, player: Vec2, guards: &[Guard]) {
        self.opened.retain(|k| {
            let pos = center(*k);
            let c = self.cells.get_mut(k).unwrap();
            if !overlaps(player - pos, 9., 6.5)
                && !guards
                    .iter()
                    .any(|g| g.alive && overlaps(g.pos - pos, 9., 4.5))
            {
                c.open -= 1;
                if c.open == 0 {
                    self.sounds |= Sound::Close.bit();
                }
            }
            c.open > 0
        });
    }

    pub fn collect(&mut self, p: Vec2) -> Vec<u8> {
        let mut items = vec![];
        for y in -1..=1 {
            for x in -1..=1 {
                let k = grid(p) + ivec2(x, y);
                if let Some(c) = self.cells.get_mut(&k) {
                    if c.item != 0 && !c.solid() && overlaps(p - center(k), 8., 6.5) {
                        items.push(std::mem::take(&mut c.item));
                    }
                }
            }
        }
        items
    }

    pub fn aim(&mut self, p: Vec2, tick: u32) {
        if let Some(c) = self.cells.get_mut(&grid(p)) {
            c.aimed_until = tick + 25;
        }
    }

    /// True if the shot stops here. Called only on entering a new tile.
    pub fn hit(&mut self, k: IVec2, weapon: Weapon, tick: u32, rng: &mut Rng) -> bool {
        let Some(c) = self.cells.get_mut(&k) else {
            return false;
        };
        if !c.solid() {
            return false;
        }
        let rifle = weapon == Weapon::Rifle;
        let scatter = weapon == Weapon::Shotgun;
        match c.block {
            Block::Clear => return false,
            Block::Wall | Block::Locked | Block::Elevator => return true,
            Block::Door if !scatter => return !rifle,
            Block::Window => {
                if matches!(c.sprite, 35 | 36) {
                    c.sprite = if c.sprite == 35 { 120 } else { 139 };
                    self.sounds |= Sound::Glass.bit();
                }
                return false;
            }
            Block::Fragile => {
                c.block = Block::Cracked;
                c.sprite = 65;
                self.sounds |= Sound::Break.bit();
                return true;
            }
            Block::Furniture | Block::Tall => {
                let breaks = if weapon == Weapon::Enemy {
                    rng.next_float() < 0.25
                } else {
                    scatter
                        || (c.aimed_until > 0 && tick <= c.aimed_until)
                        || (weapon == Weapon::Auto && rng.next_float() < 0.5)
                };
                if !breaks {
                    return false;
                }
            }
            Block::Dummy if weapon == Weapon::Enemy => return false,
            _ => {}
        }
        let wall = c.block == Block::Cracked;
        self.sounds |= Sound::Break.bit();
        c.sprite = match c.sprite {
            90 | 95 => 122,
            100 => 166,
            _ => [141, 144, 145][(rng.next_float() * 3.) as usize],
        };
        c.block = Block::Clear;
        wall || !rifle
    }
}

#[cfg(test)]
mod tests;
