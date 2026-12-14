//! Layered pixel skyline for the mission picker. Cache the static scene at
//! viewport resolution. Only the birds and wind move between frames.
use crate::{
    art::{Canvas, INK},
    Rng,
};

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let mut out = 0;
    for shift in [0, 8, 16] {
        let v = (a >> shift & 255) as f32;
        out |= ((v + ((b >> shift & 255) as f32 - v) * t.clamp(0., 1.)) as u32) << shift;
    }
    out
}

fn sun(w: i32, h: i32) -> i32 {
    if h >= 440 {
        return w * 2 / 3;
    }
    (w * 72 / 100).max(258)
}
pub fn roof(h: i32) -> i32 {
    if h >= 440 {
        return h / 2 - 4;
    }
    226 + (h - 288) / 2
}

impl Canvas {
    pub fn city(&mut self) {
        let mut rng = Rng(9427583);
        let mut rand = |n: i32| (rng.next_float() * n as f32) as i32;
        let w = self.w;
        let ground = roof(self.h);
        let cx = sun(w, self.h);
        let cy = ground - 110;
        let stops = [
            (-130, 0x1b1636),
            (-89, 0x682041),
            (-56, 0xb42b40),
            (-20, 0xf65234),
            (16, 0xff8835),
            (55, 0xffcb59),
            (120, 0xed4235),
        ];
        for y in 0..self.h {
            let dy = y - cy;
            let pair = stops
                .windows(2)
                .find(|p| dy < p[1].0)
                .unwrap_or(&stops[5..]);
            let [(y0, a), (y1, b)] = [pair[0], pair[1]];
            for x in 0..w {
                let dx = x - cx;
                let radius = ((dx * dx + dy * dy) as f32).sqrt();
                let t = (dy - y0 + rand(3) - 1) as f32 / (y1 - y0) as f32;
                let glow = (1. - (radius - 46.) / 88.).clamp(0., 1.);
                let sky = mix(mix(a, b, t), 0xff9f3b, glow * glow * 0.64);
                let disk = mix(0xfff8c2, 0xffbf43, (dy + 22) as f32 / 70.);
                let stripe = matches!(dy, 9 | 17..=18 | 25..=27 | 33..=36 | 41..=45);
                self.dot(x, y, if radius < 52. && !stripe { disk } else { sky });
            }
        }
        // Broken, flat-bottomed clouds and high wisps.
        for _ in 0..90 {
            let x = rand(w + 80) - 60;
            let y = cy + rand(147) - 115;
            if (x - cx).abs() < 55 && (y - cy).abs() < 50 {
                continue;
            }
            let c = if y < cy - 55 {
                0x78203e
            } else if y < cy - 25 {
                0xb43140
            } else {
                0xf45732
            };
            for _ in 0..5 {
                let dx = rand(45);
                self.rect(x + dx, y - rand(4), rand(29) + 2, rand(2) + 1, c);
            }
            self.rect(
                x + 15,
                y + 1,
                rand(69),
                1,
                if y < cy - 40 { 0xe6473a } else { 0xff9638 },
            );
        }
        for _ in 0..75 {
            let x = rand(w);
            let y = rand((cy - 45).max(1));
            self.dot(x, y, 0xff9b69);
        }
        // Distant aerials and towers through to the warehouse district.
        for (layer, body, side, light) in [
            (0, 0xd24438, 0xf15c35, 0xffa441),
            (1, 0x8d2b40, 0xb5343a, 0xff863b),
            (2, 0x481e38, 0x69233a, 0xe94934),
            (3, 0x20172e, 0x361b33, 0xfc5934),
        ] {
            let mut x = -10;
            while x < w {
                let bw = 6 + rand(14) + layer * 3;
                let valley = (80 - (x - cx).abs()).max(0);
                let y = ground - 98 + layer * 22 - rand(54) + valley / 2;
                self.rect(x, y, bw, self.h, body);
                let sx = if x < cx { x + bw - 3 } else { x };
                self.rect(sx, y, 3, self.h, side);
                if rand(3) != 0 {
                    self.rect(x + 2, y - 4, bw / 2, 4, body);
                    let n = rand(19);
                    self.rect(x + 3, y - n, 1, n, body);
                    if n > 12 {
                        self.dot(x + 3, y - n - 1, 0xffb943);
                    }
                }
                self.rect(x, y, bw, 1, side);
                let rows = rand(2);
                for j in (y + 4..ground + 10).step_by(4) {
                    for i in (x + 2..x + bw - 2).step_by(4) {
                        if rand(5) == 0 {
                            self.rect(
                                i,
                                j,
                                2 + rows,
                                1 + rows,
                                if rand(4) == 0 { light } else { side },
                            );
                        }
                    }
                }
                x += bw + rand(3);
            }
        }
        // Near rooftop with a water tower.
        let tank = cx - 84;
        let ty = ground - 95;
        for i in 0..7 {
            self.rect(tank - i * 2, ty + i, 4 * i + 2, 1, 0x25172a);
        }
        self.rect(tank - 11, ty + 7, 23, 21, 0x241629);
        for i in [9, 15, 24] {
            self.rect(tank - 12, ty + i, 25, 1, 0x140f21);
        }
        for i in [-9, 8] {
            self.rect(tank + i, ty + 27, 2, 27, 0x191326);
        }
        for i in 0..17 {
            self.dot(tank - 8 + i, ty + 28 + i, INK);
            self.dot(tank + 8 - i, ty + 28 + i, INK);
        }
        self.rect(tank + 10, ty + 7, 1, 19, 0xec5839);
        self.rect(tank - 24, ty + 43, 59, self.h, 0x181427);
        self.rect(tank - 26, ty + 41, 63, 3, 0x30172c);
        for x in (tank - 19..tank + 29).step_by(6) {
            self.rect(
                x,
                ty + 48,
                3,
                5,
                if rand(5) == 0 { 0xff6e31 } else { 0x54213a },
            );
        }
        // Utility poles, insulators and slack power lines.
        for (px, py) in [(w - 17, cy - 73), (cx - 138, cy - 56)] {
            self.rect(px, py, 4, self.h, INK);
            self.rect(px, py, 1, 140, 0x472035);
            for n in [7, 22] {
                self.rect(px - 13, py + n, 31, 2, INK);
                for i in [-11, -5, 7, 14] {
                    self.rect(px + i, py + n - 4, 2, 4, INK);
                }
            }
        }
        for (start, end, drop, sag) in [(14, -11, 4, 188.), (7, -5, 4, 211.), (14, -11, 19, 227.)] {
            let left = cx - 138 + start;
            let span = w - 17 + end - left;
            for j in 0..=span {
                let t = j as f32 / span as f32;
                let y = cy - 56 + drop + (-17. * t + t * (1. - t) * sag) as i32;
                self.dot(left + j, y, INK);
            }
        }
        // Foreground parapet, chipped concrete, ducts.
        self.rect(0, ground + 16, w, self.h, INK);
        self.rect(cx - 49, ground, w, self.h, INK);
        self.rect(cx - 52, ground, w, 2, 0x76303a);
        self.rect(cx - 52, ground + 2, w, 3, 0x21152b);
        for _ in 0..90 {
            self.rect(cx - 51 + rand(170), ground + rand(12), rand(9), 1, 0x351c30);
        }
        self.rect(w - 46, ground - 15, 46, 15, INK);
        self.rect(w - 48, ground - 16, 48, 2, 0x492038);
        for j in 0..3 {
            self.rect(w - 40, ground - 12 + j * 3, 28, 1, 0x382034);
        }
        // Push the left rooftops into shadow for legible lettering.
        if self.h >= 440 {
            self.rect(0, ground + 12, w, self.h, INK);
            return;
        }
        let edge = (w / 12 + 122).min(w - 160);
        for y in 0..self.h {
            for x in 0..(edge + 117).min(w) {
                let i = ((y * w + x) * 4) as usize;
                let orig = u32::from_be_bytes(self.pixels[i..i + 4].try_into().unwrap()) >> 8;
                let t = ((x - edge) as f32 / 117.).clamp(0., 1.);
                self.dot(
                    x,
                    y,
                    mix(
                        orig,
                        INK,
                        (1. - t * t * (3. - 2. * t)) * (0.92 + 0.07 * y as f32 / self.h as f32),
                    ),
                );
            }
        }
    }

    pub fn skyline_motion(&mut self, frame: i32) {
        let cx = sun(self.w, self.h);
        let y = roof(self.h);
        for (dx, dy) in [(0, 0), (9, -4), (15, 2), (23, -7), (29, -4)] {
            let x = cx - 65 + (frame / 6 + dx) % 135;
            let py = y - 153 + dy;
            self.dot(x, py, INK);
            for dir in [-1, 1] {
                let lift = (frame / 12 + dx) % 3 - 1;
                self.dot(x + dir, py - 1, INK);
                self.dot(x + 2 * dir, py - 1 + lift, INK);
            }
        }
        // Backlit drifter. Draw one row at a time to keep the silhouette
        // angular even when the screen is several times the logical size.
        let x = cx + 8;
        let top = y - 78;
        for j in 0..78 {
            let (left, right) = match j {
                0 => (-3, 3),
                1 => (-5, 4),
                2..=6 => (-6, 5),
                7..=10 => (-7, 5),
                11..=12 => (-6, 4),
                13..=14 => (-4, 5),
                15..=17 => (-9, 9),
                18..=21 => (-12, 12),
                22..=35 => (-13 - (j - 22) / 5, 13 + (j - 22) / 6),
                36..=45 => (-15, 15),
                46..=49 => (-14, 14),
                50..=53 => (-15, 15),
                _ => (0, 0),
            };
            let shade = 0x100f1e;
            if j < 54 {
                self.rect(x + left, top + j, right - left + 1, 1, shade);
                if !(11..=14).contains(&j) && j < 44 {
                    self.dot(x + left, top + j, 0xff8435);
                }
                if (18..42).contains(&j) {
                    self.rect(x + right - 1, top + j, 2, 1, 0x582037);
                }
                if (22..45).contains(&j) {
                    self.rect(x - 9 - (j - 22) / 9, top + j, 2, 1, 0x371b31);
                }
            }
            if j > 43 {
                let spread = (j - 44) / 6;
                for dir in [-1, 1] {
                    let leg = x + dir * (6 + spread);
                    self.rect(leg - 5, top + j, 10, 1, shade);
                    if j > 73 {
                        self.rect(leg - 6 + dir * 2, top + j, 13, 1, shade);
                    }
                    if (54..73).contains(&j) {
                        self.dot(leg - 5, top + j, 0x812637);
                    }
                }
            }
        }
        for j in 0..24 {
            self.rect(x - 7 + j / 2, top + 19 + j, 3, 1, 0x2c182a);
            self.dot(x - 7 + j / 2, top + 19 + j, 0x472033);
        }
        self.rect(x - 9, top + 14, 18, 3, 0xb32532);
        self.rect(x - 9, top + 14, 14, 1, 0xff5c2e);
        for j in 0..40 {
            let wave = ((frame as f32 * 0.14 - j as f32 * 0.25).sin() * j as f32 * 0.1) as i32;
            let py = top + 14 + j / 7 + wave;
            self.rect(x - 9 - j, py, 1, 5 - j / 10, 0xb12435);
            self.dot(x - 9 - j, py, 0xff4b29);
        }
    }
}
