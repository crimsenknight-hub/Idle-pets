use crate::anatomy::*;
use crate::model::field;
use crate::sdf::Shape;
use glam::{EulerRot, Quat, Vec3, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Accessory {
    #[default]
    None,
    Scarf,
    Bow,
    PartyHat,
    Crown,
    Flower,
    Beanie,
    Bell,
}

impl Accessory {
    pub const ALL: [Accessory; 8] = [
        Accessory::None,
        Accessory::Scarf,
        Accessory::Bow,
        Accessory::PartyHat,
        Accessory::Crown,
        Accessory::Flower,
        Accessory::Beanie,
        Accessory::Bell,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Accessory::None => "none",
            Accessory::Scarf => "scarf",
            Accessory::Bow => "bow",
            Accessory::PartyHat => "party-hat",
            Accessory::Crown => "crown",
            Accessory::Flower => "flower",
            Accessory::Beanie => "beanie",
            Accessory::Bell => "bell",
        }
    }

    pub fn from_id(id: &str) -> Option<Accessory> {
        Accessory::ALL.into_iter().find(|a| a.id().eq_ignore_ascii_case(id.trim()))
    }

    pub fn parts(self, b: &Blueprint) -> Vec<Part> {
        let crown = b.head_centre + vec3(-0.02, 0.0, b.head_radius.z * 0.94);
        let (neck, lean) = neck_lean(b);
        let bare = trunk(b);
        let collar = snug(&bare, neck, lean, b.neck_ring);
        let part = |bone, shape, hex: u32| Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.022 };
        let ball = |bone, c, r, hex| part(bone, Shape::Ball { c, r, q: Quat::IDENTITY }, hex);
        let cone = |bone, a, b, ra, rb, hex| {
            part(bone, Shape::Cone { a, b, ra, rb, flat: Vec3::X, squash: 1.0 }, hex)
        };
        let around = |thick: f32, hex| {
            let on = move |i: usize| {
                let d = turned(i);
                neck + lean * (d * (collar[i % AROUND] + thick * 0.25))
            };
            (0..AROUND).map(move |i| part(NECK, wrap(on(i), on(i + 1), thick), hex))
        };
        let ring = |bone, c, q, major, minor, hex| part(bone, Shape::Ring { c, q, major, minor }, hex);
        match self {
            Accessory::None => vec![],
            Accessory::Scarf => {
                let knot = neck + lean * (turned(1) * (collar[1] + 0.022) - Vec3::Z * 0.01);
                around(0.044, 0xE4572E)
                    .chain([
                        ball(NECK, knot, Vec3::splat(0.052), 0xE4572E),
                        cone(NECK, knot, knot + vec3(0.03, 0.035, -0.17), 0.036, 0.046, 0xF2C14E),
                    ])
                    .collect()
            }
            Accessory::Bow => {
                let c = b.head_centre + vec3(0.06, b.head_radius.y * 0.52, b.head_radius.z * 0.86);
                vec![
                    cone(HEAD, c, c + vec3(0.0, 0.100, 0.035), 0.026, 0.066, 0xF25F8B),
                    cone(HEAD, c, c + vec3(0.0, -0.100, 0.045), 0.026, 0.066, 0xF25F8B),
                    ball(HEAD, c + vec3(0.015, 0.0, 0.01), Vec3::splat(0.044), 0xFFD1DE),
                ]
            }
            Accessory::PartyHat => vec![
                cone(HEAD, crown, crown + Vec3::Z * 0.06, 0.108, 0.086, 0x3FA7D6),
                cone(HEAD, crown + Vec3::Z * 0.10, crown + Vec3::Z * 0.155, 0.080, 0.064, 0xFAC05E),
                cone(HEAD, crown + Vec3::Z * 0.19, crown + Vec3::Z * 0.27, 0.056, 0.030, 0x3FA7D6),
                ball(HEAD, crown + Vec3::Z * 0.29, Vec3::splat(0.038), 0xEE6352),
            ],
            Accessory::Crown => {
                let band = crown - Vec3::Z * 0.012;
                let mut v = vec![ring(HEAD, band, Quat::IDENTITY, 0.108, 0.034, 0xF5C542)];
                for i in 0..5 {
                    let a = i as f32 / 5.0 * TAU;
                    let out = vec3(a.cos(), a.sin(), 0.0);
                    let (low, high) = (band + out * 0.108, band + out * 0.130 + Vec3::Z * 0.115);
                    v.push(cone(HEAD, low, high, 0.044, 0.016, 0xF5C542));
                }
                for i in 0..5 {
                    let a = i as f32 / 5.0 * TAU;
                    let tip = band + vec3(a.cos() * 0.132, a.sin() * 0.132, 0.125);
                    v.push(ball(HEAD, tip, Vec3::splat(0.026), 0xEE6352));
                }
                v
            }
            Accessory::Flower => {
                let c = b.head_centre + vec3(0.07, -b.head_radius.y * 0.55, b.head_radius.z * 0.82);
                let mut v = vec![ball(HEAD, c + vec3(0.02, 0.0, 0.0), Vec3::splat(0.046), 0xF7C948)];
                for i in 0..5 {
                    let a = i as f32 / 5.0 * TAU;
                    v.push(ball(
                        HEAD,
                        c + vec3(0.0, a.cos() * 0.066, a.sin() * 0.066),
                        vec3(0.030, 0.046, 0.046),
                        0xC7B5FF,
                    ));
                }
                v
            }
            Accessory::Beanie => vec![
                ball(
                    HEAD,
                    crown - Vec3::Z * 0.045,
                    vec3(b.head_radius.x * 0.72, b.head_radius.y * 0.66, 0.13),
                    0x5B8E7D,
                ),
                ring(
                    HEAD,
                    crown - Vec3::Z * 0.035,
                    Quat::IDENTITY,
                    b.head_radius.x.min(b.head_radius.y) * 0.70,
                    0.034,
                    0xF4E285,
                ),
                ball(HEAD, crown + Vec3::Z * 0.10, Vec3::splat(0.048), 0xF4E285),
            ],
            Accessory::Bell => around(0.034, 0xD7263D)
                .chain([ball(
                    NECK,
                    neck + lean * vec3(collar[0] + 0.045, 0.0, -0.030),
                    Vec3::splat(0.050),
                    0xF5C542,
                )])
                .collect(),
        }
    }
}

pub(crate) const AROUND: usize = 16;

pub(crate) fn trunk(b: &Blueprint) -> Vec<Part> {
    let loose = |p: &&Part| p.paint != Paint::Quill && p.bone < LIMBS;
    b.parts.iter().filter(loose).copied().collect()
}

pub(crate) fn turned(i: usize) -> Vec3 {
    let (y, x) = (i as f32 / AROUND as f32 * TAU).sin_cos();
    vec3(x, y, 0.0)
}

pub(crate) fn wrap(a: Vec3, b: Vec3, thick: f32) -> Shape {
    Shape::Cone { a, b, ra: thick, rb: thick, flat: Vec3::X, squash: 1.0 }
}

pub(crate) fn neck_lean(b: &Blueprint) -> (Vec3, Quat) {
    let along = b.spine.atlas - b.spine.neck;
    let odd = b.swim.is_some() || along.length() > 0.16;
    let short = (b.spine.atlas - b.spine.neck).length() < 0.09;
    let neck = if b.swim.is_some() {
        b.spine.waist.lerp(b.spine.neck, 0.35)
    } else if short {
        b.spine.neck.lerp(b.spine.atlas, 0.22)
    } else if odd {
        b.spine.neck.lerp(b.spine.atlas, 0.08)
    } else {
        b.spine.neck.lerp(b.spine.atlas, 0.32)
    };
    let level = b.swim.is_some() && along.x > along.z.abs();
    let lean = Quat::from_euler(EulerRot::ZYX, 0.0, if level { 1.05 } else { 0.42 }, 0.0);
    (neck, lean)
}

pub(crate) fn snug(parts: &[Part], neck: Vec3, lean: Quat, usual: f32) -> [f32; AROUND] {
    let reach: [f32; AROUND] = std::array::from_fn(|i| {
        let way = lean * turned(i);
        let mut r = usual * 0.5;
        while r < usual * 1.8 && field(parts, neck + way * r) < 0.0 {
            r += 0.006;
        }
        r
    });
    std::array::from_fn(|i| {
        let at = |by: usize| reach[(i + by) % AROUND];
        at(0) * 0.4 + (at(1) + at(AROUND - 1)) * 0.3
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for a in Accessory::ALL {
            assert_eq!(Accessory::from_id(a.id()), Some(a));
        }
    }

    #[test]
    fn collars_sit_on_the_neck_and_not_in_it() {
        for s in crate::animals::Species::ALL {
            let b = s.blueprint();
            let bare = trunk(&b);
            let loop_of = Accessory::Bell.parts(&b);
            for part in loop_of[..AROUND / 8].iter().chain(&loop_of[AROUND * 7 / 8..AROUND]) {
                let Shape::Cone { a, ra, .. } = part.shape else { panic!("a collar is a loop") };
                let out = field(&bare, a);
                assert!(out > -ra * 0.9, "{}'s collar is buried by {out}", s.id());
            }
        }
    }
}
