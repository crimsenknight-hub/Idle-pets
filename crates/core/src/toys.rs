use crate::gacha::Rarity;
use crate::yard::Layer;
use glam::Vec2;

pub const COUNT: usize = 10;
pub const BLOBS: usize = 4;
pub const BALL: u8 = 1;

pub const NAMES: [&str; COUNT] = [
    "Rubber Ball",
    "Yarn Ball",
    "Toy Mouse",
    "Feather",
    "Carrot Plush",
    "Fish Plush",
    "Squeaky Bone",
    "Rubber Duck",
    "Cardboard Box",
    "Bell Ball",
];

pub fn rarity(kind: u8) -> Rarity {
    match kind {
        1..=3 => Rarity::Common,
        4..=7 => Rarity::Rare,
        8 | 9 => Rarity::Epic,
        _ => Rarity::Legendary,
    }
}

pub fn owned_by_default(kind: u8) -> bool {
    kind == BALL
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub kind: u8,
    pub blobs: [Vec2; BLOBS],
    pub vel: [Vec2; BLOBS],
    pub n: u8,
    pub asleep: bool,
    pub age: f32,
}

impl Body {
    pub fn spawn(kind: u8, at: Vec2) -> Body {
        let n = blob_count(kind);
        let mut body =
            Body { kind, blobs: [at; BLOBS], vel: [Vec2::ZERO; BLOBS], n, asleep: false, age: 0.0 };
        for (i, blob) in body.blobs.iter_mut().enumerate().take(n as usize) {
            *blob = at + Vec2::new((i as f32 - (n as f32 - 1.0) * 0.5) * 10.0, 0.0);
        }
        body
    }

    pub fn centre(&self) -> Vec2 {
        let mut sum = Vec2::ZERO;
        for blob in self.blobs.iter().take(self.n as usize) {
            sum += *blob;
        }
        sum / self.n.max(1) as f32
    }

    pub fn radius(&self, scale: f32) -> f32 {
        radius(self.kind) * scale
    }

    pub fn step(&mut self, dt: f32, floor: f32, scale: f32) {
        if self.asleep || dt <= 0.0 {
            return;
        }
        self.age += dt;
        let (gravity, bounce, friction, drag) = feel(self.kind);
        let r = self.radius(scale);
        let n = self.n as usize;
        for i in 0..n {
            let flutter = if self.kind == 4 {
                Vec2::new((self.age * 9.0 + i as f32).sin() * 18.0, (self.age * 7.0).cos() * 8.0)
            } else {
                Vec2::ZERO
            };
            self.vel[i].y += gravity * dt;
            self.vel[i] += flutter * dt;
            self.vel[i] *= (1.0 - drag * dt).clamp(0.0, 1.0);
            self.blobs[i] += self.vel[i] * dt;
        }
        let rest = rest_gap(self.kind) * scale;
        for _ in 0..3 {
            for i in 1..n {
                let delta = self.blobs[i] - self.blobs[i - 1];
                let dist = delta.length().max(0.001);
                let pull = (dist - rest) * spring(self.kind);
                let dir = delta / dist;
                self.blobs[i - 1] += dir * pull * 0.5;
                self.blobs[i] -= dir * pull * 0.5;
            }
        }
        let mut moving = 0.0;
        for i in 0..n {
            if self.blobs[i].y + r > floor {
                self.blobs[i].y = floor - r;
                if self.vel[i].y > 0.0 {
                    self.vel[i].y = -self.vel[i].y * bounce;
                }
                self.vel[i].x *= friction;
            }
            moving += self.vel[i].length();
        }
        if moving < 8.0 * n as f32 && self.blobs[0].y + r >= floor - 1.5 {
            self.vel = [Vec2::ZERO; BLOBS];
            self.asleep = true;
        }
    }

    pub fn shove(&mut self, at: Vec2, velocity: Vec2, scale: f32) {
        let reach = self.radius(scale) + 8.0 * scale;
        if self.centre().distance(at) > reach * self.n as f32 {
            return;
        }
        let cap = 720.0;
        let speed = velocity.length();
        let push = if speed > cap { velocity * (cap / speed) } else { velocity };
        for i in 0..self.n as usize {
            self.vel[i] += push * 0.85;
        }
        self.asleep = false;
    }

    pub fn keep_in(&mut self, left: f32, top: f32, right: f32, bottom: f32, scale: f32) {
        let r = self.radius(scale);
        for i in 0..self.n as usize {
            let before = self.blobs[i];
            self.blobs[i].x = self.blobs[i].x.clamp(left + r, right - r);
            self.blobs[i].y = self.blobs[i].y.clamp(top + r, bottom - r);
            if self.blobs[i].x != before.x {
                self.vel[i].x *= -0.35;
            }
            if self.blobs[i].y != before.y {
                self.vel[i].y *= -0.25;
            }
        }
    }

    pub fn paint(&self, layer: &mut Layer, scale: f32) {
        let at = self.centre();
        let s = scale;
        match self.kind {
            1 => ball(layer, at, s, 0xFF6B8A, 0xC43D62),
            2 => {
                ball(layer, at, s, 0xF6C7D4, 0xE39A8C);
                let tail = at + Vec2::new(-16.0, 6.0) * s;
                layer.oval(tail, Vec2::new(10.0, 1.6) * s, 0xE39A8C, 1.0);
            }
            3 => {
                layer.oval(at, Vec2::new(12.0, 7.0) * s, 0xD7C2B0, 1.0);
                layer.disc(at + Vec2::new(8.0, -2.0) * s, 3.0 * s, 0xF4B6C2, 1.0);
                layer.oval(at + Vec2::new(-12.0, 1.0) * s, Vec2::new(8.0, 1.5) * s, 0xCDB4A4, 1.0);
            }
            4 => {
                let tilt = (self.age * 8.0).sin() * 4.0 * s;
                layer.oval(at + Vec2::new(tilt, 0.0), Vec2::new(4.0, 16.0) * s, 0xCDB4F0, 1.0);
                layer.disc(at + Vec2::new(tilt, 14.0) * s, 3.0 * s, 0xF6E27A, 1.0);
            }
            5 => {
                layer.oval(at, Vec2::new(7.0, 13.0) * s, 0xF0A45A, 1.0);
                layer.oval(at + Vec2::new(0.0, -12.0) * s, Vec2::new(5.0, 4.0) * s, 0x9ED0A0, 1.0);
            }
            6 => {
                layer.oval(at, Vec2::new(14.0, 7.0) * s, 0xA9D4F5, 1.0);
                layer.oval(at + Vec2::new(-12.0, 0.0) * s, Vec2::new(5.0, 4.0) * s, 0x7EB6E0, 1.0);
            }
            7 => {
                layer.oval(at, Vec2::new(14.0, 4.5) * s, 0xF7F1EA, 1.0);
                layer.disc(at + Vec2::new(-12.0, 0.0) * s, 4.5 * s, 0xF7F1EA, 1.0);
                layer.disc(at + Vec2::new(12.0, 0.0) * s, 4.5 * s, 0xF7F1EA, 1.0);
            }
            8 => {
                let wobble = (self.age * 10.0).sin() * 2.0 * s;
                layer.oval(at + Vec2::new(0.0, wobble), Vec2::new(12.0, 8.0) * s, 0xF6E27A, 1.0);
                layer.disc(at + Vec2::new(8.0, -6.0 + wobble) * s, 5.0 * s, 0xF6E27A, 1.0);
                layer.oval(at + Vec2::new(13.0, -5.0 + wobble) * s, Vec2::new(4.0, 2.0) * s, 0xF0A45A, 1.0);
            }
            9 => {
                let tip = (self.blobs[1.min(self.n as usize - 1)].y - self.blobs[0].y) * 0.04;
                layer.slab(at, Vec2::new(13.0, 10.0) * s, 2.0 * s, 0xE8D39A, 1.0);
                layer.slab(at + Vec2::new(tip, -8.0) * s, Vec2::new(13.0, 2.0) * s, 1.0, 0xC4A574, 1.0);
            }
            _ => {
                let jingle = if self.asleep { 0.0 } else { (self.age * 22.0).sin() * 2.5 * s };
                ball(layer, at + Vec2::new(jingle, 0.0), s, 0xF0D36A, 0xC9A24A);
                layer.disc(at + Vec2::new(jingle, 8.0) * s, 2.2 * s, 0xC9A24A, 1.0);
            }
        }
    }
}

fn ball(layer: &mut Layer, at: Vec2, s: f32, fill: u32, edge: u32) {
    layer.disc(at, 12.0 * s, edge, 1.0);
    layer.disc(at, 10.2 * s, fill, 1.0);
    layer.disc(at + Vec2::new(-3.2, -3.2) * s, 3.2 * s, 0xFFE6EE, 1.0);
}

fn blob_count(kind: u8) -> u8 {
    match kind {
        2 | 3 | 5 | 6 | 7 => 2,
        8 => 3,
        9 => 4,
        _ => 1,
    }
}

fn radius(kind: u8) -> f32 {
    match kind {
        4 => 8.0,
        9 => 12.0,
        _ => 11.0,
    }
}

fn rest_gap(kind: u8) -> f32 {
    match kind {
        9 => 12.0,
        4 => 8.0,
        _ => 10.0,
    }
}

fn spring(kind: u8) -> f32 {
    match kind {
        5 | 6 => 0.18,
        8 => 0.12,
        9 => 0.35,
        _ => 0.28,
    }
}

fn feel(kind: u8) -> (f32, f32, f32, f32) {
    match kind {
        1 => (980.0, 0.55, 0.94, 0.12),
        2 => (980.0, 0.28, 0.78, 0.8),
        3 => (980.0, 0.18, 0.70, 0.5),
        4 => (220.0, 0.05, 0.92, 1.6),
        5 | 6 => (900.0, 0.22, 0.80, 1.1),
        7 => (980.0, 0.32, 0.82, 0.7),
        8 => (940.0, 0.34, 0.84, 0.9),
        9 => (980.0, 0.08, 0.74, 1.0),
        _ => (980.0, 0.55, 0.85, 0.5),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settled_toy_sleeps_and_a_flick_wakes_it() {
        let mut body = Body::spawn(BALL, Vec2::new(40.0, 10.0));
        for _ in 0..180 {
            body.step(1.0 / 60.0, 80.0, 1.0);
        }
        assert!(body.asleep, "{:?}", body.vel);
        assert!(body.centre().y < 80.0);
        body.shove(body.centre(), Vec2::new(400.0, -80.0), 1.0);
        assert!(!body.asleep);
        let before = body.centre();
        body.step(1.0 / 60.0, 80.0, 1.0);
        assert!(body.centre().x > before.x);
    }

    #[test]
    fn a_toy_stays_inside_its_bounds() {
        let mut body = Body::spawn(3, Vec2::new(10.0, 10.0));
        body.shove(body.centre(), Vec2::new(-900.0, -900.0), 1.0);
        for _ in 0..30 {
            body.step(1.0 / 60.0, 90.0, 1.0);
            body.keep_in(0.0, 0.0, 120.0, 90.0, 1.0);
        }
        let at = body.centre();
        assert!(at.x >= 0.0 && at.x <= 120.0 && at.y >= 0.0 && at.y <= 90.0, "{at:?}");
    }

    #[test]
    fn the_ball_is_owned_before_any_chest() {
        assert!(owned_by_default(BALL));
        assert!(!owned_by_default(2));
        assert_eq!(NAMES.len(), COUNT);
    }
}
