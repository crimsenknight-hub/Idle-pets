use crate::gacha::Rarity;
use crate::yard::Layer;
use glam::Vec2;

pub const COUNT: usize = 9;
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
    "Bell Ball",
];

pub fn rarity(kind: u8) -> Rarity {
    match kind {
        1..=3 => Rarity::Common,
        4..=7 => Rarity::Rare,
        8 => Rarity::Epic,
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
        let scale = scale.max(0.35);
        let centre = self.centre();
        let facing = if matches!(self.kind, 3 | 6) { self.facing() } else { Vec2::X };
        let reach = span(self.kind) * scale + 6.0 * scale;
        let x0 = (centre.x - reach).floor().max(0.0) as usize;
        let y0 = (centre.y - reach).floor().max(0.0) as usize;
        let x1 = ((centre.x + reach).ceil() as usize + 1).min(layer.width);
        let y1 = ((centre.y + reach).ceil() as usize + 1).min(layer.height);
        let samples = if scale >= 1.2 { 2 } else { 1 };
        for y in y0..y1 {
            for x in x0..x1 {
                let mut premul = glam::Vec3::ZERO;
                let mut alpha = 0.0;
                for sy in 0..samples {
                    for sx in 0..samples {
                        let at = Vec2::new(
                            x as f32 + (sx as f32 + 0.5) / samples as f32,
                            y as f32 + (sy as f32 + 0.5) / samples as f32,
                        );
                        let local = turn(at - centre, facing) / scale;
                        let (colour, cover) = shade(self.kind, local, self.age, scale);
                        premul += colour * cover;
                        alpha += cover;
                    }
                }
                let n = (samples * samples) as f32;
                alpha /= n;
                if alpha <= 0.002 {
                    continue;
                }
                let colour = premul / (alpha * n);
                let i = y * layer.width + x;
                layer.pixels[i] = over(layer.pixels[i], colour, alpha);
            }
        }
    }

    fn facing(&self) -> Vec2 {
        if self.n < 2 {
            return Vec2::X;
        }
        let delta = self.blobs[self.n as usize - 1] - self.blobs[0];
        if delta.length_squared() < 1.0 { Vec2::X } else { delta.normalize() }
    }
}

fn span(kind: u8) -> f32 {
    match kind {
        3 => 26.0,
        4 => 20.0,
        5 => 20.0,
        6 => 22.0,
        7 => 18.0,
        _ => 16.0,
    }
}

fn turn(p: Vec2, facing: Vec2) -> Vec2 {
    Vec2::new(p.dot(facing), p.x * facing.y - p.y * facing.x)
}

fn shade(kind: u8, p: Vec2, age: f32, scale: f32) -> (glam::Vec3, f32) {
    let (dist, colour, gloss) = surface(kind, p, age);
    let ink = 2.0 / scale.max(0.45);
    let halo = ink + 2.1 / scale.max(0.45);
    let cover = (0.5 - dist / halo.max(0.001)).clamp(0.0, 1.0);
    if cover <= 0.0 {
        return (glam::Vec3::ZERO, 0.0);
    }
    if dist > ink {
        return (rgb(0xFFFCFE), cover * ((halo - dist) / (halo - ink)).clamp(0.0, 1.0));
    }
    if dist > 0.0 {
        let edge = (dist / ink).clamp(0.0, 1.0);
        let body = lit(kind, p, colour, gloss, age);
        return (body.lerp(rgb(0x4A3452), edge), cover);
    }
    (lit(kind, p, colour, gloss, age), 1.0)
}

fn lit(kind: u8, p: Vec2, colour: glam::Vec3, gloss: f32, age: f32) -> glam::Vec3 {
    let e = 0.35;
    let dx = surface(kind, p + Vec2::X * e, age).0 - surface(kind, p - Vec2::X * e, age).0;
    let dy = surface(kind, p + Vec2::Y * e, age).0 - surface(kind, p - Vec2::Y * e, age).0;
    let flat = Vec2::new(dx, dy).normalize_or(Vec2::NEG_Y);
    let dist = surface(kind, p, age).0;
    let rise = (-dist / 7.0).clamp(0.0, 1.0);
    let z = (1.0 - (1.0 - rise) * (1.0 - rise)).sqrt();
    let normal = glam::vec3(flat.x * (1.0 - z * 0.35), flat.y * (1.0 - z * 0.35), z.max(0.18)).normalize();
    let ao = (0.42 + 0.58 * rise) * (0.78 + 0.22 * (0.5 - p.y / 28.0).clamp(0.0, 1.0));
    let mut shaded = glow(colour, normal, ao);
    let light = glam::vec3(-0.42, -0.55, 0.72).normalize();
    let half = (light + glam::Vec3::Z).normalize();
    let shine = normal.dot(half).max(0.0).powf(28.0) * gloss;
    shaded = (shaded + glam::Vec3::splat(shine)).min(glam::Vec3::ONE);
    shaded
}

fn glow(colour: glam::Vec3, normal: glam::Vec3, ao: f32) -> glam::Vec3 {
    let light = glam::vec3(-0.392, -0.522, 0.757);
    let sun = normal.dot(light);
    let cool = colour * glam::vec3(0.77, 0.70, 0.88) + glam::vec3(0.020, 0.005, 0.045);
    let t = ((sun + 0.60) / 1.05).clamp(0.0, 1.0);
    let lift = t * t * (3.0 - 2.0 * t);
    cool.lerp(colour, lift * (0.40 + 0.60 * ao))
}

fn surface(kind: u8, p: Vec2, age: f32) -> (f32, glam::Vec3, f32) {
    match kind {
        1 => rubber(p),
        2 => yarn(p),
        3 => mouse(p),
        4 => feather(p, age),
        5 => carrot(p),
        6 => fish(p),
        7 => bone(p),
        8 => duck(p, age),
        _ => bell(p, age),
    }
}

fn rubber(p: Vec2) -> (f32, glam::Vec3, f32) {
    let d = p.length() - 12.0;
    let stripe = (p.y.abs() - 1.7).abs();
    let colour = if p.y.abs() < 2.1 && d < 0.0 { rgb(0xFFF4F7) } else { rgb(0xFF6B8A) };
    let _ = stripe;
    (d, colour, 0.85)
}

fn yarn(p: Vec2) -> (f32, glam::Vec3, f32) {
    let fluff = 0.55 * (p.x * 1.7).sin() * (p.y * 1.9).cos() + 0.35 * ((p.x + p.y) * 3.4).sin();
    let d = p.length() - 11.4 - fluff * 0.45;
    let ang = p.y.atan2(p.x);
    let strand = ((ang * 5.0 + p.length() * 0.85).sin()).abs();
    let wrap = ((ang * 3.0 - p.length() * 1.15).cos()).abs();
    let groove = strand.min(wrap);
    let base = rgb(0xF4B7C8).lerp(rgb(0xE0899A), 1.0 - groove);
    let colour = if groove < 0.22 { base * 0.78 } else { base };
    (d, colour, 0.08)
}

fn mouse(p: Vec2) -> (f32, glam::Vec3, f32) {
    let body = ellipse(p, Vec2::new(1.0, 0.6), Vec2::new(9.2, 6.2));
    let ear_l = ellipse(p, Vec2::new(3.6, 7.4), Vec2::new(3.0, 3.4));
    let ear_r = ellipse(p, Vec2::new(7.8, 6.6), Vec2::new(2.6, 3.0));
    let inner_l = ellipse(p, Vec2::new(4.2, 6.1), Vec2::new(1.7, 2.0));
    let inner_r = ellipse(p, Vec2::new(7.6, 5.0), Vec2::new(1.5, 1.7));
    let mut d = smin(body, ear_l.min(ear_r), 0.7);
    let mut colour = rgb(0xE7D3C4);
    if ear_l.min(ear_r) < body + 0.2 {
        colour = rgb(0xF0C4CC);
    }
    if inner_l.min(inner_r) < 0.0 {
        colour = rgb(0xF6D5DC);
    }
    let tail = tail_curve(p);
    if tail < d {
        d = tail;
        colour = rgb(0xE2B7A4);
    }
    let eye = (p - Vec2::new(6.2, 1.1)).length() - 1.15;
    if eye < 0.2 && body < 1.0 {
        colour = rgb(0x3A2A32);
    }
    let nose = (p - Vec2::new(10.0, 0.5)).length() - 1.05;
    if nose < 0.15 {
        d = d.min(nose);
        colour = rgb(0xF0A0B0);
    }
    (d, colour, 0.12)
}

fn tail_curve(p: Vec2) -> f32 {
    let mut d = 8.0f32;
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let at = Vec2::new(-8.0 - t * 10.0, -1.2 - (t * 3.2).sin() * 2.4);
        d = d.min((p - at).length() - (1.15 - t * 0.45));
    }
    d
}

fn feather(p: Vec2, age: f32) -> (f32, glam::Vec3, f32) {
    let sway = (age * 8.0).sin() * 0.8;
    let q = Vec2::new(p.x - sway, p.y);
    let vane = ellipse(q, Vec2::new(0.0, -1.5), Vec2::new(5.2, 13.5));
    let quill = ellipse(q, Vec2::new(0.0, 8.5), Vec2::new(0.85, 7.2));
    let d = vane.min(quill);
    let barb = ((q.y * 1.7 + q.x.abs() * 2.4).sin()).abs();
    let mut colour = rgb(0xD7C4F6).lerp(rgb(0xF4EEFF), barb * 0.45);
    if q.x.abs() < 0.7 && q.y > -10.0 {
        colour = rgb(0xF3E2A8);
    }
    if quill < vane {
        colour = rgb(0xE7C56A);
    }
    (d, colour, 0.18)
}

fn carrot(p: Vec2) -> (f32, glam::Vec3, f32) {
    let taper = (1.0 - ((2.0 - p.y) / 16.0).clamp(0.0, 1.0)) * 5.2 + 1.6;
    let body = ellipse(p, Vec2::new(0.0, -2.0), Vec2::new(taper, 11.5));
    let leaf_a = ellipse(p, Vec2::new(-3.1, 10.6), Vec2::new(1.5, 4.8));
    let leaf_b = ellipse(p, Vec2::new(0.0, 12.0), Vec2::new(1.45, 5.4));
    let leaf_c = ellipse(p, Vec2::new(3.1, 10.6), Vec2::new(1.5, 4.8));
    let leaves = leaf_a.min(leaf_b).min(leaf_c);
    let d = smin(body, leaves, 0.7);
    let ridge = ((p.y * 1.15).sin()).abs();
    let mut colour = rgb(0xF0A15A).lerp(rgb(0xE07A3A), ridge * 0.55);
    if leaves < body {
        colour = rgb(0x8FCB8A).lerp(rgb(0x6EAE72), (p.x * 0.8).sin().abs());
    }
    (d, colour, 0.16)
}

fn fish(p: Vec2) -> (f32, glam::Vec3, f32) {
    let body = ellipse(p, Vec2::new(1.5, 0.2), Vec2::new(10.5, 6.2));
    let tail = ellipse(p, Vec2::new(-11.4, -2.6), Vec2::new(3.6, 2.8)).min(ellipse(
        p,
        Vec2::new(-11.4, 2.8),
        Vec2::new(3.6, 2.8),
    ));
    let fin = ellipse(p, Vec2::new(1.0, 6.2), Vec2::new(3.4, 2.4));
    let side = ellipse(p, Vec2::new(2.2, -3.4), Vec2::new(3.2, 1.8));
    let d = smin(smin(body, tail, 1.0), smin(fin, side, 0.8), 0.9);
    let mut colour = rgb(0x9FCDF3);
    if tail < body {
        colour = rgb(0x7EB6E4);
    }
    if fin.min(side) < body {
        colour = rgb(0x86C0EA);
    }
    let stitch = ((p.x * 1.8).sin() > 0.35) && (p.y + 1.6).abs() < 0.45 && body < 0.0;
    if stitch {
        colour = rgb(0x5E8FB8);
    }
    if (p - Vec2::new(7.4, 1.3)).length() < 1.25 {
        colour = rgb(0x2E3340);
    }
    (d, colour, 0.2)
}

fn bone(p: Vec2) -> (f32, glam::Vec3, f32) {
    let shaft = ellipse(p, Vec2::ZERO, Vec2::new(9.5, 2.7));
    let ends = [Vec2::new(-10.2, -2.5), Vec2::new(-10.2, 2.5), Vec2::new(10.2, -2.5), Vec2::new(10.2, 2.5)];
    let mut d = shaft;
    for end in ends {
        d = smin(d, (p - end).length() - 3.5, 1.0);
    }
    (d, rgb(0xFF8F78), 0.28)
}

fn duck(p: Vec2, age: f32) -> (f32, glam::Vec3, f32) {
    let bob = (age * 10.0).sin() * 0.35;
    let q = p - Vec2::new(0.0, bob);
    let body = ellipse(q, Vec2::new(-1.0, -2.2), Vec2::new(9.4, 6.2));
    let head = (q - Vec2::new(5.4, 5.6)).length() - 4.6;
    let beak = ellipse(q, Vec2::new(10.2, 4.8), Vec2::new(3.3, 1.45));
    let d = smin(smin(body, head, 1.2), beak, 0.6);
    let mut colour = rgb(0xF6E27A);
    if beak < head.min(body) {
        colour = rgb(0xF0A04A);
    }
    if (q - Vec2::new(6.6, 6.6)).length() < 1.05 {
        colour = rgb(0x2C2830);
    }
    (d, colour, 0.72)
}

fn bell(p: Vec2, age: f32) -> (f32, glam::Vec3, f32) {
    let jingle = if age <= 0.0 { 0.0 } else { (age * 18.0).sin() * 0.4 };
    let q = p - Vec2::new(jingle, 0.0);
    let d = q.length() - 11.6;
    let slot = ellipse(q, Vec2::new(0.0, -4.4), Vec2::new(1.15, 3.1)) < 0.0;
    let colour = if slot { rgb(0x8A6230) } else { rgb(0xF0D36A) };
    (d, colour, 0.9)
}

fn ellipse(p: Vec2, at: Vec2, radii: Vec2) -> f32 {
    let q = (p - at) / radii;
    (q.length() - 1.0) * radii.min_element()
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

fn rgb(hex: u32) -> glam::Vec3 {
    crate::anatomy::rgb(hex)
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
    u32::from_le_bytes([mix(colour.x, br), mix(colour.y, bg), mix(colour.z, bb), (out_a * 255.0) as u8])
}

fn blob_count(kind: u8) -> u8 {
    match kind {
        2 | 3 | 5 | 6 | 7 => 2,
        8 => 3,
        _ => 1,
    }
}

fn radius(kind: u8) -> f32 {
    match kind {
        4 => 8.0,
        _ => 12.0,
    }
}

fn rest_gap(kind: u8) -> f32 {
    match kind {
        4 => 8.0,
        _ => 10.0,
    }
}

fn spring(kind: u8) -> f32 {
    match kind {
        5 | 6 => 0.18,
        8 => 0.12,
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
        assert!(!NAMES.contains(&"Cardboard Box"));
    }

    #[test]
    fn every_toy_paints_a_shaded_shape_with_an_outline() {
        for kind in 1..=COUNT as u8 {
            let body = Body::spawn(kind, Vec2::new(120.0, 120.0));
            let mut layer = Layer::new(240, 240);
            body.paint(&mut layer, 8.0);
            let painted = layer.pixels.iter().filter(|p| **p >> 24 > 40).count();
            assert!(painted > 800, "{} painted {painted}", NAMES[(kind - 1) as usize]);
            let rim = layer.pixels.iter().filter(|p| {
                let [r, g, b, a] = p.to_le_bytes();
                a > 80 && u16::from(r) + u16::from(g) + u16::from(b) < 280
            });
            assert!(rim.count() > 20, "{} needs the pet outline", NAMES[(kind - 1) as usize]);
        }
        let bone = Body::spawn(7, Vec2::new(120.0, 120.0));
        let mut layer = Layer::new(240, 240);
        bone.paint(&mut layer, 8.0);
        let bright = layer.pixels.iter().filter(|p| {
            let [r, g, b, a] = p.to_le_bytes();
            a > 200 && r > 180 && r > g + 30 && r > b + 20
        });
        assert!(bright.count() > 400, "the bone should read as a bright shape");
    }
}
