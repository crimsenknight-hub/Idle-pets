use crate::anatomy::*;
use crate::model::{field, on_head};
use crate::sdf::Shape;
use crate::wear::trunk;
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

fn part(bone: usize, shape: Shape, hex: u32) -> Part {
    Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.022 }
}

fn fine(bone: usize, shape: Shape, hex: u32) -> Part {
    Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.010 }
}

fn ball(bone: usize, c: Vec3, r: Vec3, hex: u32) -> Part {
    part(bone, Shape::Ball { c, r, q: Quat::IDENTITY }, hex)
}

fn spun(bone: usize, c: Vec3, r: Vec3, q: Quat, hex: u32) -> Part {
    part(bone, Shape::Ball { c, r, q }, hex)
}

fn cone(bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, hex: u32) -> Part {
    part(bone, Shape::Cone { a, b, ra, rb, flat: Vec3::X, squash: 1.0 }, hex)
}

fn sit(bare: &[Part], from: Vec3, dir: Vec3, extra: f32) -> Vec3 {
    let dir = dir.normalize_or_zero();
    let mut r = 0.01;
    while r < 0.7 && field(bare, from + dir * r) < 0.0 {
        r += 0.006;
    }
    from + dir * (r + extra)
}

fn level_swim(b: &Blueprint) -> bool {
    let along = b.spine.atlas - b.spine.neck;
    b.swim.is_some() && along.x > along.z.abs()
}

fn bird(b: &Blueprint) -> bool {
    b.wing.is_some() && b.swim.is_none()
}

fn size(b: &Blueprint) -> f32 {
    let s = b.neck_ring.max(0.11);
    if level_swim(b) { (s * 0.58).clamp(0.09, 0.13) } else { s }
}

fn chest_of(b: &Blueprint) -> Vec3 {
    if level_swim(b) {
        b.spine.waist.lerp(b.spine.neck, 0.22)
    } else {
        b.spine.neck.lerp(b.spine.waist, 0.32)
    }
}

fn back_of(b: &Blueprint) -> Vec3 {
    if level_swim(b) {
        b.spine.waist.lerp(b.spine.neck, 0.18)
    } else {
        b.spine.neck.lerp(b.spine.waist, 0.40)
    }
}

fn lens_q(n: Vec3) -> Quat {
    let face = (n.normalize_or_zero() * 0.18 + Vec3::X).normalize_or_zero();
    Quat::from_rotation_arc(Vec3::Z, face)
}

fn eyes(b: &Blueprint) -> [(Vec3, Vec3); 2] {
    [1.0, -1.0].map(|side| {
        let (p, n) = on_head(b, b.face.eye_az * side, b.face.eye_el);
        if b.swim.is_some() {
            let az = (b.face.eye_az * side).to_radians();
            let el = b.face.eye_el.to_radians();
            let dir = vec3(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
            let shell = b.head_centre
                + vec3(dir.x * b.head_radius.x, dir.y * b.head_radius.y, dir.z * b.head_radius.z);
            let n = (shell - b.head_centre).normalize_or_zero();
            (shell + n * 0.012, n)
        } else {
            (p + n * 0.006, n)
        }
    })
}

fn glasses_bridge(parts: &mut Vec<Part>, b: &Blueprint, left: Vec3, right: Vec3, hex: u32, thick: f32) {
    if (left - right).length() > b.head_radius.y * 1.12 {
        return;
    }
    parts.push(cone(HEAD, left, right, thick, thick, hex));
}

fn round_frames(parts: &mut Vec<Part>, p: Vec3, n: Vec3, major: f32, hex: u32) {
    let q = lens_q(n);
    let bead = if major < 0.048 { (major * 0.20).max(0.008) } else { (major * 0.22).max(0.014) };
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        let at = p + q * vec3(a.cos() * major, a.sin() * major, 0.0);
        parts.push(fine(HEAD, Shape::Ball { c: at, r: Vec3::splat(bead), q: Quat::IDENTITY }, hex));
    }
}

fn temples(parts: &mut Vec<Part>, p: Vec3, n: Vec3, major: f32, hex: u32, side: f32) {
    let q = lens_q(n);
    let outer = p + q * vec3(0.0, side * major, 0.0);
    let back = outer + vec3(-major * 0.72, side * major * 0.22, major * 0.04);
    parts.push(cone(HEAD, outer, back, major * 0.16, major * 0.12, hex));
}

fn wing_pair(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, span: f32, lift: f32, slim: f32) {
    let bare = trunk(b);
    let s = size(b);
    let span = span
        * if bird(b) {
            0.56
        } else if b.swim.is_some() {
            0.86
        } else {
            1.12
        };
    let lift = lift * if bird(b) { 0.72 } else { 1.0 };
    for side in [1.0, -1.0] {
        let shoulder = sit(&bare, back_of(b), vec3(-0.12, side * 0.96, 0.64), s * 0.06);
        let dir = vec3(-0.30, side * 0.92, 0.24).normalize();
        let tilt = Quat::from_rotation_arc(Vec3::X, dir);
        parts.push(spun(
            THORAX,
            shoulder + dir * s * span * 0.42,
            vec3(s * span * 0.58, s * slim.max(0.18), s * 0.44),
            tilt,
            hex,
        ));
        parts.push(spun(
            THORAX,
            shoulder + dir * s * span * 0.82 + Vec3::Z * s * lift * 0.16,
            vec3(s * span * 0.36, s * 0.16, s * 0.30),
            tilt,
            hex,
        ));
        parts.push(ball(THORAX, shoulder, vec3(s * 0.16, s * 0.14, s * 0.16), hex));
    }
}

pub(super) fn extra(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    let bare = trunk(b);
    let s = size(b);
    let hr = b.head_radius;
    match design {
        1 => {
            let eyes = eyes(b);
            let mut major =
                (b.face.eye_size.x.max(b.face.eye_size.y) * 1.85).max(hr.y * 0.20).min(hr.y * 0.30);
            if b.swim.is_some() {
                major = major.min(b.face.eye_size.y * 1.45);
            }
            for (i, (p, n)) in eyes.into_iter().enumerate() {
                round_frames(parts, p, n, major, hex);
                temples(parts, p, n, major, hex, if i == 0 { 1.0 } else { -1.0 });
            }
            glasses_bridge(parts, b, eyes[0].0, eyes[1].0, hex, 0.016);
        }
        2 => {
            let eyes = eyes(b);
            let mut w = (b.face.eye_size.y * 1.90).max(hr.y * 0.22).min(hr.y * 0.32);
            if b.swim.is_some() {
                w = w.min(b.face.eye_size.y * 1.70);
            }
            for (i, (p, n)) in eyes.into_iter().enumerate() {
                parts.push(spun(HEAD, p + n * 0.008, vec3(0.022, w, w * 0.78), lens_q(n), hex));
                temples(parts, p, n, w * 0.72, hex, if i == 0 { 1.0 } else { -1.0 });
            }
            glasses_bridge(parts, b, eyes[0].0, eyes[1].0, hex, 0.018);
        }
        3 => {
            let eyes = eyes(b);
            let mut w = (b.face.eye_size.y * 1.80).max(hr.y * 0.20).min(hr.y * 0.30);
            if b.swim.is_some() {
                w = w.min(b.face.eye_size.y * 1.55);
            }
            for (i, (p, n)) in eyes.into_iter().enumerate() {
                let q = lens_q(n);
                let up = q * Vec3::Y;
                let side = q * Vec3::X;
                parts.push(ball(HEAD, p + up * w * 0.30 + side * w * 0.26, Vec3::splat(w * 0.50), hex));
                parts.push(ball(HEAD, p + up * w * 0.30 - side * w * 0.26, Vec3::splat(w * 0.50), hex));
                parts.push(cone(HEAD, p + up * w * 0.14, p - up * w * 0.62, w * 0.46, w * 0.10, hex));
                temples(parts, p, n, w * 0.70, hex, if i == 0 { 1.0 } else { -1.0 });
            }
            glasses_bridge(parts, b, eyes[0].0, eyes[1].0, hex, 0.016);
        }
        4 => {
            let eyes = eyes(b);
            let mut w = (b.face.eye_size.y * 1.80).max(hr.y * 0.20).min(hr.y * 0.30);
            if b.swim.is_some() {
                w = w.min(b.face.eye_size.y * 1.55);
            }
            for (i, (p, n)) in eyes.into_iter().enumerate() {
                round_frames(parts, p, n, w * 0.62, hex);
                parts.push(ball(HEAD, p, Vec3::splat(w * 0.22), hex));
                let q = lens_q(n);
                for k in 0..5 {
                    let a = k as f32 / 5.0 * TAU;
                    let tip = p + q * vec3(a.cos() * w * 0.88, a.sin() * w * 0.88, 0.0);
                    parts.push(cone(HEAD, p, tip, w * 0.20, w * 0.07, hex));
                }
                temples(parts, p, n, w * 0.70, hex, if i == 0 { 1.0 } else { -1.0 });
            }
            glasses_bridge(parts, b, eyes[0].0, eyes[1].0, hex, 0.016);
        }
        5 => {
            let c = sit(&bare, b.head_centre, vec3(0.08, -1.0, 0.30), hr.x * 0.20);
            parts.push(cone(
                HEAD,
                c,
                c + vec3(0.0, -hr.y * 0.46, hr.z * 0.08),
                hr.y * 0.10,
                hr.y * 0.26,
                hex,
            ));
            parts.push(cone(
                HEAD,
                c,
                c + vec3(0.0, -hr.y * 0.10, hr.z * 0.40),
                hr.y * 0.10,
                hr.y * 0.24,
                hex,
            ));
            parts.push(ball(HEAD, c + vec3(0.0, -hr.y * 0.06, 0.0), Vec3::splat(hr.y * 0.14), 0xFFD1DE));
        }
        6 => {
            wing_pair(parts, b, hex, 1.85, 0.72, 0.18);
            let root = sit(&bare, back_of(b), Vec3::Z, s * 0.12);
            parts.push(ball(THORAX, root, Vec3::splat(s * 0.16), 0xF6E27A));
        }
        7 => {
            wing_pair(parts, b, hex, 2.15, 0.55, 0.22);
            let reach = if bird(b) {
                0.48
            } else if b.swim.is_some() {
                0.62
            } else {
                0.85
            };
            let bare_root = sit(&bare, back_of(b), Vec3::Z, s * 0.10);
            for side in [1.0, -1.0] {
                parts.push(ball(
                    THORAX,
                    bare_root + vec3(-s * 0.15, side * s * reach, s * 0.15),
                    vec3(s * 0.18, s * reach * 0.65, s * 0.22),
                    0xF7F1EA,
                ));
            }
        }
        8 => {
            let swim = level_swim(b);
            let pack = sit(&bare, back_of(b), vec3(-0.90, 0.0, 0.48), s * if swim { 0.26 } else { 0.18 });
            let pack_r =
                if swim { vec3(s * 0.64, s * 0.88, s * 0.80) } else { vec3(s * 0.56, s * 0.80, s * 0.74) };
            parts.push(ball(THORAX, pack, pack_r, hex));
            for side in [1.0, -1.0] {
                let shoulder = sit(&bare, chest_of(b), vec3(0.08, side * 0.78, 0.42), s * 0.08);
                let strap = sit(&bare, chest_of(b), vec3(0.62, side * 0.38, -0.18), s * 0.06);
                parts.push(cone(THORAX, strap, shoulder, s * 0.10, s * 0.10, hex));
                parts.push(cone(
                    THORAX,
                    shoulder,
                    pack + vec3(0.0, side * s * 0.22, s * 0.08),
                    s * 0.10,
                    s * 0.10,
                    hex,
                ));
            }
            parts.push(ball(
                THORAX,
                pack + vec3(-s * 0.06, 0.0, s * 0.12),
                vec3(s * 0.16, s * 0.50, s * 0.22),
                0xF7F1EA,
            ));
            parts.push(ball(THORAX, pack + vec3(-s * 0.02, 0.0, -s * 0.08), Vec3::splat(s * 0.10), 0xF0D36A));
        }
        9 => {
            let swim = level_swim(b);
            let bag = sit(&bare, chest_of(b), vec3(-0.10, -1.0, 0.04), s * if swim { 0.62 } else { 0.52 });
            let bag_r =
                if swim { vec3(s * 0.70, s * 0.54, s * 0.66) } else { vec3(s * 0.62, s * 0.50, s * 0.68) };
            parts.push(ball(LUMBAR, bag, bag_r, hex));
            parts.push(ball(
                LUMBAR,
                bag + vec3(s * 0.04, -s * 0.08, s * 0.12),
                vec3(s * 0.28, s * 0.18, s * 0.14),
                0xC4A574,
            ));
            let shoulder = sit(&bare, chest_of(b), vec3(0.18, -0.62, 0.42), s * 0.08);
            let chest = sit(&bare, chest_of(b), vec3(0.58, -0.12, -0.18), s * 0.06);
            parts.push(cone(THORAX, shoulder, chest, s * 0.07, s * 0.07, 0xC4A574));
            parts.push(cone(THORAX, chest, bag, s * 0.07, s * 0.07, 0xC4A574));
            parts.push(ball(THORAX, chest, Vec3::splat(s * 0.08), 0xF0D36A));
        }
        11 => {
            let at = sit(&bare, b.head_centre, vec3(0.10, -1.0, -0.16), hr.y * 0.26);
            parts.push(ball(HEAD, at, vec3(hr.y * 0.16, hr.y * 0.20, hr.y * 0.22), hex));
            parts.push(ball(
                HEAD,
                at + vec3(hr.x * 0.04, -hr.y * 0.06, hr.z * 0.30),
                vec3(hr.y * 0.12, hr.y * 0.16, hr.y * 0.22),
                hex,
            ));
            parts.push(ball(
                HEAD,
                at + vec3(hr.x * 0.04, -hr.y * 0.06, -hr.z * 0.30),
                vec3(hr.y * 0.12, hr.y * 0.16, hr.y * 0.22),
                hex,
            ));
        }
        _ => {
            wing_pair(parts, b, hex, 2.05, 0.62, 0.16);
            let reach = if bird(b) {
                0.52
            } else if b.swim.is_some() {
                0.68
            } else {
                0.95
            };
            let root = sit(&bare, back_of(b), Vec3::Z, s * 0.10);
            for side in [1.0, -1.0] {
                parts.push(ball(
                    THORAX,
                    root + vec3(-s * 0.05, side * s * reach * 0.58, -s * 0.22),
                    vec3(s * 0.12, s * reach * 0.44, s * 0.32),
                    0xF6E27A,
                ));
                parts.push(ball(
                    THORAX,
                    root + vec3(0.0, side * s * reach, s * 0.22),
                    Vec3::splat(s * 0.12),
                    0xF7F1EA,
                ));
            }
        }
    }
}
