use crate::anatomy::*;
use crate::model::{field, on_head};
use crate::sdf::Shape;
use crate::swim::Stroke;
use crate::wear::{AROUND, neck_lean, snug, trunk, turned, wrap};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

fn part(bone: usize, shape: Shape, hex: u32) -> Part {
    Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.024 }
}

fn ball(bone: usize, c: Vec3, r: Vec3, hex: u32) -> Part {
    part(bone, Shape::Ball { c, r, q: Quat::IDENTITY }, hex)
}

fn cone(bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, hex: u32) -> Part {
    part(bone, Shape::Cone { a, b, ra, rb, flat: Vec3::X, squash: 1.0 }, hex)
}

fn sheet(bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, flat: Vec3, hex: u32) -> Part {
    part(bone, Shape::Cone { a, b, ra, rb, flat: flat.normalize_or(Vec3::X), squash: 0.34 }, hex)
}

fn petal(bone: usize, c: Vec3, r: Vec3, turn: Vec3, hex: u32) -> Part {
    let q = Quat::from_rotation_z(turn.z) * Quat::from_rotation_y(turn.y) * Quat::from_rotation_x(turn.x);
    part(bone, Shape::Ball { c, r, q }, hex)
}

fn torso_skin(b: &Blueprint) -> Vec<Part> {
    b.parts
        .iter()
        .copied()
        .filter(|p| p.paint != Paint::Quill && matches!(p.bone, PELVIS | LUMBAR | THORAX | NECK))
        .collect()
}

fn head_skin(b: &Blueprint) -> Vec<Part> {
    b.parts.iter().copied().filter(|p| p.paint != Paint::Quill && matches!(p.bone, HEAD | NECK)).collect()
}

fn sit(bare: &[Part], from: Vec3, dir: Vec3, extra: f32) -> Option<Vec3> {
    let dir = dir.normalize_or_zero();
    if dir.length_squared() < 0.5 {
        return None;
    }
    let mut r = 0.008;
    let mut inside = field(bare, from) < 0.0;
    while r < 0.72 {
        let d = field(bare, from + dir * r);
        if inside && d >= 0.0 {
            return Some(from + dir * (r + extra));
        }
        if d < 0.0 {
            inside = true;
        }
        r += 0.005;
    }
    None
}

fn sit_or(bare: &[Part], from: Vec3, dir: Vec3, extra: f32) -> Vec3 {
    sit(bare, from, dir, extra).unwrap_or(from + dir.normalize_or_zero() * extra.max(0.04))
}

fn level_swim(b: &Blueprint) -> bool {
    let along = b.spine.atlas - b.spine.neck;
    b.swim.is_some() && along.x > along.z.abs()
}

fn bird(b: &Blueprint) -> bool {
    b.wing.is_some() && b.swim.is_none()
}

fn upright(b: &Blueprint) -> bool {
    let along = b.spine.neck - b.spine.sacrum;
    along.z.abs() > along.x.abs() * 1.15
}

fn size(b: &Blueprint) -> f32 {
    let s = b.neck_ring.max(0.11);
    if level_swim(b) {
        (s * 0.58).clamp(0.09, 0.13)
    } else if bird(b) {
        (s * 0.86).clamp(0.09, 0.14)
    } else {
        s
    }
}

fn wear_neck(b: &Blueprint) -> (Vec3, Quat) {
    let (mut neck, lean) = neck_lean(b);
    if level_swim(b) {
        neck = neck.lerp(b.spine.waist, 0.62);
    }
    (neck, lean)
}

fn band(parts: &mut Vec<Part>, b: &Blueprint, thick: f32, hex: u32) {
    let (neck, lean) = wear_neck(b);
    let mut thick = thick;
    let mut ring = b.neck_ring;
    if level_swim(b) {
        thick *= 0.70;
        ring *= 0.78;
    }
    let bare = trunk(b);
    let mut looped = snug(&bare, neck, lean, ring);
    for (i, reach) in looped.iter_mut().enumerate() {
        let d = turned(i);
        while *reach < 0.9 && field(&bare, neck + lean * (d * *reach)) < 0.0 {
            *reach += 0.006;
        }
    }
    let on = |i: usize| {
        let d = turned(i);
        neck + lean * (d * (looped[i % AROUND] + thick * 0.25))
    };
    for i in 0..AROUND {
        parts.push(part(NECK, wrap(on(i), on(i + 1), thick), hex));
    }
}

fn spine_at(b: &Blueprint, t: f32) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.42 {
        b.spine.neck.lerp(b.spine.waist, t / 0.42)
    } else {
        b.spine.waist.lerp(b.spine.sacrum, (t - 0.42) / 0.58)
    }
}

fn bone_at(t: f32) -> usize {
    if t < 0.18 {
        NECK
    } else if t < 0.50 {
        THORAX
    } else if t < 0.80 {
        LUMBAR
    } else {
        PELVIS
    }
}

fn ring_frame(b: &Blueprint, t: f32) -> (Vec3, Vec3, Vec3) {
    let mid = spine_at(b, t);
    let ahead = spine_at(b, (t + 0.10).min(1.0)) - spine_at(b, (t - 0.10).max(0.0));
    let along = ahead.normalize_or(if upright(b) { Vec3::Z } else { Vec3::X });
    let helper = if along.z.abs() > 0.82 { Vec3::X } else { Vec3::Z };
    let side = along.cross(helper).normalize_or(Vec3::Y);
    let up = side.cross(along).normalize_or(Vec3::Z);
    (mid, side, up)
}

fn eyes(b: &Blueprint) -> [Vec3; 2] {
    [1.0, -1.0].map(|side| {
        let (p, n) = on_head(b, b.face.eye_az * side, b.face.eye_el);
        if b.swim.is_some() {
            let az = (b.face.eye_az * side).to_radians();
            let el = b.face.eye_el.to_radians();
            let dir = vec3(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
            let shell = b.head_centre
                + vec3(dir.x * b.head_radius.x, dir.y * b.head_radius.y, dir.z * b.head_radius.z);
            let n = (shell - b.head_centre).normalize_or_zero();
            shell + n * 0.012
        } else {
            p + n * b.head_radius.x * 0.06
        }
    })
}

fn hits_face(b: &Blueprint, p: Vec3) -> bool {
    let reach = b.face.eye_size.max_element().max(0.03) * 2.4;
    if eyes(b).into_iter().any(|e| (p - e).length() < reach) {
        return true;
    }
    let local = p - b.head_centre;
    let on_head = local.x.abs() < b.head_radius.x * 1.05
        && local.y.abs() < b.head_radius.y * 1.05
        && local.z.abs() < b.head_radius.z * 1.05;
    if !on_head {
        return false;
    }
    if upright(b) {
        local.z > b.head_radius.z * 0.22
    } else if level_swim(b) {
        local.x > b.head_radius.x * 0.18
    } else {
        local.x > b.head_radius.x * 0.05 && local.z > -b.head_radius.z * 0.15
    }
}

fn hits_ear(b: &Blueprint, p: Vec3) -> bool {
    let ear = b.ear;
    let other = vec3(ear.x, -ear.y, ear.z);
    let r = (b.head_radius.y * 0.38).max(0.04);
    (p - ear).length() < r || (p - other).length() < r
}

fn keep(b: &Blueprint, p: Vec3) -> bool {
    !hits_face(b, p) && !hits_ear(b, p)
}

fn shelled(b: &Blueprint) -> bool {
    b.parts.iter().any(|p| {
        p.bone == LUMBAR
            && matches!(p.shape, Shape::Ball { r, .. } if r.y > 0.20 && r.z > 0.16)
            && b.spine.neck.x - b.spine.sacrum.x < 0.40
    })
}

fn pad(b: &Blueprint) -> f32 {
    if bird(b) || b.swim.is_some() || shelled(b) { 0.024 } else { 0.034 }
}

fn inflate(shape: Shape, extra: f32) -> Shape {
    match shape {
        Shape::Ball { c, r, q } => Shape::Ball { c, r: r + Vec3::splat(extra), q },
        Shape::Cone { a, b, ra, rb, flat, squash } => {
            Shape::Cone { a, b, ra: ra + extra, rb: rb + extra, flat, squash }
        }
        Shape::Ring { c, q, major, minor } => Shape::Ring { c, q, major, minor: minor + extra },
    }
}

fn part_centre(part: &Part) -> Vec3 {
    match part.shape {
        Shape::Ball { c, .. } => c,
        Shape::Cone { a, b, .. } => (a + b) * 0.5,
        Shape::Ring { c, .. } => c,
    }
}

fn near_head(b: &Blueprint, part: &Part) -> bool {
    if matches!(part.bone, HEAD | JAW | EAR_L | EAR_R) {
        if b.swim.is_some() || upright(b) || bird(b) {
            let c = part_centre(part);
            return eyes(b).into_iter().any(|e| (c - e).length() < b.head_radius.max_element() * 0.70)
                || c.z > b.head_centre.z + b.head_radius.z * 0.15;
        }
        return true;
    }
    let c = part_centre(part);
    if b.swim.is_some() {
        let reach = b.head_radius.max_element() * 1.28;
        if (c - b.head_centre).length() < reach || matches!(part.bone, HEAD | JAW | TAIL) {
            return true;
        }
        if (c - b.spine.sacrum).length() < (b.spine.waist - b.spine.sacrum).length() * 0.42 {
            return true;
        }
    }
    eyes(b).into_iter().any(|e| (c - e).length() < b.face.eye_size.max_element().max(0.03) * 1.8)
}

fn wrap_bones(b: &Blueprint, bones: &[usize]) -> Vec<usize> {
    if let Some(swim) = b.swim {
        if matches!(swim.stroke, Stroke::Jet) {
            return vec![LUMBAR, THORAX];
        }
        return bones.iter().copied().filter(|bone| !matches!(*bone, HEAD | JAW | TAIL)).collect();
    }
    bones.to_vec()
}

fn fit_extra(part: &Part, b: &Blueprint, bare: &[Part]) -> f32 {
    let c = part_centre(part);
    let clear = pad(b);
    let mut extra = clear;
    let dirs = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
        vec3(0.7, 0.7, 0.0).normalize(),
        vec3(0.7, -0.7, 0.0).normalize(),
        vec3(-0.7, 0.7, 0.0).normalize(),
        vec3(-0.7, -0.7, 0.0).normalize(),
        vec3(0.0, 0.7, 0.7).normalize(),
        vec3(0.0, -0.7, 0.7).normalize(),
        vec3(0.0, 0.7, -0.7).normalize(),
        vec3(0.0, -0.7, -0.7).normalize(),
        vec3(0.7, 0.0, 0.7).normalize(),
        vec3(-0.7, 0.0, 0.7).normalize(),
        vec3(0.7, 0.0, -0.7).normalize(),
        vec3(-0.7, 0.0, -0.7).normalize(),
    ];
    for dir in dirs {
        let mut part_r = 0.004;
        while part_r < 0.62 && part.shape.distance(c + dir * part_r) < 0.0 {
            part_r += 0.003;
        }
        let mut body_r = 0.004;
        let mut inside = field(bare, c) < 0.0;
        while body_r < 0.62 {
            let d = field(bare, c + dir * body_r);
            if inside && d >= 0.0 {
                break;
            }
            if d < 0.0 {
                inside = true;
            }
            body_r += 0.003;
        }
        if inside {
            extra = extra.max(body_r - part_r + clear);
        }
    }
    let most = if bird(b) || b.swim.is_some() || shelled(b) { 0.046 } else { 0.070 };
    extra.clamp(clear, most)
}

fn wrap_body(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, bones: &[usize]) {
    let bare = torso_skin(b);
    let bones = wrap_bones(b, bones);
    for part in &b.parts {
        if part.paint == Paint::Quill || !bones.contains(&part.bone) || near_head(b, part) {
            continue;
        }
        parts.push(Part {
            bone: part.bone,
            shape: inflate(part.shape, fit_extra(part, b, &bare)),
            paint: Paint::Fixed(rgb(hex)),
            k: part.k.clamp(0.020, 0.036),
        });
    }
}

fn sweater(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    wrap_body(parts, b, hex, &[THORAX, LUMBAR, PELVIS, NECK]);
    band(parts, b, 0.040, hex);
}

fn vest(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    wrap_body(parts, b, hex, &[THORAX, LUMBAR, NECK]);
    band(parts, b, 0.028, hex);
}

fn jacket(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    wrap_body(parts, b, hex, &[THORAX, LUMBAR, NECK]);
    band(parts, b, 0.034, hex);
}

fn onesie(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    wrap_body(parts, b, hex, &[THORAX, LUMBAR, PELVIS, NECK]);
    band(parts, b, 0.036, hex);
}

fn dress(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    wrap_body(parts, b, hex, &[THORAX, LUMBAR, PELVIS, NECK]);
    band(parts, b, 0.026, hex);
    skirt(parts, b, hex, 0.92);
}

fn skirt(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, wide: f32) {
    let bare = torso_skin(b);
    let s = size(b);
    let hip = spine_at(b, 0.78);
    let (_, side, up) = ring_frame(b, 0.78);
    let flare = wide.max(0.7);
    band(parts, b, 0.024, hex);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        let dir = (side * a.cos() + up * a.sin() * 0.42 - up * 0.22).normalize_or_zero();
        let at = sit_or(&bare, hip, dir, s * 0.10);
        if !keep(b, at) {
            continue;
        }
        let out = dir * s * 0.34 * flare;
        let down = -up * s * 0.16;
        parts.push(petal(
            LUMBAR,
            at + out * 0.62,
            vec3(s * 0.18, s * 0.40 * flare, s * 0.09),
            vec3(a.sin() * 0.28, 0.42, a),
            hex,
        ));
        parts.push(petal(
            PELVIS,
            at + out * 1.12 + down,
            vec3(s * 0.15, s * 0.36 * flare, s * 0.07),
            vec3(a.sin() * 0.40, 0.78, a),
            hex,
        ));
        parts.push(ball(LUMBAR, at, vec3(s * 0.14, s * 0.16, s * 0.10), hex));
    }
}

fn cape(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, length: f32, clasp: u32) {
    let bare = torso_skin(b);
    let s = size(b);
    band(parts, b, 0.028, clasp);
    let hang = cape_hang(b);
    let long = length.clamp(0.85, 1.35);
    let (_, side, up) = ring_frame(b, 0.22);
    let yoke = hang[0] + Vec3::X * s * 0.18 + up * s * 0.04;
    parts.push(ball(THORAX, yoke, vec3(s * 0.22, s * 0.78, s * 0.20), hex));
    for i in 0..DRAPE_LINKS {
        let a = hang[i];
        let c = hang[i] + (hang[i + 1] - hang[i]) * long;
        let wide = s * (1.08 + 0.34 * i as f32) * (0.90 + 0.10 * long);
        let bone = DRAPE + i;
        parts.push(sheet(bone, a, c, wide, wide * 1.10, Vec3::X, hex));
        parts.push(sheet(
            bone,
            a + side * wide * 0.42,
            c + side * wide * 0.50,
            wide * 0.42,
            wide * 0.48,
            Vec3::X,
            hex,
        ));
        parts.push(sheet(
            bone,
            a - side * wide * 0.42,
            c - side * wide * 0.50,
            wide * 0.42,
            wide * 0.48,
            Vec3::X,
            hex,
        ));
        for sign in [1.0, -1.0] {
            let mid = a.lerp(c, 0.55) + side * sign * wide * 0.92;
            parts.push(ball(bone, mid, vec3(s * 0.16, s * 0.22, s * 0.28 * long), hex));
        }
    }
    let hem = hang[DRAPE_LINKS - 1].lerp(hang[DRAPE_LINKS], long);
    parts.push(sheet(
        DRAPE + DRAPE_LINKS - 1,
        hem + Vec3::Z * s * 0.04,
        hem - Vec3::Z * s * 0.10,
        s * 1.22 * long,
        s * 1.28 * long,
        Vec3::X,
        hex,
    ));
    let clasp_at = sit_or(
        &bare,
        spine_at(b, 0.10),
        Vec3::Z * 0.15 + (b.spine.neck - b.spine.waist).normalize_or(Vec3::X) * 0.55,
        s * 0.10,
    );
    parts.push(ball(NECK, clasp_at, Vec3::splat(s * 0.15), clasp));
}

fn robe_sleeves(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    if bird(b) || b.swim.is_some() {
        return;
    }
    let s = size(b);
    for leg in 0..2 {
        let bent = b.standing(leg);
        let [_, top, knee, ..] = bent.at;
        parts.push(cone(limb(leg, UPPER), top, knee, s * 0.42, s * 0.34, hex));
        parts.push(ball(limb(leg, UPPER), top.lerp(knee, 0.2), Vec3::splat(s * 0.28), hex));
    }
}

fn hood(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    let bare = head_skin(b);
    let hr = b.head_radius;
    let back_dir = if upright(b) { vec3(-0.15, 0.0, 0.15) } else { vec3(-0.78, 0.0, 0.38) };
    if let Some(back) = sit(&bare, b.head_centre, back_dir, hr.x * 0.08)
        && (keep(b, back) || (back - b.head_centre).dot(back_dir) > 0.0)
    {
        parts.push(ball(
            HEAD,
            back + vec3(-hr.x * 0.12, 0.0, hr.z * 0.18),
            vec3(hr.x * 0.62, hr.y * 0.86, hr.z * 0.70),
            hex,
        ));
    }
    let nape = b.spine.neck.lerp(b.spine.atlas, 0.55);
    if let Some(p) = sit(&bare, nape, vec3(-0.88, 0.0, 0.12), hr.z * 0.08) {
        parts.push(ball(HEAD, p, vec3(hr.x * 0.42, hr.y * 0.62, hr.z * 0.36), hex));
    }
    for side in [1.0, -1.0] {
        if let Some(p) = sit(&bare, b.head_centre, vec3(-0.22, side * 0.92, 0.08), hr.y * 0.06)
            && !hits_face(b, p)
        {
            parts.push(ball(HEAD, p, vec3(hr.x * 0.30, hr.y * 0.22, hr.z * 0.40), hex));
        }
    }
    band(parts, b, 0.038, hex);
}

fn star(parts: &mut Vec<Part>, bone: usize, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(bone, at, Vec3::splat(s * 0.42), hex));
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        parts.push(cone(
            bone,
            at,
            at + vec3(a.cos() * s, a.sin() * s * 0.35, a.sin() * s),
            s * 0.16,
            s * 0.06,
            hex,
        ));
    }
}

fn flower(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at, Vec3::splat(s * 0.38), 0xF6E27A));
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        parts.push(ball(
            NECK,
            at + vec3(a.cos() * s * 0.42, a.sin() * s * 0.42, 0.0),
            vec3(s * 0.28, s * 0.28, s * 0.16),
            hex,
        ));
    }
}

fn chest_mark(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, r: f32) {
    let bare = torso_skin(b);
    let (mid, _, up) = ring_frame(b, 0.28);
    let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
    let at = sit_or(&bare, mid, along * 0.82 - up * 0.18, size(b) * 0.10);
    if keep(b, at) {
        parts.push(ball(THORAX, at, Vec3::splat(r), hex));
    }
}

fn spots(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, n: usize, r: f32) {
    let bare = torso_skin(b);
    for i in 0..n {
        let t = 0.18 + (i as f32 + 0.5) / n as f32 * 0.55;
        let (mid, side, up) = ring_frame(b, t);
        let dir = (side * ((i as f32 * 1.7).sin())
            + up * 0.35
            + (b.spine.neck - b.spine.waist).normalize_or(Vec3::X) * 0.55)
            .normalize_or_zero();
        let at = sit_or(&bare, mid, dir, size(b) * 0.10);
        if keep(b, at) {
            parts.push(ball(bone_at(t), at, Vec3::splat(r * 1.7), hex));
        }
    }
}

fn stripes(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, n: usize) {
    let bare = torso_skin(b);
    let s = size(b);
    for i in 0..n {
        let t = 0.16 + i as f32 / n as f32 * 0.58;
        let (mid, side, up) = ring_frame(b, t);
        for dir in [side, -side, up, -up * 0.2 + side * 0.0] {
            let at = sit_or(&bare, mid, dir, s * 0.08);
            if keep(b, at) {
                parts.push(ball(bone_at(t), at, vec3(s * 0.16, s * 0.42, s * 0.16), hex));
            }
        }
        let back =
            sit_or(&bare, mid, -((b.spine.neck - b.spine.waist).normalize_or(Vec3::X)) + up * 0.2, s * 0.08);
        parts.push(ball(bone_at(t), back, vec3(s * 0.16, s * 0.72, s * 0.16), hex));
    }
}

fn hood_eyes(parts: &mut Vec<Part>, b: &Blueprint) {
    let hr = b.head_radius;
    for side in [1.0, -1.0] {
        let at = b.head_centre + vec3(-hr.x * 0.15, side * hr.y * 0.55, hr.z * 0.42);
        parts.push(ball(HEAD, at, Vec3::splat(hr.y * 0.16), 0xF7F1EA));
        parts.push(ball(HEAD, at + vec3(hr.x * 0.04, 0.0, 0.0), Vec3::splat(hr.y * 0.08), 0x41335A));
    }
}

fn hood_ears(parts: &mut Vec<Part>, b: &Blueprint, hex: u32, tall: f32) {
    let hr = b.head_radius;
    for side in [1.0, -1.0] {
        let base = b.head_centre + vec3(-hr.x * 0.10, side * hr.y * 0.42, hr.z * 0.55);
        parts.push(ball(HEAD, base, vec3(hr.x * 0.22, hr.y * 0.18, hr.z * 0.20), hex));
        parts.push(cone(
            HEAD,
            base,
            base + vec3(-hr.x * 0.04, side * hr.y * 0.08, hr.z * 0.62 * tall),
            hr.y * 0.20,
            hr.y * 0.08,
            hex,
        ));
    }
}

fn apron(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    apron_front(parts, b, hex);
    wrap_body(parts, b, hex, &[LUMBAR, PELVIS]);
}

fn apron_front(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    let bare = torso_skin(b);
    let s = size(b);
    band(parts, b, 0.028, hex);
    let (mid, _, up) = ring_frame(b, 0.32);
    let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
    let bib = sit_or(&bare, mid, along * 0.55 - up * 0.55, s * 0.10);
    if keep(b, bib) {
        parts.push(ball(THORAX, bib, vec3(s * 0.50, s * 0.70, s * 0.42), hex));
    }
    let hip = sit_or(&bare, spine_at(b, 0.72), along * 0.25 - up * 0.70, s * 0.10);
    parts.push(ball(LUMBAR, hip, vec3(s * 0.46, s * 0.82, s * 0.30), hex));
}

fn vest_front(parts: &mut Vec<Part>, b: &Blueprint, hex: u32) {
    let bare = torso_skin(b);
    let s = size(b);
    band(parts, b, 0.028, hex);
    for t in [0.26, 0.42, 0.58] {
        let (mid, side, up) = ring_frame(b, t);
        for sign in [1.0, -1.0] {
            let at = sit_or(&bare, mid, side * sign * 0.92 - up * 0.08, s * 0.16);
            if keep(b, at) {
                parts.push(ball(THORAX, at, vec3(s * 0.30, s * 0.16, s * 0.34), hex));
            }
        }
        let chest = sit_or(&bare, mid, -up * 0.95, s * 0.16);
        if keep(b, chest) {
            parts.push(ball(THORAX, chest, vec3(s * 0.24, s * 0.40, s * 0.30), hex));
        }
    }
}

pub fn cover_kind(design: u8) -> u8 {
    if matches!(design, 7 | 14 | 33 | 38 | 44 | 51 | 56 | 67 | 68) {
        1
    } else if matches!(
        design,
        11 | 13
            | 15
            | 17
            | 18
            | 29
            | 19
            | 20
            | 21
            | 22
            | 23
            | 24
            | 25
            | 26
            | 27
            | 28
            | 30
            | 31
            | 32
            | 35
            | 39
            | 40
            | 42
            | 43
            | 45
            | 46
            | 47
            | 48
            | 49
            | 50
            | 52
            | 53
            | 54
            | 55
            | 57
            | 58
            | 59
            | 60
            | 61
            | 62
            | 63
            | 65
            | 66
            | 69
            | 70
    ) {
        2
    } else {
        0
    }
}

pub fn covers_torso(design: u8) -> bool {
    cover_kind(design) > 0
}

pub(super) fn clothes(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    let (neck, lean) = wear_neck(b);
    let bare = torso_skin(b);
    let ring = if level_swim(b) { b.neck_ring * 0.78 } else { b.neck_ring };
    let looped = snug(&bare, neck, lean, ring);
    let s = size(b);
    match design {
        1 => {
            band(parts, b, 0.036, hex);
            let tip = sit_or(&bare, neck, lean * vec3(0.62, 0.0, -0.78), s * 0.14);
            parts.push(cone(NECK, tip, tip + lean * vec3(0.08, 0.0, -s * 0.95), s * 0.42, s * 0.08, hex));
            parts.push(ball(NECK, tip + lean * vec3(0.06, 0.0, -s * 0.28), Vec3::splat(s * 0.12), 0xF7F1EA));
            parts.push(ball(
                NECK,
                tip + lean * vec3(0.04, s * 0.16, -s * 0.48),
                Vec3::splat(s * 0.08),
                0xE4576A,
            ));
            parts.push(ball(
                NECK,
                tip + lean * vec3(0.04, -s * 0.14, -s * 0.52),
                Vec3::splat(s * 0.07),
                0xE4576A,
            ));
        }
        2 => {
            band(parts, b, 0.026, hex);
            let knot = sit_or(&bare, neck, lean * vec3(0.95, 0.0, -0.18), s * 0.20);
            parts.push(cone(NECK, knot, knot + lean * vec3(0.05, s * 1.18, 0.12), s * 0.18, s * 0.52, hex));
            parts.push(cone(NECK, knot, knot + lean * vec3(0.05, -s * 1.18, 0.12), s * 0.18, s * 0.52, hex));
            parts.push(ball(NECK, knot + lean * vec3(0.07, 0.0, 0.0), Vec3::splat(s * 0.26), 0xF7F1EA));
        }
        3 => {
            band(parts, b, 0.052, hex);
            let knot = neck + lean * (turned(1) * (looped[1] + 0.028) - Vec3::Z * 0.01);
            parts.push(ball(NECK, knot, Vec3::splat(s * 0.30), hex));
            parts.push(cone(NECK, knot, knot + lean * vec3(0.06, 0.06, -s * 1.35), s * 0.20, s * 0.28, hex));
            parts.push(ball(
                NECK,
                knot + lean * vec3(0.06, 0.06, -s * 1.38),
                vec3(s * 0.22, s * 0.26, s * 0.12),
                0xF7F1EA,
            ));
        }
        4 => {
            cape(parts, b, hex, 0.95, 0xF6E27A);
            let (mid, _, up) = ring_frame(b, 0.30);
            let at = sit_or(&bare, mid, up, s * 0.14);
            if keep(b, at) {
                star(parts, THORAX, at, s * 0.22, 0xF6E27A);
            }
        }
        5 => {
            band(parts, b, 0.030, hex);
            let (mid, side, up) = ring_frame(b, 0.22);
            let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
            for sign in [1.0, -1.0] {
                let at = sit_or(&bare, mid, along * 0.35 + side * sign * 0.78 - up * 0.35, s * 0.10);
                if keep(b, at) {
                    parts.push(ball(THORAX, at, vec3(s * 0.55, s * 0.30, s * 0.48), hex));
                    parts.push(ball(
                        THORAX,
                        at - up * s * 0.08,
                        vec3(s * 0.38, s * 0.16, s * 0.12),
                        0xF7F1EA,
                    ));
                }
            }
            chest_mark(parts, b, 0xF7F1EA, s * 0.16);
        }
        6 => {
            band(parts, b, 0.028, 0xF7F1EA);
            for i in 0..10 {
                let d = turned(i * AROUND / 10);
                let at = neck + lean * (d * (looped[(i * AROUND / 10) % AROUND] + s * 0.22));
                parts.push(ball(NECK, at, Vec3::splat(s * 0.14), hex));
            }
            let (mid, _, up) = ring_frame(b, 0.28);
            let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
            let bib = sit_or(&bare, mid, along * 0.40 - up * 0.72, s * 0.10);
            if keep(b, bib) {
                parts.push(ball(THORAX, bib, vec3(s * 0.58, s * 0.74, s * 0.26), hex));
                parts.push(ball(THORAX, bib - up * s * 0.04, vec3(s * 0.40, s * 0.50, s * 0.14), 0xFFF6EA));
            }
        }
        7 => {
            vest(parts, b, hex);
            chest_mark(parts, b, 0xF0D36A, s * 0.10);
            let (mid, _, up) = ring_frame(b, 0.42);
            let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
            let low = sit_or(&bare, mid, along * 0.70 - up * 0.20, s * 0.10);
            if keep(b, low) {
                parts.push(ball(THORAX, low, Vec3::splat(s * 0.10), 0xF0D36A));
            }
        }
        8 => {
            band(parts, b, 0.070, hex);
            band(parts, b, 0.048, 0xF3E0C4);
            let fold = sit_or(&bare, neck, lean * vec3(0.25, 0.0, -0.92), s * 0.16);
            parts.push(ball(NECK, fold, vec3(s * 0.58, s * 0.78, s * 0.34), hex));
        }
        9 => {
            cape(parts, b, hex, 1.25, hex);
            spots(parts, b, 0xF6E27A, 4, s * 0.14);
        }
        10 => {
            band(parts, b, 0.034, 0x8FCB9B);
            for i in 0..7 {
                let d = turned(i * AROUND / 7);
                let at = neck + lean * (d * (looped[(i * AROUND / 7) % AROUND] + s * 0.42));
                flower(parts, at, s * 0.70, hex);
            }
            chest_mark(parts, b, hex, s * 0.18);
        }
        11 => {
            sweater(parts, b, hex);
            hood(parts, b, hex);
            chest_mark(parts, b, 0xF7F1EA, s * 0.20);
        }
        12 => {
            band(parts, b, 0.030, hex);
            skirt(parts, b, hex, 1.45);
        }
        13 => {
            sweater(parts, b, hex);
            hood(parts, b, hex);
            band(parts, b, 0.034, 0xF6E27A);
            spots(parts, b, 0xF7F1EA, 3, s * 0.09);
        }
        14 => {
            vest(parts, b, hex);
            apron(parts, b, hex);
            let (mid, side, up) = ring_frame(b, 0.18);
            for sign in [1.0, -1.0] {
                let at = sit_or(&bare, mid, side * sign * 0.72 + up * 0.35, s * 0.10);
                if keep(b, at) {
                    parts.push(ball(THORAX, at, vec3(s * 0.16, s * 0.12, s * 0.28), hex));
                    parts.push(ball(THORAX, at + up * s * 0.08, Vec3::splat(s * 0.08), 0xF0D36A));
                }
            }
        }
        15 => {
            sweater(parts, b, hex);
            let (mid, side, up) = ring_frame(b, 0.30);
            let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
            let wrap_at = sit_or(&bare, mid, along * 0.70 + side * 0.22 - up * 0.20, s * 0.10);
            if keep(b, wrap_at) {
                parts.push(ball(THORAX, wrap_at, vec3(s * 0.30, s * 0.50, s * 0.55), 0xF7F1EA));
            }
            band(parts, b, 0.040, 0xE4576A);
            let sash = sit_or(&bare, spine_at(b, 0.70), along * 0.40 - up * 0.15, s * 0.10);
            parts.push(ball(LUMBAR, sash, vec3(s * 0.26, s * 0.90, s * 0.16), 0xE4576A));
        }
        16 => {
            cape(parts, b, hex, 1.15, 0xF0D36A);
            chest_mark(parts, b, 0xF0D36A, s * 0.16);
        }
        17 => {
            sweater(parts, b, hex);
            let hem = sit_or(
                &bare,
                spine_at(b, 0.80),
                {
                    let (_, _, up) = ring_frame(b, 0.80);
                    -up * 0.2 + (b.spine.neck - b.spine.waist).normalize_or(Vec3::X) * 0.2
                },
                s * 0.08,
            );
            parts.push(ball(LUMBAR, hem, vec3(s * 0.50, s * 0.98, s * 0.14), 0xF7F1EA));
        }
        18 => {
            sweater(parts, b, 0xF7F1EA);
            vest_front(parts, b, hex);
            let knot = sit_or(&bare, neck, lean * vec3(0.90, 0.0, -0.22), s * 0.14);
            parts.push(cone(NECK, knot, knot + lean * vec3(0.02, s * 0.52, 0.04), s * 0.10, s * 0.26, hex));
            parts.push(cone(NECK, knot, knot + lean * vec3(0.02, -s * 0.52, 0.04), s * 0.10, s * 0.26, hex));
            parts.push(ball(NECK, knot, Vec3::splat(s * 0.12), 0xF7F1EA));
        }
        19 => {
            band(parts, b, 0.034, hex);
            wrap_body(parts, b, hex, &[THORAX, LUMBAR, PELVIS, NECK]);
            skirt(parts, b, hex, 1.20);
        }
        20 => {
            sweater(parts, b, hex);
            chest_mark(parts, b, 0xF6E27A, s * 0.18);
            spots(parts, b, 0xFFF6EA, 3, s * 0.12);
        }
        21 => {
            sweater(parts, b, hex);
            vest_front(parts, b, 0xFFF6EA);
            spots(parts, b, 0xC4A574, 3, s * 0.08);
        }
        22 => {
            sweater(parts, b, hex);
            band(parts, b, 0.050, 0xF7F1EA);
        }
        23 => {
            sweater(parts, b, hex);
            hood(parts, b, hex);
            chest_mark(parts, b, 0xF7D6E4, s * 0.16);
        }
        24 => {
            onesie(parts, b, hex);
            spots(parts, b, 0xE8EEF6, 4, s * 0.12);
        }
        25 => {
            dress(parts, b, hex);
            chest_mark(parts, b, 0xF7F1EA, s * 0.12);
        }
        26 => {
            sweater(parts, b, hex);
            skirt(parts, b, hex, 0.85);
        }
        27 => {
            sweater(parts, b, hex);
            hood(parts, b, hex);
            band(parts, b, 0.055, 0xF3E0C4);
        }
        28 => {
            onesie(parts, b, hex);
            hood(parts, b, hex);
            spots(parts, b, 0xE8EEF6, 5, s * 0.10);
        }
        29 => {
            apron(parts, b, hex);
            chest_mark(parts, b, 0xF6E27A, s * 0.10);
        }
        30 => {
            jacket(parts, b, hex);
            spots(parts, b, 0xF7F1EA, 4, s * 0.08);
        }
        31 => {
            sweater(parts, b, hex);
            chest_mark(parts, b, 0xE4576A, s * 0.14);
            let (mid, side, _) = ring_frame(b, 0.28);
            let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
            let at = sit_or(&bare, mid, along * 0.8, s * 0.12);
            parts.push(ball(THORAX, at + side * s * 0.12, vec3(s * 0.08, s * 0.22, s * 0.08), 0xE4576A));
        }
        32 => {
            sweater(parts, b, hex);
            band(parts, b, 0.034, 0xF7F1EA);
            chest_mark(parts, b, 0xF7F1EA, s * 0.14);
        }
        33 => {
            vest(parts, b, hex);
            chest_mark(parts, b, 0xF0D36A, s * 0.12);
        }
        34 => {
            apron(parts, b, 0xF7F1EA);
            band(parts, b, 0.030, hex);
        }
        35 => {
            onesie(parts, b, hex);
            cape(parts, b, hex, 1.05, 0xF6E27A);
            spots(parts, b, 0xF6E27A, 4, s * 0.10);
        }
        36 => {
            cape(parts, b, hex, 1.30, hex);
            chest_mark(parts, b, 0xFFF6EA, s * 0.16);
        }
        37 => {
            band(parts, b, 0.028, hex);
            skirt(parts, b, hex, 1.55);
            spots(parts, b, 0xFFF6EA, 4, s * 0.08);
        }
        38 => {
            vest(parts, b, hex);
            spots(parts, b, 0x9ED0A0, 6, s * 0.09);
        }
        39 => {
            band(parts, b, 0.034, hex);
            wrap_body(parts, b, hex, &[THORAX, LUMBAR, PELVIS, NECK]);
            chest_mark(parts, b, 0x8FCB9B, s * 0.12);
        }
        40 => {
            sweater(parts, b, hex);
            spots(parts, b, 0xE4576A, 3, s * 0.09);
            chest_mark(parts, b, 0x8FCB9B, s * 0.12);
        }
        41 => {
            cape(parts, b, hex, 1.10, 0xE8EEF6);
            spots(parts, b, 0xF7F1EA, 5, s * 0.08);
        }
        42 => {
            sweater(parts, b, hex);
            band(parts, b, 0.038, 0xF7D6E4);
            chest_mark(parts, b, 0xF7F1EA, s * 0.14);
        }
        43 => {
            sweater(parts, b, hex);
            band(parts, b, 0.040, 0xE4576A);
            skirt(parts, b, hex, 0.80);
        }
        44 => {
            vest(parts, b, hex);
            apron_front(parts, b, hex);
        }
        45 => {
            dress(parts, b, hex);
            apron_front(parts, b, 0xFFF6EA);
        }
        46 => {
            sweater(parts, b, hex);
            stripes(parts, b, 0xF2A0B8, 2);
            stripes(parts, b, 0xA9D4F5, 2);
            stripes(parts, b, 0xF6E27A, 1);
        }
        47 => {
            sweater(parts, b, hex);
            chest_mark(parts, b, 0xF2A0B8, s * 0.16);
        }
        48 => {
            dress(parts, b, hex);
            spots(parts, b, 0xFFF6EA, 6, s * 0.08);
        }
        49 => {
            dress(parts, b, hex);
            spots(parts, b, 0xF7F1EA, 5, s * 0.09);
            spots(parts, b, 0xA9C8F0, 4, s * 0.07);
        }
        50 => {
            jacket(parts, b, hex);
            chest_mark(parts, b, 0xF0D36A, s * 0.10);
        }
        51 => {
            vest(parts, b, hex);
            spots(parts, b, 0xF3E0C4, 5, s * 0.08);
        }
        52 => {
            sweater(parts, b, hex);
            spots(parts, b, 0xF7F1EA, 4, s * 0.07);
        }
        53 => {
            sweater(parts, b, hex);
            band(parts, b, 0.072, hex);
            band(parts, b, 0.050, hex);
        }
        54 => {
            jacket(parts, b, hex);
            band(parts, b, 0.032, 0xF7F1EA);
        }
        55 => {
            band(parts, b, 0.034, hex);
            wrap_body(parts, b, hex, &[THORAX, LUMBAR, PELVIS, NECK]);
            hood(parts, b, hex);
        }
        56 => {
            vest(parts, b, hex);
            band(parts, b, 0.036, 0xF6E27A);
            spots(parts, b, 0xF7F1EA, 2, s * 0.10);
        }
        57 => {
            jacket(parts, b, hex);
        }
        58 => {
            onesie(parts, b, hex);
            stripes(parts, b, 0x41335A, 4);
        }
        59 => {
            sweater(parts, b, hex);
            spots(parts, b, 0x41335A, 7, s * 0.11);
            chest_mark(parts, b, 0x41335A, s * 0.10);
        }
        60 => {
            sweater(parts, b, hex);
            hood(parts, b, hex);
            hood_eyes(parts, b);
            chest_mark(parts, b, 0xF7F1EA, s * 0.14);
        }
        61 => {
            onesie(parts, b, hex);
            hood_ears(parts, b, hex, 1.35);
            chest_mark(parts, b, 0xFFF6EA, s * 0.20);
        }
        62 => {
            onesie(parts, b, hex);
            hood(parts, b, hex);
            hood_ears(parts, b, hex, 0.72);
            chest_mark(parts, b, 0xF3E0C4, s * 0.16);
        }
        63 => {
            sweater(parts, b, 0x41335A);
            chest_mark(parts, b, 0xF7F1EA, s * 0.22);
            band(parts, b, 0.034, 0xF6E27A);
        }
        64 => {
            cape(parts, b, hex, 1.20, 0xF0D36A);
            band(parts, b, 0.040, 0xF0D36A);
        }
        65 => {
            onesie(parts, b, hex);
            cape(parts, b, hex, 1.15, hex);
            robe_sleeves(parts, b, hex);
            spots(parts, b, 0xF6E27A, 4, s * 0.09);
        }
        66 => {
            sweater(parts, b, hex);
            chest_mark(parts, b, 0xF0D36A, s * 0.16);
            skirt(parts, b, hex, 0.70);
        }
        67 => {
            vest(parts, b, hex);
            band(parts, b, 0.040, 0xE4576A);
            chest_mark(parts, b, 0xF0D36A, s * 0.10);
        }
        68 => {
            vest(parts, b, hex);
            band(parts, b, 0.032, 0xC4A574);
            spots(parts, b, 0xF3E0C4, 3, s * 0.08);
        }
        69 => {
            onesie(parts, b, hex);
            chest_mark(parts, b, 0xA9D4F5, s * 0.18);
            band(parts, b, 0.040, 0xF7F1EA);
        }
        _ => {
            dress(parts, b, hex);
            band(parts, b, 0.030, 0xF7D6E4);
            spots(parts, b, 0xFFF6EA, 3, s * 0.08);
        }
    }
    theme_trim(parts, b, design, s, hex);
}

fn theme_trim(parts: &mut Vec<Part>, b: &Blueprint, design: u8, s: f32, hex: u32) {
    let bare = torso_skin(b);
    let (mid, side, up) = ring_frame(b, 0.36);
    let along = (b.spine.neck - b.spine.waist).normalize_or(Vec3::X);
    let chest = sit_or(&bare, mid, along * 0.75 - up * 0.15, s * 0.08);
    let flank = sit_or(&bare, mid, side, s * 0.08);
    let mark = |parts: &mut Vec<Part>, at: Vec3, r: f32, hex: u32| {
        if keep(b, at) {
            parts.push(ball(THORAX, at, Vec3::splat(r * 2.4), hex));
        }
    };
    if matches!(design, 11 | 13 | 23 | 27 | 55 | 60) {
        hood(parts, b, hex);
    }
    if matches!(design, 11 | 23 | 24 | 47 | 60) {
        mark(parts, chest - up * s * 0.22, s * 0.16, 0xFFF6EA);
    }
    if matches!(design, 14 | 44) {
        for sign in [1.0, -1.0] {
            let strap = sit_or(&bare, mid, side * sign * 0.55 + up * 0.45, s * 0.06);
            mark(parts, strap, s * 0.08, 0xF0D36A);
        }
        mark(parts, chest, s * 0.18, 0xF7F1EA);
    }
    if matches!(design, 15 | 42 | 43) {
        mark(parts, chest + side * s * 0.16, s * 0.14, 0xF7F1EA);
        mark(parts, chest - side * s * 0.16, s * 0.14, 0xF7F1EA);
        band(parts, b, 0.055, 0xC4334A);
    }
    if design == 18 {
        mark(parts, chest, s * 0.16, 0xF7F1EA);
        mark(parts, chest + side * s * 0.18, s * 0.12, 0x2C3148);
        mark(parts, chest - side * s * 0.18, s * 0.12, 0x2C3148);
    }
    if matches!(design, 29 | 34 | 45) {
        mark(parts, chest, s * 0.20, 0xFFF6EA);
        mark(parts, chest - up * s * 0.18, s * 0.10, 0xF6E27A);
    }
    if matches!(design, 46 | 58) {
        stripes(parts, b, if design == 58 { 0x2A3144 } else { 0xF7F1EA }, 3);
    }
    if matches!(design, 48 | 59) {
        spots(parts, b, if design == 59 { 0x2A3144 } else { 0xFFF6EA }, 5, s * 0.10);
    }
    if design == 49 {
        spots(parts, b, 0xF7F1EA, 4, s * 0.09);
        spots(parts, b, 0x5E8FBE, 4, s * 0.08);
    }
    if design == 56 {
        for sign in [1.0, -1.0] {
            let strap = sit_or(&bare, mid, side * sign * 0.7, s * 0.06);
            mark(parts, strap, s * 0.09, 0xF6E27A);
        }
    }
    if design == 58 {
        for sign in [1.0, -1.0] {
            let wing = sit_or(&bare, mid, side * sign * 0.9 + up * 0.4, s * 0.04);
            if keep(b, wing) {
                parts.push(ball(THORAX, wing, vec3(s * 0.10, s * 0.28, s * 0.22), 0xF7F1EA));
            }
        }
    }
    if design == 63 {
        mark(parts, chest, s * 0.22, 0xF7F1EA);
    }
    if matches!(design, 61 | 62) {
        hood_ears(
            parts,
            b,
            if design == 61 { 0xE8C8D0 } else { 0x8A6848 },
            if design == 61 { 1.5 } else { 0.8 },
        );
    }
    match design {
        1 => {
            mark(parts, chest, s * 0.16, 0xE4576A);
            mark(parts, chest + side * s * 0.10, s * 0.05, 0xF6E27A);
        }
        2 => mark(parts, chest, s * 0.08, 0xF7F1EA),
        3 => {
            mark(parts, chest, s * 0.10, 0xF7F1EA);
            mark(parts, chest - up * s * 0.16, s * 0.08, 0xE4576A);
        }
        4 => star(parts, THORAX, chest, s * 0.28, 0xF6E27A),
        5 => {
            mark(parts, chest, s * 0.09, 0xF7F1EA);
            mark(parts, flank, s * 0.08, 0xF7F1EA);
        }
        6 => mark(parts, chest, s * 0.07, 0xFFF6EA),
        7 => {
            mark(parts, chest + side * s * 0.16, s * 0.09, 0xF0D36A);
            mark(parts, flank, s * 0.07, 0x8FB4D8);
        }
        8 => mark(parts, chest, s * 0.08, 0xF3E0C4),
        9 => {
            star(parts, THORAX, chest, s * 0.24, 0xF6E27A);
            star(parts, LUMBAR, flank, s * 0.18, 0xF6E27A);
        }
        10 => flower(parts, chest, s * 0.55, 0xF2A0B8),
        11 => {
            mark(parts, chest, s * 0.12, 0xF7F1EA);
            mark(parts, chest + side * s * 0.12, s * 0.08, 0xF7F1EA);
        }
        12 => mark(parts, chest, s * 0.08, 0xF7D6E4),
        13 => {
            mark(parts, chest, s * 0.07, 0xF6E27A);
            mark(parts, chest - up * s * 0.14, s * 0.07, 0xF6E27A);
        }
        14 => {
            mark(parts, chest, s * 0.08, 0xF0D36A);
            mark(parts, flank, s * 0.08, 0xA9C4E8);
        }
        15 => {
            mark(parts, chest, s * 0.08, 0xE4576A);
            mark(parts, flank, s * 0.10, 0xF7F1EA);
        }
        16 => star(parts, THORAX, chest, s * 0.26, 0xF0D36A),
        17 => {
            mark(parts, flank, s * 0.06, 0xF7F1EA);
            mark(parts, flank - up * s * 0.12, s * 0.06, 0xF7F1EA);
        }
        18 => mark(parts, chest - up * s * 0.10, s * 0.06, 0x41335A),
        19 => {
            mark(parts, chest, s * 0.07, 0xF6C7A8);
            mark(parts, flank, s * 0.07, 0xFFF6EA);
        }
        20 => star(parts, THORAX, chest, s * 0.24, 0xF6E27A),
        21 => {
            mark(parts, chest, s * 0.07, 0xC4A574);
            mark(parts, chest - up * s * 0.12, s * 0.07, 0xC4A574);
        }
        22 => mark(parts, chest, s * 0.08, 0xF7F1EA),
        23 => {
            mark(parts, chest, s * 0.11, 0xE4576A);
            mark(parts, chest + up * s * 0.08, s * 0.05, 0x8FCB9B);
        }
        24 => {
            mark(parts, chest, s * 0.11, 0xF7F1EA);
            mark(parts, chest + side * s * 0.12, s * 0.08, 0xF7F1EA);
        }
        25 => flower(parts, chest, s * 0.48, 0xFFF6EA),
        26 => mark(parts, chest, s * 0.07, 0xF7F1EA),
        27 => mark(parts, chest, s * 0.09, 0xF3E0C4),
        28 => {
            mark(parts, chest, s * 0.06, 0xF7F1EA);
            mark(parts, chest - up * s * 0.12, s * 0.06, 0xF7F1EA);
            mark(parts, flank, s * 0.06, 0xF7F1EA);
        }
        29 => mark(parts, chest, s * 0.08, 0xF6E27A),
        30 => {
            mark(parts, chest, s * 0.06, 0xF7F1EA);
            mark(parts, chest - up * s * 0.12, s * 0.06, 0xF7F1EA);
        }
        31 => {
            mark(parts, chest, s * 0.07, 0xE4576A);
            mark(parts, chest + side * s * 0.12, s * 0.05, 0xE4576A);
            mark(parts, chest - up * s * 0.10, s * 0.05, 0xE4576A);
        }
        32 => {
            mark(parts, flank, s * 0.06, 0xF7F1EA);
            mark(parts, flank - up * s * 0.10, s * 0.06, 0x41335A);
        }
        33 => star(parts, THORAX, chest, s * 0.22, 0xF0D36A),
        34 => mark(parts, chest, s * 0.08, 0xF7F1EA),
        35 => star(parts, THORAX, chest, s * 0.24, 0xF6E27A),
        36 => {
            mark(parts, chest, s * 0.12, 0xF6E27A);
            mark(parts, chest + side * s * 0.06, s * 0.08, 0x6E78B8);
        }
        37 => {
            mark(parts, flank, s * 0.08, 0xF7D6E4);
            mark(parts, chest, s * 0.07, 0xFFF6EA);
        }
        38 => {
            mark(parts, chest, s * 0.07, 0x6E8F62);
            mark(parts, flank, s * 0.07, 0x6E8F62);
        }
        39 => {
            mark(parts, chest, s * 0.12, 0xF0A45A);
            mark(parts, chest + up * s * 0.10, s * 0.05, 0x8FCB9B);
        }
        40 => {
            mark(parts, chest, s * 0.08, 0xE4576A);
            mark(parts, chest + side * s * 0.10, s * 0.07, 0x3E8F5A);
        }
        41 => {
            mark(parts, chest, s * 0.07, 0xF7F1EA);
            mark(parts, flank, s * 0.07, 0xF7F1EA);
        }
        42 => flower(parts, chest, s * 0.46, 0xF7D6E4),
        43 => {
            mark(parts, chest, s * 0.09, 0xE4576A);
            mark(parts, chest + side * s * 0.10, s * 0.07, 0xE4576A);
        }
        44 => flower(parts, chest, s * 0.42, 0xF6E27A),
        45 => flower(parts, chest, s * 0.50, 0xFFF6EA),
        46 => mark(parts, flank, s * 0.07, 0xF7F1EA),
        47 => {
            mark(parts, chest, s * 0.10, 0xF2A0B8);
            mark(parts, chest + side * s * 0.08, s * 0.07, 0xF2A0B8);
        }
        48 => mark(parts, flank, s * 0.06, 0xFFF6EA),
        49 => {
            mark(parts, chest, s * 0.06, 0xA9C8F0);
            mark(parts, flank, s * 0.06, 0xF7F1EA);
        }
        50 => mark(parts, chest, s * 0.08, 0xF0D36A),
        51 => {
            mark(parts, chest, s * 0.06, 0xF3E0C4);
            mark(parts, flank, s * 0.06, 0xC4A574);
        }
        52 => {
            mark(parts, flank, s * 0.06, 0xF7F1EA);
            mark(parts, chest, s * 0.06, 0xF7F1EA);
        }
        53 => mark(parts, chest, s * 0.07, 0xF7D6E4),
        54 => {
            mark(parts, chest, s * 0.06, 0xF7F1EA);
            mark(parts, chest - up * s * 0.12, s * 0.06, 0x41335A);
        }
        55 => mark(parts, chest, s * 0.08, 0xF6E27A),
        56 => {
            mark(parts, chest, s * 0.08, 0xF6E27A);
            mark(parts, flank, s * 0.08, 0xF7F1EA);
        }
        57 => {
            mark(parts, chest, s * 0.08, 0xA9D4F5);
            mark(parts, flank, s * 0.07, 0xF7F1EA);
        }
        58 => {
            mark(parts, flank, s * 0.07, 0x41335A);
            mark(parts, chest, s * 0.08, 0xF6E27A);
        }
        59 => {
            mark(parts, chest, s * 0.05, 0x41335A);
            mark(parts, flank, s * 0.07, 0x41335A);
        }
        60 => mark(parts, chest, s * 0.08, 0xF7F1EA),
        61 => mark(parts, chest, s * 0.10, 0xFFF6EA),
        62 => {
            mark(parts, chest, s * 0.09, 0xF3E0C4);
            mark(parts, chest + side * s * 0.10, s * 0.05, 0x41335A);
        }
        63 => mark(parts, chest, s * 0.10, 0xF6E27A),
        64 => mark(parts, chest, s * 0.08, 0xF0D36A),
        65 => star(parts, THORAX, chest, s * 0.22, 0xF6E27A),
        66 => {
            mark(parts, chest, s * 0.06, 0xF0D36A);
            mark(parts, chest + side * s * 0.12, s * 0.05, 0xF0D36A);
            mark(parts, chest - up * s * 0.10, s * 0.05, 0xF0D36A);
        }
        67 => mark(parts, flank, s * 0.08, 0xE4576A),
        68 => mark(parts, chest, s * 0.08, 0xC4A574),
        69 => star(parts, THORAX, chest, s * 0.24, 0xA9D4F5),
        _ => mark(parts, chest, s * 0.07, 0xF7D6E4),
    }
}
