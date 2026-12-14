use crate::{
    art::{Canvas, CREAM, GOLD, INK, RED},
    game::{Game, Outcome},
    input::{MENU, NEW_MAP},
    map::{center, grid},
    menu::{dialog_buttons, dialog_click},
    weapon::Weapon,
};
use glam::{ivec2, vec2, Vec2};

impl Canvas {
    pub(crate) fn play(
        &mut self,
        g: &Game,
        aim: Vec2,
        mouse: Vec2,
        paused: bool,
        touch: bool,
        seed: Option<u32>,
    ) {
        let (w, h) = (self.w, self.h);
        let mid = vec2((w / 2) as f32, (h / 2) as f32);
        let offset = mid - g.player.round();
        self.rect(0, 0, w, h, 0x002d44);
        let corner = grid(-offset);
        for y in 0..=h / 16 + 1 {
            for x in 0..=w / 16 + 1 {
                let k = corner + ivec2(x, y);
                if let Some(c) = g.map.cell(k) {
                    let p = center(k) + offset;
                    self.sprite(c.floor, p, c.floor_angle);
                    self.sprite(c.frame(), p, c.angle);
                    if c.item != 0 && g.map.walkable(center(k)) {
                        self.sprite(c.item, p, 0.);
                    }
                }
            }
        }
        let walk = |moving| {
            if moving {
                ((g.tick / 6) % 4) as usize
            } else {
                0
            }
        };
        for guard in &g.guards {
            let p = guard.pos + offset;
            if !guard.alive {
                self.sprite(150, p, guard.angle);
            }
        }
        for guard in &g.guards {
            if !guard.alive {
                continue;
            }
            let p = guard.pos + offset;
            self.sprite([109, 187, 109, 188][walk(guard.moving)], p, guard.angle);
            self.flash(p, guard.flash, guard.angle);
            if guard.alerted() || guard.suspicious() {
                self.sprite(
                    if guard.alerted() { 189 } else { 191 },
                    p - vec2(0., 15.),
                    0.,
                );
            }
        }
        if g.outcome == Some(Outcome::Dead) {
            self.sprite(179, mid, 0.);
        } else {
            let player = [77, 78, 77, 79][walk(g.moving)];
            self.outline(player, mid, g.angle);
            self.sprite(player, mid, g.angle);
            self.flash(mid, g.flash, g.angle);
        }
        for s in &g.shots {
            let p = s.pos + offset;
            let enemy = s.weapon == Weapon::Enemy;
            self.sprite(if enemy { 116 } else { 70 }, p, 0.);
            self.sprite(if enemy { 115 } else { 69 }, p - s.velocity * 0.4, 0.);
        }
        for p in &g.particles {
            let pos = p.pos + offset;
            self.rect(pos.x as i32, pos.y as i32, 2, 2, p.color);
        }
        if g.wipe > 0 {
            let size = (g.wipe * 16 / 12) as i32;
            for y in (0..h).step_by(16) {
                for x in (0..w).step_by(16) {
                    self.rect(x, y, size, size, INK);
                }
            }
        }
        self.hud(g, touch, seed);
        if paused || g.outcome.is_some() {
            self.dialog(g, mouse, seed, touch);
        } else {
            self.sprite(151, mid + aim, 0.);
        }
    }

    fn flash(&mut self, p: Vec2, time: u32, angle: f32) {
        if time > 0 {
            self.sprite(
                [72, 80, 81][time as usize - 1],
                p + Vec2::from_angle(angle) * 10.,
                angle,
            );
        }
    }

    fn hud(&mut self, g: &Game, touch: bool, seed: Option<u32>) {
        let w = self.w;
        let stats = g.gun.weapon.profile();
        self.rect(6, 6, 94, 24, INK);
        self.text(11, 10, stats.name, CREAM, 1);
        self.text(72, 10, &format!("{:02}", g.gun.ammo), GOLD, 1);
        for i in 0..stats.capacity {
            let x = 11 + i as i32 * 7;
            self.rect(x, 21, 5, 5, if i < g.gun.ammo { GOLD } else { 0x573240 });
            if i == g.gun.ammo {
                self.rect(x, 21, (5 * g.gun.charge / stats.recharge) as i32, 5, RED);
            }
        }
        let t = g.remaining.div_ceil(60);
        let clock = format!("{:02}:{:02}", t / 60, t % 60);
        let width = (clock.len() * 12 + 10) as i32;
        self.rect((w - width) / 2, 6, width, 24, INK);
        self.centered(11, &clock, if t <= 10 { RED } else { GOLD }, 2);
        let panel = if seed.is_some() { 100 } else { 95 };
        let left = w - panel - 6;
        self.rect(left, 6, panel, 24, INK);
        let status = if g.guards.is_empty() {
            "PRACTICE".into()
        } else {
            format!("KILLS {}/{}", g.kills, g.guards.len())
        };
        self.text(left + 5, 10, &status, CREAM, 1);
        let detail = match seed {
            Some(n) => format!("SEED {n}"),
            None => format!("KEYS  {}", g.keys),
        };
        self.text(left + 5, 20, &detail, GOLD, 1);
        if !g.message.is_empty() {
            let cap = ((w - 42) / 6).min(65) as usize;
            let mut lines = vec![String::new()];
            for word in g.message.split_whitespace() {
                if lines.last().unwrap().len() + word.len() + 1 > cap
                    && !lines.last().unwrap().is_empty()
                {
                    lines.push(String::new());
                }
                let line = lines.last_mut().unwrap();
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
                if lines.len() >= 6 {
                    break;
                }
            }
            let tw = lines.iter().map(String::len).max().unwrap().min(cap) as i32 * 6 + 15;
            let top = if touch {
                36
            } else {
                self.h - 46 - lines.len() as i32 * 10
            };
            self.rect((w - tw) / 2, top, tw, lines.len() as i32 * 10 + 9, INK);
            self.rect((w - tw) / 2, top, 2, lines.len() as i32 * 10 + 9, GOLD);
            for (i, line) in lines.iter().enumerate() {
                self.centered(top + 6 + i as i32 * 10, line, CREAM, 1);
            }
        }
    }

    fn dialog(&mut self, g: &Game, mouse: Vec2, seed: Option<u32>, touch: bool) {
        for px in self.pixels.as_chunks_mut::<4>().0 {
            for channel in &mut px[..3] {
                *channel /= 3;
            }
        }
        let (x, y) = (self.w / 2, self.h / 2);
        let (headline, color) = match g.outcome {
            Some(Outcome::Dead) => ("YOU DIED", RED),
            Some(Outcome::Timeout) => ("TIME UP", RED),
            Some(Outcome::Trained) => ("TRAINING COMPLETE", GOLD),
            Some(Outcome::Cleared) => ("MISSION CLEAR", GOLD),
            None => ("PAUSED", CREAM),
        };
        self.rect(x - 123, y - 55, 246, 110, INK);
        self.rect(x - 123, y - 55, 246, 2, color);
        self.centered(y - 41, headline, color, 2);
        self.centered(
            y - 15,
            &format!(
                "KILLS {} / {}    TIME {}S",
                g.kills,
                g.guards.len(),
                g.tick / 60
            ),
            CREAM,
            1,
        );
        if let Some(n) = seed {
            self.centered(y - 2, &format!("SEED {n}"), GOLD, 1);
        }
        let hovered = dialog_click(mouse - vec2(x as f32, y as f32), seed.is_some());
        for &(offset, action) in dialog_buttons(seed.is_some()) {
            let text = match action {
                NEW_MAP => "NEW MAP",
                MENU => "MENU",
                _ if g.outcome.is_some() => "RETRY",
                _ => "RESUME",
            };
            let left = x + offset;
            let hover = hovered == action;
            self.rect(left, y + 12, 75, 22, if hover { CREAM } else { GOLD });
            self.text(left + 38 - 3 * text.len() as i32, y + 20, text, INK, 1);
        }
        if !touch {
            let hint = if seed.is_some() {
                "R  RETRY    N  NEW MAP    ESC  MENU"
            } else {
                "ENTER  SELECT    ESC  MENU"
            };
            self.centered(y + 40, hint, CREAM, 1);
        }
    }
}
