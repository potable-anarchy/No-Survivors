use crate::{
    art::{Canvas, CREAM, GOLD, INK, RED},
    font::glyph,
    input::*,
    sound::Sound,
    App, MISSIONS,
};
use glam::Vec2;

fn inside(p: Vec2, x: i32, y: i32, w: i32, h: i32) -> bool {
    p.x >= x as f32 && p.y >= y as f32 && p.x < (x + w) as f32 && p.y < (y + h) as f32
}

// Offsets from the center of the pause and results panels.
pub fn dialog_buttons(generated: bool) -> &'static [(i32, u32)] {
    if generated {
        &[(-117, ENTER), (-37, NEW_MAP), (43, MENU)]
    } else {
        &[(-78, ENTER), (3, MENU)]
    }
}

pub fn dialog_click(offset: Vec2, generated: bool) -> u32 {
    dialog_buttons(generated)
        .iter()
        .find(|&&(left, _)| inside(offset, left, 12, 75, 22))
        .map_or(0, |&(_, action)| action)
}

impl Canvas {
    fn title(&mut self, x: i32, y: i32) {
        for (line, word) in ["NO", "SURVIVORS"].iter().enumerate() {
            let y = y + line as i32 * 32;
            for shadow in [true, false] {
                for (i, ch) in word.chars().enumerate() {
                    for (col, bits) in glyph(ch).iter().enumerate() {
                        for row in 0..28 {
                            if bits & (1 << (row / 4)) == 0 {
                                continue;
                            }
                            let left = x + i as i32 * 24 + col as i32 * 4 + (28 - row) / 5;
                            if shadow {
                                self.rect(left - 1, y + row + 2, 8, 5, 0x8d1b32);
                            } else {
                                let colors = if line == 0 {
                                    [0xfff4d0, 0xffe2a2, 0xffcc71]
                                } else {
                                    [0xffb038, 0xff8030, 0xff4d26]
                                };
                                self.rect(
                                    left,
                                    y + row,
                                    6,
                                    1,
                                    colors[if row < 12 {
                                        0
                                    } else if row < 20 {
                                        1
                                    } else {
                                        2
                                    }],
                                );
                            }
                        }
                    }
                }
            }
        }
        // Three rising slashes alongside the first line.
        for j in 0..24 {
            for i in 0..3 {
                self.rect(
                    x + 56 + i * 9 + (24 - j) / 3,
                    y + 3 + j,
                    5,
                    1,
                    [0xffb039, 0xff712b, 0xf3392d][i as usize],
                );
            }
        }
    }
}

impl App {
    pub fn menu(&mut self, mouse: Vec2, pressed: u32) {
        let c = &mut self.screen;
        let (w, h) = (c.w, c.h);
        if self.sky.w != w || self.sky.h != h {
            self.sky.resize(w, h);
            self.sky.city();
        }
        c.pixels.copy_from_slice(&self.sky.pixels);
        c.skyline_motion(self.clock as i32);
        let portrait = h >= 440;
        let x = if portrait {
            (w - 216) / 2
        } else if w < 400 {
            18
        } else {
            w / 12
        };
        let y = if portrait { 42 } else { 27 + (h - 288) / 2 };
        c.title(x, y);
        let mx = w - 56;
        let click = pressed & FIRE != 0;
        if cfg!(target_arch = "wasm32") {
            let hover = inside(mouse, mx - 88, 10, 82, 19);
            c.rect(mx - 88, 10, 82, 19, if hover { GOLD } else { INK });
            c.text(
                mx - 82,
                16,
                "LEVEL EDITOR",
                if hover { INK } else { CREAM },
                1,
            );
            if hover && click {
                self.actions |= 1;
            }
        }
        for i in 0..2 {
            let bx = mx + i * 24;
            let hover = inside(mouse, bx, 10, 20, 19);
            c.rect(bx, 10, 20, 19, if hover { GOLD } else { INK });
            let color = if hover { INK } else { CREAM };
            if i == 0 {
                c.rect(bx + 4, 18, 3, 4, color);
                for n in 0..4 {
                    c.rect(bx + 6 + n, 18 - n, 1, 4 + n * 2, color);
                }
                if self.muted {
                    c.text(bx + 11, 16, "X", RED, 1);
                } else {
                    for n in -3_i32..=3 {
                        c.dot(bx + 15 - n.abs() / 2, 19 + n, color);
                    }
                    c.rect(bx + 12, 18, 1, 3, color);
                }
                if click && hover {
                    self.muted = !self.muted;
                }
            } else {
                for dx in [4, 12] {
                    for dy in [14, 21] {
                        c.rect(bx + dx, dy, 4, 1, color);
                        c.rect(
                            bx + dx + if dx == 4 { 0 } else { 3 },
                            dy - if dy == 14 { 0 } else { 3 },
                            1,
                            4,
                            color,
                        );
                    }
                }
                if click && hover {
                    self.actions |= 2;
                }
            }
        }
        let count = MISSIONS.len() + 1;
        let rows = if portrait {
            crate::city::roof(h) + 39
        } else {
            y + 88
        };
        let step = if portrait {
            (h - rows - 33) / count as i32
        } else {
            20
        };
        let wide = if portrait {
            216
        } else if w < 400 {
            155
        } else {
            182
        };
        c.text(x, rows - 15, "SELECT MISSION", GOLD, 1);
        c.rect(x + 92, rows - 12, wide - 92, 1, 0x834039);
        let old = self.selected;
        if pressed & UP != 0 {
            self.selected = (old + count - 1) % count;
        }
        if pressed & DOWN != 0 {
            self.selected = (old + 1) % count;
        }
        let over = inside(mouse, x - 5, rows, wide + 8, step * count as i32);
        if over && (click || (mouse != self.previous_mouse && pressed & (UP | DOWN) == 0)) {
            self.selected = ((mouse.y as i32 - rows) / step) as usize;
        }
        let start = pressed & ENTER != 0 || (click && over);
        let names = MISSIONS.iter().map(|m| m.1).chain(["RANDOM"]);
        for (i, name) in names.enumerate() {
            let top = rows + i as i32 * step + (step - 20) / 2;
            let active = self.selected == i;
            if active {
                for j in 0..20 {
                    c.rect(x - 5, top + j, wide + 10 - j / 3, 1, GOLD);
                }
                c.rect(x - 5, top + 19, wide + 4, 1, 0xf35d2b);
                for j in -4_i32..=4 {
                    c.rect(x + wide - 15 - j.abs(), top + 9 + j, 3, 1, INK);
                }
            }
            let color = if active { INK } else { CREAM };
            let accent = if active { 0x883024 } else { 0xe97448 };
            if i == MISSIONS.len() {
                c.rect(x + 3, top + 4, 12, 12, accent);
                for (dx, dy) in [(2, 2), (8, 2), (5, 5), (2, 8), (8, 8)] {
                    c.rect(
                        x + 3 + dx,
                        top + 4 + dy,
                        2,
                        2,
                        if active { GOLD } else { INK },
                    );
                }
            } else {
                c.text(x + 3, top + 6, &format!("0{}", i + 1), accent, 1);
            }
            c.text(x + 25, top + 3, name, color, 2);
        }
        if self.selected != old {
            self.sounds |= Sound::Step.bit();
        }
        c.rect(0, h - 26, w, 26, INK);
        c.rect(0, h - 27, w, 1, 0x422133);
        let hints = if self.touch {
            "DRAG LEFT TO MOVE    DRAG RIGHT TO FIRE"
        } else if w >= 423 {
            "WASD  MOVE     MOUSE  AIM     CLICK  FIRE     P  PAUSE"
        } else {
            "WASD MOVE   MOUSE AIM   CLICK FIRE"
        };
        c.centered(h - 16, hints, CREAM, 1);
        if start {
            self.sounds |= Sound::Pickup.bit();
            if self.selected == MISSIONS.len() {
                self.new_map();
            } else {
                self.start(crate::bundled(self.selected));
            }
        }
    }
}
