//! Integer pixel surface shared by the native texture and the HTML canvas.
use glam::Vec2;

struct Frame {
    offset: usize,
    w: i32,
    h: i32,
    dx: i32,
    dy: i32,
}
const EMPTY: Frame = Frame {
    offset: 0,
    w: 0,
    h: 0,
    dx: 0,
    dy: 0,
};
static ATLAS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atlas.bin"));
include!(concat!(env!("OUT_DIR"), "/frames.rs"));

pub const INK: u32 = 0x0e1020;
pub const CREAM: u32 = 0xffedc1;
pub const GOLD: u32 = 0xffbd44;
pub const RED: u32 = 0xff5438;

fn rgba(rgb: u32) -> [u8; 4] {
    ((rgb << 8) | 255).to_be_bytes()
}

#[derive(Default, Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn resize(&mut self, w: i32, h: i32) {
        self.w = w;
        self.h = h;
        self.pixels.resize((w * h * 4) as usize, 0);
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        let from = x.max(0);
        let to = (x + w).min(self.w);
        if from >= to {
            return;
        }
        let color = rgba(rgb);
        for row in y.max(0)..(y + h).min(self.h) {
            let start = ((row * self.w + from) * 4) as usize;
            for dst in self.pixels[start..start + ((to - from) * 4) as usize]
                .as_chunks_mut::<4>()
                .0
            {
                dst.copy_from_slice(&color);
            }
        }
    }
    pub fn dot(&mut self, x: i32, y: i32, rgb: u32) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            let i = ((y * self.w + x) * 4) as usize;
            self.pixels[i..i + 4].copy_from_slice(&rgba(rgb));
        }
    }
    // The player shares the floor palette. Preserve the original interior
    // and draw a one-pixel silhouette behind it for contrast.
    pub fn outline(&mut self, id: u8, p: Vec2, angle: f32) {
        let f = &FRAMES[id as usize];
        let rotation = Vec2::from_angle(angle);
        for y in 0..f.h {
            for x in 0..f.w {
                if ATLAS[f.offset + ((y * f.w + x) * 4) as usize + 3] == 0 {
                    continue;
                }
                let center = p + rotation
                    .rotate(Vec2::new((x - f.dx) as f32 + 0.5, (y - f.dy) as f32 + 0.5));
                self.rect(
                    center.x.floor() as i32 - 1,
                    center.y.floor() as i32 - 1,
                    3,
                    3,
                    INK,
                );
            }
        }
    }
    pub fn sprite(&mut self, id: u8, p: Vec2, angle: f32) {
        if id == 0 {
            return;
        }
        let f = &FRAMES[id as usize];
        let (x, y) = (p.x.round() as i32, p.y.round() as i32);
        if angle == 0. {
            for row in 0.max(f.dy - y)..f.h.min(self.h - y + f.dy) {
                let a = 0.max(f.dx - x);
                let b = f.w.min(self.w - x + f.dx);
                if a >= b {
                    continue;
                }
                let src = f.offset + ((row * f.w + a) * 4) as usize;
                let dst = (((y - f.dy + row) * self.w + x - f.dx + a) * 4) as usize;
                let len = ((b - a) * 4) as usize;
                for (from, to) in ATLAS[src..src + len]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(self.pixels[dst..dst + len].as_chunks_mut::<4>().0)
                {
                    if from[3] != 0 {
                        to.copy_from_slice(from);
                    }
                }
            }
            return;
        }
        // Sample at pixel centers, rotating around the actual Fusion hotspot.
        let (s, c) = angle.sin_cos();
        let r = f.dx.max(f.w - f.dx) + f.dy.max(f.h - f.dy);
        for j in (-r).max(-y)..r.min(self.h - y) {
            for i in (-r).max(-x)..r.min(self.w - x) {
                let (u, v) = (i as f32 + 0.5, j as f32 + 0.5);
                let sx = (u * c + v * s).floor() as i32 + f.dx;
                let sy = (v * c - u * s).floor() as i32 + f.dy;
                if (0..f.w).contains(&sx) && (0..f.h).contains(&sy) {
                    let src = f.offset + ((sy * f.w + sx) * 4) as usize;
                    if ATLAS[src + 3] != 0 {
                        let dst = (((y + j) * self.w + x + i) * 4) as usize;
                        self.pixels[dst..dst + 4].copy_from_slice(&ATLAS[src..src + 4]);
                    }
                }
            }
        }
    }
}
