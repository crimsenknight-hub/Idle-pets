use crate::anatomy::rgb;
use crate::wardrobe::{charm_colour, tag_colour};
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tool {
    #[default]
    None,
    Brush,
    Treat,
    Bath,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Toy {
    #[default]
    None,
    Ball,
    Bell,
    Feather,
    Laser,
    Mouse,
}

impl Toy {
    pub const ALL: [Toy; 6] = [Toy::None, Toy::Ball, Toy::Bell, Toy::Feather, Toy::Laser, Toy::Mouse];

    pub fn id(self) -> &'static str {
        match self {
            Toy::None => "none",
            Toy::Ball => "ball",
            Toy::Bell => "bell",
            Toy::Feather => "feather",
            Toy::Laser => "laser",
            Toy::Mouse => "mouse",
        }
    }

    pub fn from_id(id: &str) -> Option<Toy> {
        Toy::ALL.into_iter().find(|t| t.id() == id)
    }
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Layer {
    pub fn new(width: usize, height: usize) -> Layer {
        Layer { width, height, pixels: vec![0; width * height] }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    pub fn disc(&mut self, at: Vec2, radius: f32, hex: u32, alpha: f32) {
        let colour = rgb(hex);
        let r = radius.max(1.0);
        let x0 = (at.x - r - 1.0).floor().max(0.0) as usize;
        let y0 = (at.y - r - 1.0).floor().max(0.0) as usize;
        let x1 = ((at.x + r + 1.0).ceil() as usize).min(self.width);
        let y1 = ((at.y + r + 1.0).ceil() as usize).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(at);
                let cover = ((r - d) * 0.8 + 0.5).clamp(0.0, 1.0) * alpha;
                if cover <= 0.0 {
                    continue;
                }
                let i = y * self.width + x;
                self.pixels[i] = over(self.pixels[i], colour, cover);
            }
        }
    }

    pub fn oval(&mut self, at: Vec2, radius: Vec2, hex: u32, alpha: f32) {
        let colour = rgb(hex);
        let x0 = (at.x - radius.x - 1.0).floor().max(0.0) as usize;
        let y0 = (at.y - radius.y - 1.0).floor().max(0.0) as usize;
        let x1 = ((at.x + radius.x + 1.0).ceil() as usize).min(self.width);
        let y1 = ((at.y + radius.y + 1.0).ceil() as usize).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at;
                let d = (p / radius.max(Vec2::splat(1.0))).length();
                let cover = ((1.0 - d) * radius.min_element() * 0.7 + 0.4).clamp(0.0, 1.0) * alpha;
                if cover <= 0.0 {
                    continue;
                }
                let i = y * self.width + x;
                self.pixels[i] = over(self.pixels[i], colour, cover);
            }
        }
    }

    pub fn slab(&mut self, at: Vec2, half: Vec2, radius: f32, hex: u32, alpha: f32) {
        let colour = rgb(hex);
        let r = radius.min(half.x).min(half.y).max(1.0);
        let x0 = (at.x - half.x - 1.0).floor().max(0.0) as usize;
        let y0 = (at.y - half.y - 1.0).floor().max(0.0) as usize;
        let x1 = ((at.x + half.x + 1.0).ceil() as usize).min(self.width);
        let y1 = ((at.y + half.y + 1.0).ceil() as usize).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at).abs();
                let q = p - half + Vec2::splat(r);
                let outside = Vec2::new(q.x.max(0.0), q.y.max(0.0)).length();
                let inside = q.x.max(q.y).min(0.0);
                let d = outside + inside - r;
                let cover = (0.6 - d).clamp(0.0, 1.0) * alpha;
                if cover <= 0.0 {
                    continue;
                }
                let i = y * self.width + x;
                self.pixels[i] = over(self.pixels[i], colour, cover);
            }
        }
    }
}

fn over(under: u32, colour: glam::Vec3, alpha: f32) -> u32 {
    let [br, bg, bb, ba] = under.to_le_bytes();
    let ua = ba as f32 / 255.0;
    let out_a = alpha + ua * (1.0 - alpha);
    if out_a <= 0.0 {
        return 0;
    }
    let mix = |src: f32, dst: u8| {
        let d = dst as f32 / 255.0;
        ((src * alpha + d * (1.0 - alpha)) * 255.0).clamp(0.0, 255.0) as u8
    };
    let r = mix(colour.x, br);
    let g = mix(colour.y, bg);
    let b = mix(colour.z, bb);
    let a = (out_a * 255.0) as u8;
    u32::from_le_bytes([r, g, b, a])
}

pub fn bed(layer: &mut Layer, at: Vec2, scale: f32) {
    home(layer, at, scale, 0);
}

pub fn home(layer: &mut Layer, at: Vec2, scale: f32, style: u8) {
    crate::homes::paint(layer, at, scale, style);
}

pub fn bowl(layer: &mut Layer, at: Vec2, scale: f32, fill: f32, water: bool) {
    bowl_look(layer, at, scale, fill, water, 0, 0);
}

#[allow(clippy::too_many_arguments)]
pub fn bowl_look(layer: &mut Layer, at: Vec2, scale: f32, fill: f32, water: bool, skin: u8, colour: u32) {
    crate::bowls::paint(layer, at, scale, fill, water, skin, colour);
}

pub fn toy_box(layer: &mut Layer, at: Vec2, scale: f32) {
    crate::toybox::paint(layer, at, scale, 0, 0);
}

pub fn toy(layer: &mut Layer, at: Vec2, scale: f32, kind: Toy, size: f32) {
    let s = scale * size;
    match kind {
        Toy::None => {}
        Toy::Ball => {
            layer.disc(at, 12.0 * s, 0xC43D62, 1.0);
            layer.disc(at, 10.2 * s, 0xFF6B8A, 1.0);
            layer.disc(at + Vec2::new(-3.2, -3.2) * s, 3.2 * s, 0xFFE6EE, 1.0);
            layer.oval(at + Vec2::new(2.0, 1.0) * s, Vec2::new(6.0, 2.2) * s, 0xFFF6EA, 0.85);
        }
        Toy::Bell => {
            layer.disc(at, 10.0 * s, 0xF0D36A, 1.0);
            layer.disc(at + Vec2::new(0.0, 6.0) * s, 2.4 * s, 0xC9A24A, 1.0);
        }
        Toy::Feather => {
            layer.oval(at, Vec2::new(4.0, 16.0) * s, 0xCDB4F0, 1.0);
            layer.disc(at + Vec2::new(0.0, 14.0) * s, 3.0 * s, 0xF6E27A, 1.0);
        }
        Toy::Laser => layer.disc(at, 5.0 * s, 0xFF6B7A, 0.95),
        Toy::Mouse => {
            layer.oval(at, Vec2::new(12.0, 7.0) * s, 0xD7C2B0, 1.0);
            layer.disc(at + Vec2::new(8.0, -2.0) * s, 3.0 * s, 0xF4B6C2, 1.0);
            layer.oval(at + Vec2::new(-12.0, 0.0) * s, Vec2::new(8.0, 1.6) * s, 0xCDB4A4, 1.0);
        }
    }
}

pub fn charm(layer: &mut Layer, at: Vec2, scale: f32, design: u8) {
    if design == 0 {
        return;
    }
    let hex = charm_colour(design);
    match design {
        1 => {
            layer.disc(at, 7.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, 5.0) * scale, 2.2 * scale, 0xC9A24A, 1.0);
        }
        2 => {
            layer.oval(at, Vec2::new(6.0, 7.5) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -6.0) * scale, 2.4 * scale, 0x7CB87A, 1.0);
        }
        3 => {
            layer.oval(at, Vec2::new(3.4, 9.0) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -8.0) * scale, 2.2 * scale, 0x7CB87A, 1.0);
        }
        4 => {
            layer.disc(at, 7.5 * scale, hex, 1.0);
            layer.disc(at, 3.0 * scale, 0xF7F1EA, 1.0);
        }
        5 => {
            layer.oval(at + Vec2::new(-5.0, 0.0) * scale, Vec2::new(5.0, 3.4) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(5.0, 0.0) * scale, Vec2::new(5.0, 3.4) * scale, hex, 1.0);
            layer.disc(at, 2.2 * scale, 0xF6E27A, 1.0);
        }
        6 => {
            layer.oval(at + Vec2::new(-5.5, 0.0) * scale, Vec2::new(5.0, 3.6) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(5.5, 0.0) * scale, Vec2::new(5.0, 3.6) * scale, hex, 1.0);
            layer.disc(at, 2.4 * scale, 0xFFD1DE, 1.0);
        }
        7 => {
            layer.oval(at + Vec2::new(0.0, -4.0) * scale, Vec2::new(8.0, 2.2) * scale, 0xF2A0B0, 1.0);
            layer.oval(at, Vec2::new(8.0, 2.2) * scale, 0xF6E27A, 1.0);
            layer.oval(at + Vec2::new(0.0, 4.0) * scale, Vec2::new(8.0, 2.2) * scale, 0xA9D4F5, 1.0);
        }
        8 => {
            layer.disc(at, 7.5 * scale, hex, 1.0);
            layer.disc(at, 3.2 * scale, 0xF7F1EA, 1.0);
            layer.disc(at + Vec2::new(3.0, -2.0) * scale, 1.4 * scale, 0xFFF6EA, 1.0);
        }
        9 => {
            layer.disc(at + Vec2::new(-3.5, 1.5) * scale, 4.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(3.5, 1.5) * scale, 4.2 * scale, hex, 1.0);
        }
        _ => {
            layer.disc(at, 3.4 * scale, hex, 1.0);
            layer.oval(at, Vec2::new(8.0, 2.2) * scale, hex, 1.0);
            layer.oval(at, Vec2::new(2.2, 8.0) * scale, hex, 1.0);
        }
    }
}

pub struct Plate<'a> {
    pub name: &'a str,
    pub design: u8,
    pub border: u8,
    pub ink: u32,
    pub back: u32,
    pub edge: u32,
}

pub fn tag(layer: &mut Layer, at: Vec2, scale: f32, design: u8, name: &str) {
    plate(layer, at, scale, Plate { name, design, border: 0, ink: 0, back: 0, edge: 0 });
}

pub fn plate(layer: &mut Layer, at: Vec2, scale: f32, look: Plate<'_>) {
    let Plate { name, design, border, ink, back, edge } = look;
    if design == 0 && name.is_empty() {
        return;
    }
    let hex = if back != 0 {
        back
    } else if design == 0 {
        0xF7F1EA
    } else {
        tag_colour(design)
    };
    if design == 0 {
        name_plate(layer, at, scale, name, hex, border, ink, edge);
        return;
    }
    let wide = (18.0 + name.chars().count() as f32 * 3.2).clamp(18.0, 52.0);
    let ink = 0x5A4638;
    let rim = |layer: &mut Layer, at: Vec2, r: f32| layer.disc(at, r + 1.3 * scale, ink, 1.0);
    match design {
        1 => {
            layer.disc(at + Vec2::new(-4.2, -2.2) * scale, 7.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(4.2, -2.2) * scale, 7.2 * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, 3.2) * scale, Vec2::new(9.2, 7.0) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-4.0, -2.0) * scale, 6.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(4.0, -2.0) * scale, 6.0 * scale, hex, 1.0);
            layer.oval(at + Vec2::new(0.0, 3.0) * scale, Vec2::new(8.0, 6.0) * scale, hex, 1.0);
        }
        0 => layer.oval(at, Vec2::new(wide, 9.0) * scale, hex, 1.0),
        2 => {
            layer.oval(at, Vec2::new(12.4, 5.4) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-11.0, -3.4) * scale, 4.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-11.0, 3.4) * scale, 4.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(11.0, -3.4) * scale, 4.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(11.0, 3.4) * scale, 4.6 * scale, ink, 1.0);
            layer.oval(at, Vec2::new(11.2, 4.2) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-11.0, -3.2) * scale, 3.5 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-11.0, 3.2) * scale, 3.5 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(11.0, -3.2) * scale, 3.5 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(11.0, 3.2) * scale, 3.5 * scale, hex, 1.0);
        }
        3 => {
            layer.oval(at + Vec2::new(1.0, 0.0) * scale, Vec2::new(12.4, 7.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(-10.5, 0.0) * scale, Vec2::new(5.4, 5.0) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(1.0, 0.0) * scale, Vec2::new(11.2, 6.0) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(-10.2, 0.0) * scale, Vec2::new(4.4, 4.0) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(6.2, -1.2) * scale, 1.4 * scale, ink, 1.0);
        }
        4 => {
            star(layer, at, scale * 2.4, ink);
            star(layer, at, scale * 2.1, hex);
        }
        5 => {
            layer.disc(at, 8.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(6.0, -2.0) * scale, 6.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-6.0, -1.0) * scale, 5.6 * scale, ink, 1.0);
            layer.disc(at, 7.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(6.0, -2.0) * scale, 5.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-6.0, -1.0) * scale, 4.5 * scale, hex, 1.0);
        }
        6 => {
            paw_print(layer, at, scale * 2.2, ink);
            paw_print(layer, at, scale * 1.9, hex);
        }
        7 => {
            layer.disc(at, 9.4 * scale, ink, 1.0);
            layer.disc(at, 8.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(3.2, -0.8) * scale, 6.2 * scale, 0xF7F1EA, 1.0);
        }
        8 => {
            layer.disc(at, 4.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-5.0, 1.0) * scale, 5.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(5.0, 1.0) * scale, 5.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, -5.0) * scale, 5.2 * scale, ink, 1.0);
            layer.disc(at, 3.4 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-5.0, 1.0) * scale, 4.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(5.0, 1.0) * scale, 4.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -5.0) * scale, 4.0 * scale, hex, 1.0);
        }
        9 => {
            flower(layer, at, scale * 2.2, ink, ink);
            flower(layer, at, scale * 1.9, hex, 0xF6E27A);
        }
        10 => {
            layer.oval(at, Vec2::new(10.2, 9.2) * scale, ink, 1.0);
            layer.oval(at, Vec2::new(9.0, 8.0) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -3.0) * scale, 3.0 * scale, 0xF7F1EA, 1.0);
        }
        11 => {
            layer.disc(at + Vec2::new(-2.2, 0.6) * scale, 6.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(2.2, 0.6) * scale, 6.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 2.4) * scale, 5.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-2.0, 0.8) * scale, 5.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(2.0, 0.8) * scale, 5.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, 2.2) * scale, 4.6 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -5.6) * scale, 1.5 * scale, 0x7CB87A, 1.0);
            layer.oval(at + Vec2::new(2.4, -6.2) * scale, Vec2::new(2.6, 1.3) * scale, 0x7CB87A, 1.0);
        }
        12 => {
            layer.oval(at + Vec2::new(2.0, -5.2) * scale, Vec2::new(4.2, 2.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(5.4, -4.2) * scale, Vec2::new(3.4, 1.8) * scale, ink, 1.0);
            layer.oval(at, Vec2::new(9.2, 5.6) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(2.0, -5.0) * scale, Vec2::new(3.4, 1.6) * scale, 0xF7F1EA, 1.0);
            layer.oval(at + Vec2::new(5.2, -4.0) * scale, Vec2::new(2.6, 1.3) * scale, 0xF7F1EA, 1.0);
            layer.oval(at, Vec2::new(8.0, 4.6) * scale, hex, 1.0);
            layer.slab(at + Vec2::new(-1.6, 0.0) * scale, Vec2::new(1.0, 4.2) * scale, 0.5 * scale, ink, 1.0);
            layer.slab(at + Vec2::new(2.2, 0.0) * scale, Vec2::new(1.0, 4.2) * scale, 0.5 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-6.2, -0.6) * scale, 1.3 * scale, ink, 1.0);
        }
        13 => {
            layer.oval(at + Vec2::new(0.0, -2.4) * scale, Vec2::new(4.6, 5.4) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, 3.6) * scale, Vec2::new(8.2, 3.6) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, -2.2) * scale, Vec2::new(3.6, 4.4) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(0.0, 3.4) * scale, Vec2::new(7.0, 2.6) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, 6.2) * scale, 1.8 * scale, 0xC9A24A, 1.0);
            layer.disc(at + Vec2::new(0.0, -7.2) * scale, 1.6 * scale, 0xC9A24A, 1.0);
        }
        14 => {
            layer.disc(at + Vec2::new(0.0, 0.6) * scale, 8.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-4.2, 0.8) * scale, 5.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(4.2, 0.8) * scale, 5.6 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 0.8) * scale, 7.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-4.0, 1.0) * scale, 4.6 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(4.0, 1.0) * scale, 4.6 * scale, hex, 1.0);
            layer.slab(
                at + Vec2::new(0.0, -7.2) * scale,
                Vec2::new(1.2, 2.2) * scale,
                0.5 * scale,
                0x7A9A4A,
                1.0,
            );
        }
        15 => {
            layer.disc(at + Vec2::new(0.0, 2.2) * scale, 6.4 * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, -2.4) * scale, Vec2::new(4.2, 6.4) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 2.0) * scale, 5.2 * scale, hex, 1.0);
            layer.oval(at + Vec2::new(0.0, -2.2) * scale, Vec2::new(3.2, 5.4) * scale, hex, 1.0);
        }
        16 => {
            layer.oval(at + Vec2::new(0.0, 4.8) * scale, Vec2::new(7.4, 3.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, 0.6) * scale, Vec2::new(5.2, 3.0) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, -4.4) * scale, 3.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, -7.0) * scale, 1.8 * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, 4.6) * scale, Vec2::new(6.2, 2.2) * scale, 0xF0A45A, 1.0);
            layer.oval(at + Vec2::new(0.0, 0.6) * scale, Vec2::new(4.2, 2.0) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -4.2) * scale, 2.4 * scale, 0xFFF6EA, 1.0);
            layer.disc(at + Vec2::new(0.0, -6.8) * scale, 1.0 * scale, 0xFFF6EA, 1.0);
        }
        17 => {
            layer.oval(at + Vec2::new(-6.0, -1.6) * scale, Vec2::new(5.6, 3.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(-6.0, 1.6) * scale, Vec2::new(5.6, 3.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(6.0, -1.6) * scale, Vec2::new(5.6, 3.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(6.0, 1.6) * scale, Vec2::new(5.6, 3.2) * scale, ink, 1.0);
            layer.oval(at + Vec2::new(-5.6, -1.4) * scale, Vec2::new(4.4, 2.2) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(-5.6, 1.4) * scale, Vec2::new(4.4, 2.2) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(5.6, -1.4) * scale, Vec2::new(4.4, 2.2) * scale, hex, 1.0);
            layer.oval(at + Vec2::new(5.6, 1.4) * scale, Vec2::new(4.4, 2.2) * scale, hex, 1.0);
            layer.disc(at, 2.6 * scale, 0xFFF6EA, 1.0);
        }
        18 => {
            layer.disc(at, 9.0 * scale, ink, 1.0);
            layer.disc(at, 7.8 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(3.4, -0.4) * scale, 6.0 * scale, 0xF7F1EA, 1.0);
            layer.slab(
                at + Vec2::new(-2.2, -1.0) * scale,
                Vec2::new(1.8, 0.55) * scale,
                0.4 * scale,
                ink,
                1.0,
            );
            layer.disc(at + Vec2::new(-2.4, 2.2) * scale, 0.8 * scale, ink, 1.0);
        }
        19 => {
            layer.oval(at + Vec2::new(-1.0, 0.0) * scale, Vec2::new(8.4, 5.2) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-4.6, -1.6) * scale, 4.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(4.2, 1.8) * scale, 4.0 * scale, ink, 1.0);
            layer.oval(at + Vec2::new(-1.0, 0.0) * scale, Vec2::new(7.2, 4.1) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-4.4, -1.4) * scale, 3.4 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(4.0, 1.6) * scale, 3.0 * scale, hex, 1.0);
        }
        20 => {
            layer.oval(at + Vec2::new(0.0, 3.0) * scale, Vec2::new(7.2, 4.4) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, -1.6) * scale, 6.4 * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, 3.0) * scale, Vec2::new(6.0, 3.4) * scale, 0xE8C98A, 1.0);
            layer.disc(at + Vec2::new(0.0, -1.4) * scale, 5.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, -6.2) * scale, 1.8 * scale, 0xE4576A, 1.0);
        }
        21 => {
            layer.disc(at + Vec2::new(0.0, -6.4) * scale, 2.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 6.4) * scale, 2.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(-6.4, 0.0) * scale, 2.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(6.4, 0.0) * scale, 2.2 * scale, ink, 1.0);
            layer.oval(at, Vec2::new(7.2, 7.2) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, -5.4) * scale, 1.4 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, 5.4) * scale, 1.4 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-5.4, 0.0) * scale, 1.4 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(5.4, 0.0) * scale, 1.4 * scale, hex, 1.0);
            layer.oval(at, Vec2::new(6.0, 6.0) * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-1.6, -1.6) * scale, 1.5 * scale, 0xF7FBFE, 1.0);
        }
        22 => {
            layer.disc(at + Vec2::new(0.0, 1.6) * scale, 6.6 * scale, ink, 1.0);
            layer.oval(at + Vec2::new(0.0, -3.4) * scale, Vec2::new(6.6, 3.4) * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 1.6) * scale, 5.4 * scale, hex, 1.0);
            layer.oval(at + Vec2::new(0.0, -3.2) * scale, Vec2::new(5.6, 2.6) * scale, 0x8E6A4A, 1.0);
            layer.slab(
                at + Vec2::new(0.0, -6.4) * scale,
                Vec2::new(1.0, 1.8) * scale,
                0.5 * scale,
                0x8E6A4A,
                1.0,
            );
        }
        23 => {
            layer.disc(at + Vec2::new(0.0, -2.4) * scale, 6.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, -2.4) * scale, 4.4 * scale, 0xF7F1EA, 1.0);
            layer.slab(
                at + Vec2::new(0.0, 5.6) * scale,
                Vec2::new(1.1, 3.4) * scale,
                0.5 * scale,
                0xC4A574,
                1.0,
            );
            layer.disc(at + Vec2::new(4.2, -6.4) * scale, 2.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(4.2, -6.4) * scale, 1.6 * scale, hex, 0.85);
        }
        24 => {
            layer.disc(at + Vec2::new(-5.2, -5.4) * scale, 3.8 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(5.2, -5.4) * scale, 3.8 * scale, ink, 1.0);
            rim(layer, at, 7.2 * scale);
            layer.disc(at + Vec2::new(-5.0, -5.2) * scale, 2.8 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(5.0, -5.2) * scale, 2.8 * scale, hex, 1.0);
            layer.disc(at, 6.2 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(-2.2, -0.6) * scale, 1.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(2.2, -0.6) * scale, 1.2 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 1.8) * scale, 1.0 * scale, 0xE4576A, 1.0);
        }
        _ => {
            layer.slab(at + Vec2::new(0.0, -1.0) * scale, Vec2::new(7.2, 6.4) * scale, 2.4 * scale, ink, 1.0);
            layer.disc(at + Vec2::new(0.0, 4.6) * scale, 5.4 * scale, ink, 1.0);
            layer.slab(at + Vec2::new(0.0, -1.0) * scale, Vec2::new(6.0, 5.2) * scale, 2.0 * scale, hex, 1.0);
            layer.disc(at + Vec2::new(0.0, 4.4) * scale, 4.2 * scale, hex, 1.0);
        }
    }
    letters(layer, at + Vec2::new(-wide * 0.55, -3.0) * scale, scale * 0.7, name, 0x5A4638);
}

#[allow(clippy::too_many_arguments)]
fn name_plate(
    layer: &mut Layer,
    at: Vec2,
    scale: f32,
    name: &str,
    hex: u32,
    border: u8,
    ink: u32,
    edge: u32,
) {
    let size = scale * 0.7;
    let shown: String = name.chars().take(20).collect();
    let text = text_size(&shown, size);
    let pad = match border {
        9 | 15 => Vec2::new(3.2, 2.0),
        0 => Vec2::new(6.0, 4.0),
        _ => Vec2::new(10.0, 7.0),
    } * scale;
    let half = text * 0.5 + pad;
    if border > 0 {
        let paint = if edge != 0 { edge } else { border_colour(border) };
        border_plate(layer, at, half, scale, border, paint, edge == 0);
    }
    if matches!(border, 9 | 15) {
        layer.slab(at, half, 2.0 * scale, hex, 1.0);
    } else if matches!(border, 6 | 7 | 13) {
        layer.slab(at, half, 6.0 * scale, hex, 1.0);
    } else {
        layer.oval(at, half, hex, 1.0);
    }
    let radius = (0.7 * size).max(1.0);
    let origin = at - text * 0.5 + Vec2::splat(radius);
    letters(layer, origin, size, &shown, if ink != 0 { ink } else { 0x5A4638 });
}

fn border_colour(border: u8) -> u32 {
    match border {
        1 => 0xE4577A,
        2 => 0xC4844A,
        3 => 0xF0A45A,
        4 => 0x7CB87A,
        5 => 0x6E78B8,
        6 => 0xE7A0C0,
        7 => 0x8E6A4A,
        8 => 0xD7C2E8,
        9 => 0x8E7AD6,
        10 => 0xF0A45A,
        11 => 0x5AA7C8,
        12 => 0x6AAA62,
        13 => 0xE4577A,
        14 => 0x7EB6D9,
        _ => 0x8E0E1E,
    }
}

fn heart(layer: &mut Layer, at: Vec2, s: f32, hex: u32) {
    layer.disc(at + Vec2::new(-1.5, -0.8) * s, 2.1 * s, hex, 1.0);
    layer.disc(at + Vec2::new(1.5, -0.8) * s, 2.1 * s, hex, 1.0);
    layer.disc(at + Vec2::new(0.0, 1.1) * s, 2.3 * s, hex, 1.0);
}

fn paw_print(layer: &mut Layer, at: Vec2, s: f32, hex: u32) {
    layer.disc(at + Vec2::new(0.0, 0.8) * s, 2.0 * s, hex, 1.0);
    layer.disc(at + Vec2::new(-2.0, -1.4) * s, 1.15 * s, hex, 1.0);
    layer.disc(at + Vec2::new(2.0, -1.4) * s, 1.15 * s, hex, 1.0);
    layer.disc(at + Vec2::new(0.0, -2.3) * s, 1.15 * s, hex, 1.0);
}

fn flower(layer: &mut Layer, at: Vec2, s: f32, petal: u32, heart: u32) {
    for i in 0..5 {
        let a = i as f32 / 5.0 * std::f32::consts::TAU;
        layer.disc(at + Vec2::new(a.cos(), a.sin()) * 2.2 * s, 1.5 * s, petal, 1.0);
    }
    layer.disc(at, 1.2 * s, heart, 1.0);
}

fn star(layer: &mut Layer, at: Vec2, s: f32, hex: u32) {
    layer.oval(at, Vec2::new(3.2, 1.1) * s, hex, 1.0);
    layer.oval(at, Vec2::new(1.1, 3.2) * s, hex, 1.0);
    layer.disc(at, 1.3 * s, hex, 1.0);
}

fn border_plate(layer: &mut Layer, at: Vec2, half: Vec2, scale: f32, border: u8, hex: u32, fresh: bool) {
    let outer = half + Vec2::splat(5.2 * scale);
    let n = ((half.x / (7.0 * scale)).ceil() as i32).clamp(3, 8);
    let rim = |i: i32| {
        let t = if n == 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
        at.x - half.x * 0.82 + t * half.x * 1.64
    };
    let accent = if fresh { 0xFFF6EA } else { hex };
    match border {
        3 => {
            layer.oval(at, outer, hex, 1.0);
            for i in 0..n {
                let x = rim(i);
                layer.disc(Vec2::new(x, at.y - outer.y), 3.4 * scale, hex, 1.0);
                layer.disc(Vec2::new(x, at.y + outer.y), 3.4 * scale, hex, 1.0);
            }
        }
        6 => {
            layer.slab(at, outer, 4.0 * scale, hex, 1.0);
            let left = Vec2::new(at.x - outer.x, at.y);
            let right = Vec2::new(at.x + outer.x, at.y);
            layer.disc(left, 4.2 * scale, hex, 1.0);
            layer.disc(right, 4.2 * scale, hex, 1.0);
            layer.oval(left + Vec2::new(-5.0, 3.0) * scale, Vec2::new(3.0, 6.0) * scale, hex, 1.0);
            layer.oval(right + Vec2::new(5.0, 3.0) * scale, Vec2::new(3.0, 6.0) * scale, hex, 1.0);
        }
        7 => {
            layer.slab(at, outer, half.y + 4.0 * scale, hex, 1.0);
            for i in 0..n * 2 {
                let t = i as f32 / (n * 2 - 1) as f32;
                let x = at.x - outer.x + 4.0 * scale + t * (outer.x * 2.0 - 8.0 * scale);
                if (i as u32).is_multiple_of(2) {
                    layer.slab(
                        Vec2::new(x, at.y - outer.y),
                        Vec2::new(2.2, 1.1) * scale,
                        0.6 * scale,
                        accent,
                        1.0,
                    );
                    layer.slab(
                        Vec2::new(x, at.y + outer.y),
                        Vec2::new(2.2, 1.1) * scale,
                        0.6 * scale,
                        accent,
                        1.0,
                    );
                }
            }
        }
        9 => {
            layer.slab(at, half + Vec2::splat(3.3 * scale), 5.3 * scale, hex, 1.0);
            layer.slab(at, half + Vec2::splat(2.2 * scale), 4.2 * scale, accent, 1.0);
            layer.slab(at, half + Vec2::splat(1.1 * scale), 3.1 * scale, hex, 1.0);
        }
        13 => {
            layer.slab(at, outer, half.y + 3.0 * scale, hex, 1.0);
            for i in 0..n * 2 {
                let t = i as f32 / (n * 2 - 1) as f32;
                let x = at.x - half.x + t * half.x * 2.0;
                let stripe = if (i as u32).is_multiple_of(2) { hex } else { accent };
                layer.disc(Vec2::new(x, at.y - outer.y), 2.4 * scale, stripe, 1.0);
                layer.disc(Vec2::new(x, at.y + outer.y), 2.4 * scale, stripe, 1.0);
            }
        }
        15 => layer.slab(at, half + Vec2::splat(2.0 * scale), 4.0 * scale, hex, 1.0),
        _ => layer.oval(at, outer, hex, 1.0),
    }
    for i in 0..n {
        let top = Vec2::new(rim(i), at.y - outer.y - 1.2 * scale);
        let bot = Vec2::new(rim(i), at.y + outer.y + 1.2 * scale);
        match border {
            1 => {
                heart(layer, top, scale, hex);
                heart(layer, bot, scale * 0.85, hex);
            }
            2 => {
                paw_print(layer, top, scale, hex);
                paw_print(layer, bot, scale * 0.9, hex);
            }
            4 => flower(layer, top, scale, accent, if fresh { 0xF6E27A } else { hex }),
            5 => star(layer, top, scale, if fresh { 0xF6E27A } else { hex }),
            8 => {
                layer.disc(top, 1.8 * scale, accent, 1.0);
                layer.disc(bot, 1.8 * scale, accent, 1.0);
                layer.disc(top + Vec2::new(3.2, 1.4) * scale, 1.2 * scale, accent, 1.0);
            }
            10 => {
                let mut ear = |side: f32| {
                    let base = Vec2::new(at.x + side * half.x * 0.55, at.y - outer.y - 1.0 * scale);
                    layer.disc(base, 5.4 * scale, hex, 1.0);
                    layer.disc(
                        base + Vec2::new(0.0, 0.8) * scale,
                        3.0 * scale,
                        if fresh { 0xF4B6C2 } else { accent },
                        1.0,
                    );
                };
                ear(-1.0);
                ear(1.0);
            }
            11 => {
                layer.disc(top, 2.0 * scale, hex, 1.0);
                layer.disc(bot, 2.0 * scale, if fresh { 0xF6E27A } else { hex }, 1.0);
            }
            12 => {
                layer.oval(top, Vec2::new(3.4, 1.6) * scale, hex, 1.0);
                layer.oval(bot, Vec2::new(3.4, 1.6) * scale, hex, 1.0);
            }
            14 => {
                layer.disc(top, 3.2 * scale, hex, 1.0);
                layer.disc(top + Vec2::new(3.0, 0.6) * scale, 2.4 * scale, hex, 1.0);
                layer.disc(top + Vec2::new(-2.6, 0.8) * scale, 2.2 * scale, hex, 1.0);
            }
            _ => {}
        }
    }
}

fn text_size(name: &str, scale: f32) -> Vec2 {
    let n = name.chars().count().max(1) as f32;
    let radius = (0.7 * scale).max(1.0);
    Vec2::new((n - 1.0) * 6.0 * scale + 3.2 * scale + 2.0 * radius, 6.4 * scale + 2.0 * radius)
}

pub fn paw(layer: &mut Layer, at: Vec2, scale: f32, fade: f32) {
    track(layer, at, scale, fade, 0);
}

pub fn track(layer: &mut Layer, at: Vec2, scale: f32, fade: f32, kind: u8) {
    crate::prints::paint(layer, at, scale, fade, kind, 0);
}

pub fn track_in(layer: &mut Layer, at: Vec2, scale: f32, fade: f32, kind: u8, colour: u32) {
    crate::prints::paint(layer, at, scale, fade, kind, colour);
}

fn letters(layer: &mut Layer, at: Vec2, scale: f32, name: &str, ink: u32) {
    let mut x = at.x;
    for ch in name.chars().take(20) {
        glyph(layer, Vec2::new(x, at.y), scale, ch, ink);
        x += 6.0 * scale;
    }
}

fn glyph(layer: &mut Layer, at: Vec2, scale: f32, ch: char, ink: u32) {
    let bits = bits(ch);
    for (row, bits) in bits.iter().enumerate() {
        for col in 0..3 {
            if bits & (1 << (2 - col)) != 0 {
                layer.disc(at + Vec2::new(col as f32 * 1.6, row as f32 * 1.6) * scale, 0.7 * scale, ink, 1.0);
            }
        }
    }
}

fn bits(ch: char) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [5, 7, 7, 7, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 7, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        ' ' => [0, 0, 0, 0, 0],
        _ => [2, 0, 2, 0, 2],
    }
}

pub fn emote(layer: &mut Layer, at: Vec2, scale: f32, mark: char) {
    let hex = match mark {
        '♥' | '♡' => 0xFF8EAA,
        '!' => 0xF0C36A,
        '?' => 0xA9C8F0,
        '♪' => 0xB7E4C7,
        _ => 0xD5D8E8,
    };
    layer.disc(at, 9.0 * scale, 0xFFF9F4, 0.92);
    glyph(layer, at + Vec2::new(-2.0, -3.0) * scale, scale, if mark == 'z' { 'Z' } else { 'O' }, 0x5A4638);
    let _ = hex;
    layer.disc(at, 3.2 * scale, hex, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bed_and_a_bowl_paint_visible_pixels() {
        let mut layer = Layer::new(160, 80);
        bed(&mut layer, Vec2::new(50.0, 40.0), 1.0);
        bowl(&mut layer, Vec2::new(110.0, 40.0), 1.0, 1.0, false);
        toy(&mut layer, Vec2::new(80.0, 20.0), 1.0, Toy::Ball, 1.0);
        assert!(layer.pixels.iter().filter(|p| **p >> 24 > 20).count() > 200);
    }

    #[test]
    fn every_home_style_paints_visible_pixels() {
        for style in 0..crate::wardrobe::HOME_STYLES as u8 {
            let mut layer = Layer::new(280, 280);
            home(&mut layer, Vec2::new(140.0, 230.0), 1.0, style);
            assert!(layer.pixels.iter().any(|p| *p >> 24 > 20), "home {style}");
        }
    }

    fn name_plate_dimensions(name: &str, scale: f32, border: u8, edge: u32) -> (usize, usize) {
        let mut layer = Layer::new(480, 160);
        let at = Vec2::new(240.0, 80.0);
        plate(&mut layer, at, scale, Plate { name, design: 0, border, ink: 0, back: 0, edge });
        let (mut x0, mut y0) = (layer.width, layer.height);
        let (mut x1, mut y1) = (0, 0);
        for (i, pixel) in layer.pixels.iter().enumerate() {
            if pixel >> 24 > 20 {
                let (x, y) = (i % layer.width, i / layer.width);
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
        assert!(x0 < x1 && y0 < y1);
        assert!(x0 > 0 && x1 < layer.width - 1 && y0 > 0 && y1 < layer.height - 1);
        (x1 - x0 + 1, y1 - y0 + 1)
    }

    #[test]
    fn every_name_plate_border_grows_with_the_name() {
        for border in 0..=crate::wardrobe::BORDER_DESIGNS as u8 {
            for scale in [0.75, 1.0, 1.5, 2.0] {
                let widths = ["Al", "Terry", "Bartholomew", "ABCDEFGHIJKLMNOPQRST"]
                    .map(|name| name_plate_dimensions(name, scale, border, 0).0);
                assert!(widths.windows(2).all(|pair| pair[0] < pair[1]), "border {border} at {scale}");
            }
        }
    }

    #[test]
    fn double_line_and_crimson_name_plates_hug_the_text() {
        for border in [9, 15] {
            for scale in [0.75, 1.0, 1.5, 2.0] {
                for edge in [0, 0x375A8B] {
                    for name in ["I", "Al", "Terry", "Bartholomew", "ABCDEFGHIJKLMNOPQRST"] {
                        let (width, height) = name_plate_dimensions(name, scale, border, edge);
                        let text = text_size(name, scale * 0.7);
                        assert!(width as f32 >= text.x && height as f32 >= text.y);
                        assert!(width as f32 <= text.x + 15.0 * scale + 2.0, "{border}: {name} width {width}");
                        assert!(height as f32 <= text.y + 12.0 * scale + 2.0, "{border}: {name} height {height}");
                    }
                }
            }
        }
        for border in [9, 15] {
            let (width, height) = name_plate_dimensions("Terry", 1.0, border, 0);
            assert!(width <= 36 && height <= 20, "{border}: {width} by {height}");
        }
    }

    #[test]
    fn a_name_plate_fits_the_text_and_stays_centered() {
        for scale in [0.75, 1.0, 1.5, 2.0] {
            for name in ["Al", "Mochi", "Bartholomew", "ABCDEFGHIJKLMNOPQRST"] {
                let mut layer = Layer::new(420, 80);
                let at = Vec2::new(210.0, 40.0);
                tag(&mut layer, at, scale, 0, name);
                let mut x0 = 420;
                let mut x1 = 0;
                let mut y0 = 80;
                let mut y1 = 0;
                let mut ink_x0 = 420;
                let mut ink_x1 = 0;
                let mut ink_y0 = 80;
                let mut ink_y1 = 0;
                for y in 0..80 {
                    for x in 0..420 {
                        let p = layer.pixels[y * 420 + x];
                        if p >> 24 < 20 {
                            continue;
                        }
                        x0 = x0.min(x);
                        x1 = x1.max(x);
                        y0 = y0.min(y);
                        y1 = y1.max(y);
                        let [r, g, b, a] = p.to_le_bytes();
                        if a > 200 && r < 120 && g < 100 && b < 90 {
                            ink_x0 = ink_x0.min(x);
                            ink_x1 = ink_x1.max(x);
                            ink_y0 = ink_y0.min(y);
                            ink_y1 = ink_y1.max(y);
                        }
                    }
                }
                let mid_x = (x0 + x1) as f32 * 0.5;
                let mid_y = (y0 + y1) as f32 * 0.5;
                assert!((mid_x - at.x).abs() < 2.0, "{name} {scale} plate x {mid_x}");
                assert!((mid_y - at.y).abs() < 2.0, "{name} {scale} plate y {mid_y}");
                let ink_mid_x = (ink_x0 + ink_x1) as f32 * 0.5;
                let ink_mid_y = (ink_y0 + ink_y1) as f32 * 0.5;
                assert!((ink_mid_x - at.x).abs() < 2.0, "{name} {scale} text x {ink_mid_x}");
                assert!((ink_mid_y - at.y).abs() < 2.0, "{name} {scale} text y {ink_mid_y}");
                assert!(ink_x0 > x0 && ink_x1 < x1 && ink_y0 > y0 && ink_y1 < y1, "{name} {scale}");
            }
        }
        let width = |name: &str| {
            let mut layer = Layer::new(420, 80);
            tag(&mut layer, Vec2::new(210.0, 40.0), 1.0, 0, name);
            let xs: Vec<_> = layer
                .pixels
                .iter()
                .enumerate()
                .filter(|(_, p)| **p >> 24 > 20)
                .map(|(i, _)| i % 420)
                .collect();
            xs.iter().max().unwrap() - xs.iter().min().unwrap()
        };
        assert!(width("Al") < width("Mochi"));
        assert!(width("Mochi") < width("Bartholomew"));
        assert!(width("Bartholomew") < width("ABCDEFGHIJKLMNOPQRST"));
    }
}
