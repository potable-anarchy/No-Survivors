use crate::{map::Map, Rng};
use glam::{IVec2, Vec2};
use std::f32::consts::{PI, TAU};

const TILE: f32 = 16.0;
const TURN: f32 = 4.0_f32.to_radians();
const INVESTIGATE: u32 = 120;
const LOCK: u32 = 100;
const BADGE: u32 = 80;

#[derive(Clone, Debug)]
pub struct Guard {
    pub pos: Vec2,
    pub angle: f32,
    pub alive: bool,
    pub moving: bool,
    pub flash: u32,
    home: Vec2,
    target: Vec2,
    route: Vec<Vec2>,
    repath: u32,
    lock: u32,
    badge: u32,
    investigate: u32,
    cooldown: u32,
}

impl Guard {
    pub fn new(pos: Vec2, rotation: f32) -> Self {
        Self {
            pos,
            angle: -rotation.to_radians(),
            alive: true,
            moving: false,
            flash: 0,
            home: pos,
            target: pos,
            route: Vec::new(),
            repath: 0,
            lock: 0,
            badge: 0,
            investigate: 0,
            cooldown: 0,
        }
    }

    pub fn alerted(&self) -> bool {
        self.alive && self.lock > 0 && self.badge > 0
    }

    pub fn suspicious(&self) -> bool {
        self.alive && self.lock == 0 && self.badge > 0
    }

    pub fn hear(&mut self, source: Vec2, radius: f32) {
        if self.alive && self.lock == 0 && self.pos.distance_squared(source) <= radius * radius {
            self.target = source;
            self.investigate = INVESTIGATE;
            self.badge = BADGE;
            self.route.clear();
        }
    }

    /// One Fusion frame. Returns true only on the frame a new shot is due.
    pub fn tick(&mut self, map: &mut Map, player: Vec2, rng: &mut Rng) -> bool {
        self.moving = false;
        self.flash = self.flash.saturating_sub(1);
        if !self.alive {
            return false;
        }
        self.cooldown = self.cooldown.saturating_sub(1);
        self.lock = self.lock.saturating_sub(1);
        self.badge = self.badge.saturating_sub(1);
        self.repath = self.repath.saturating_sub(1);
        self.investigate = self.investigate.saturating_sub(1);
        if self.investigate == 0 && self.target != self.home {
            self.target = self.home;
            self.route.clear();
        }
        let offset = player - self.pos;
        let distance = offset.length();
        let relative = self.relative_angle(offset);
        // Fusion's normal sight mask is a 120 degree sector. A brief lock
        // permits tracking beyond its edge, but never through solid cover.
        let in_view = if self.lock > 0 {
            distance <= 221.0
        } else {
            distance <= 180.0 && relative.abs() <= PI / 3.0
        };
        let sees = in_view && map.visible(self.pos, player);
        let mut fired = false;
        if sees {
            if self.lock == 0 {
                self.cooldown = 20;
                self.badge = BADGE;
            }
            self.lock = LOCK;
            self.investigate = LOCK + INVESTIGATE;
            self.target = player;
            self.angle += relative.clamp(-TURN, TURN);
            if self.cooldown == 0 && relative.abs() < 13.0_f32.to_radians() {
                self.cooldown = 25 + (rng.next_float() * 10.0) as u32;
                self.flash = 3;
                fired = true;
            }
            if distance <= 36.0 {
                self.route.clear();
                return fired;
            }
            if self
                .route
                .first()
                .is_some_and(|end| end.distance(player) > TILE)
            {
                self.route.clear();
            }
        }
        self.advance(map, sees);
        fired
    }

    fn relative_angle(&self, offset: Vec2) -> f32 {
        (offset.to_angle() - self.angle + PI).rem_euclid(TAU) - PI
    }

    fn advance(&mut self, map: &mut Map, sees: bool) {
        while self
            .route
            .last()
            .is_some_and(|p| self.pos.distance(*p) < 3.0)
        {
            self.route.pop();
        }
        let waypoint = self.route.last().copied().unwrap_or(self.target);
        let offset = waypoint - self.pos;
        if offset.length_squared() < 9.0 {
            return;
        }
        if !sees {
            self.angle += self.relative_angle(offset).clamp(-TURN, TURN);
        }
        let delta = offset.normalize() * 2.0;
        let next = map.step_guard(self.pos, delta);
        self.moving = self.pos != next;
        let blocked = next.distance_squared(self.pos + delta) > 0.01;
        self.pos = next;
        if blocked && self.repath == 0 {
            self.route = detour(map, next, self.target);
            self.repath = 30;
        }
    }
}

/// Search only the local area a guard can see or hear. Store waypoints in
/// reverse order so the next tile is cheap to remove as it is reached.
fn detour(map: &Map, from: Vec2, to: Vec2) -> Vec<Vec2> {
    const RADIUS: i32 = 14;
    const SIDE: i32 = 2 * RADIUS + 1;
    let center = (from / TILE).round().as_ivec2();
    let goal = (to / TILE).round().as_ivec2() - center;
    let world = |p: IVec2| (center + p).as_vec2() * TILE;
    let index = |p: IVec2| ((p.y + RADIUS) * SIDE + p.x + RADIUS) as usize;
    let mut prev = [None; (SIDE * SIDE) as usize];
    prev[index(IVec2::ZERO)] = Some(IVec2::ZERO);
    let mut queue = std::collections::VecDeque::from([IVec2::ZERO]);
    let mut best = IVec2::ZERO;
    while let Some(p) = queue.pop_front() {
        if (p - goal).abs().element_sum() < (best - goal).abs().element_sum() {
            best = p;
        }
        if p == goal {
            break;
        }
        for delta in [IVec2::NEG_X, IVec2::X, IVec2::NEG_Y, IVec2::Y] {
            let next = p + delta;
            if next.abs().max_element() <= RADIUS
                && prev[index(next)].is_none()
                && map.walkable(world(next))
            {
                prev[index(next)] = Some(p);
                queue.push_back(next);
            }
        }
    }
    let mut path = Vec::new();
    while best != IVec2::ZERO {
        path.push(world(best));
        best = prev[index(best)].unwrap();
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;
    use serde_json::json;

    fn room() -> Map {
        let mut floors = Vec::new();
        for x in 0..5 {
            for y in 0..3 {
                floors.push(json!({"x":16*x, "y":16*y, "type":"Tile_Floor_Wood"}));
            }
        }
        let data = json!({
            "tileSize": 16, "name": "room",
            "bounds": {"minX":0, "minY":0, "maxX":64, "maxY":32},
            "layers": {
                "floors": floors, "walls": [{"x":32,"y":16,"type":"Tile_Wall"}],
                "player": [{"x":64,"y":16,"type":"Tile_Player_Start"}],
                "items": [], "furniture": [], "enemies": [], "messages": [], "teleporters": []
            }
        });
        Map::new(&Level::from_json(data.to_string().as_bytes()).unwrap())
    }

    #[test]
    fn facing_reaction_and_repeat_delay() {
        let (mut map, mut rng) = (room(), Rng::default());
        let mut guard = Guard::new(Vec2::new(0.0, 16.0), 90.0);
        guard.tick(&mut map, Vec2::new(0.0, 32.0), &mut rng);
        assert!(!guard.alerted());
        let shots: Vec<_> = (0..55)
            .filter(|_| guard.tick(&mut map, Vec2::ZERO, &mut rng))
            .collect();
        assert_eq!(shots.len(), 2);
        assert_eq!(shots[0], 20);
        assert!((45..=54).contains(&shots[1]));
        assert!(guard.alerted());
        for _ in 55..=80 {
            guard.tick(&mut map, Vec2::ZERO, &mut rng);
        }
        assert!(!guard.alerted());
        assert_eq!(guard.lock, LOCK);
    }

    #[test]
    fn losing_sight_prevents_firing_even_during_lock() {
        let (mut map, mut rng) = (room(), Rng::default());
        let mut guard = Guard::new(Vec2::new(0.0, 16.0), 0.0);
        let seen = Vec2::new(16.0, 16.0);
        for _ in 0..20 {
            assert!(!guard.tick(&mut map, seen, &mut rng));
        }
        let hidden = Vec2::new(64.0, 16.0);
        guard.hear(hidden, 90.0);
        for _ in 0..60 {
            assert!(!guard.tick(&mut map, hidden, &mut rng));
            assert_eq!(guard.target, seen);
        }
    }

    #[test]
    fn investigates_sound_around_cover_then_returns_home() {
        let (mut map, mut rng) = (room(), Rng::default());
        let home = Vec2::new(0.0, 16.0);
        let source = Vec2::new(64.0, 16.0);
        let mut guard = Guard::new(home, 0.0);
        guard.tick(&mut map, source, &mut rng);
        assert!(!guard.alerted());
        guard.hear(source, 24.0);
        assert!(!guard.suspicious());
        guard.hear(source, 90.0);
        assert!(guard.suspicious());
        let far = Vec2::splat(500.0);
        for _ in 0..90 {
            guard.tick(&mut map, far, &mut rng);
        }
        assert!(!guard.suspicious());
        assert!(guard.pos.distance(source) < 3.0);
        for _ in 0..120 {
            guard.tick(&mut map, far, &mut rng);
        }
        assert!(!guard.suspicious());
        assert!(guard.pos.distance(home) < 3.0);
    }
}
