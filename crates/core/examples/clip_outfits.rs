use pitterpat_core::anatomy::{Blueprint, HEAD, LUMBAR, NECK, PELVIS, Paint, Part, THORAX};
use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Affine3A, Vec3};
use pitterpat_core::model::field;
use pitterpat_core::rig::Pose;
use pitterpat_core::sdf::smooth_min;
use pitterpat_core::wardrobe::{CLOTH_DESIGNS, Outfit, Slot, cloth_cover_kind};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
struct Flag {
    species: &'static str,
    design: u8,
    name: &'static str,
    pose: &'static str,
    kind: &'static str,
    score: f32,
    detail: String,
}

fn trunk(b: &Blueprint) -> Vec<Part> {
    b.parts
        .iter()
        .copied()
        .filter(|p| p.paint != Paint::Quill && p.bone < pitterpat_core::anatomy::LIMBS)
        .collect()
}

fn torso_skin(b: &Blueprint) -> Vec<Part> {
    b.parts
        .iter()
        .copied()
        .filter(|p| p.paint != Paint::Quill && matches!(p.bone, PELVIS | LUMBAR | THORAX | NECK))
        .collect()
}

fn spine_at(b: &Blueprint, t: f32) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.42 {
        b.spine.neck.lerp(b.spine.waist, t / 0.42)
    } else {
        b.spine.waist.lerp(b.spine.sacrum, (t - 0.42) / 0.58)
    }
}

fn sit(bare: &[Part], from: Vec3, dir: Vec3) -> Option<Vec3> {
    let dir = dir.normalize_or_zero();
    let mut r = 0.008;
    let mut inside = field(bare, from) < 0.0;
    while r < 0.72 {
        let p = from + dir * r;
        let d = field(bare, p);
        if inside && d >= 0.0 {
            return Some(p);
        }
        if d < 0.0 {
            inside = true;
        }
        r += 0.006;
    }
    None
}

fn surface_samples(b: &Blueprint, vest: bool) -> Vec<(Vec3, usize)> {
    let bare = torso_skin(b);
    let mut out = Vec::new();
    let sea = b.swim.is_some();
    for si in 0..5 {
        let t = if sea { 0.34 + si as f32 * 0.08 } else { 0.12 + si as f32 * 0.15 };
        let mid = spine_at(b, t);
        let ahead = spine_at(b, (t + 0.1).min(1.0)) - spine_at(b, (t - 0.1).max(0.0));
        let along = ahead.normalize_or(Vec3::X);
        let helper = if along.z.abs() > 0.82 { Vec3::X } else { Vec3::Z };
        let side = along.cross(helper).normalize_or(Vec3::Y);
        let up = side.cross(along).normalize_or(Vec3::Z);
        for i in 0..8 {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            let dir = (side * a.cos() + up * a.sin()).normalize_or_zero();
            if vest && dir.dot(up) < -0.35 {
                continue;
            }
            if let Some(p) = sit(&bare, mid, dir) {
                let bone = nearest_bone(&bare, p);
                out.push((p, bone));
            }
        }
    }
    out
}

fn nearest_bone(parts: &[Part], p: Vec3) -> usize {
    parts
        .iter()
        .min_by(|a, b| {
            field(std::slice::from_ref(*a), p)
                .abs()
                .partial_cmp(&field(std::slice::from_ref(*b), p).abs())
                .unwrap()
        })
        .map(|part| part.bone)
        .unwrap_or(THORAX)
}

fn garment_field(parts: &[Part], p: Vec3) -> f32 {
    let mut d = f32::MAX;
    for part in parts {
        d = smooth_min(d, part.shape.distance(p), part.k);
    }
    d
}

fn posed_garment_field(parts: &[Part], bones: &[Affine3A], p: Vec3) -> f32 {
    let mut d = f32::MAX;
    for part in parts {
        let local = bones[part.bone].inverse().transform_point3(p);
        d = smooth_min(d, part.shape.distance(local), part.k);
    }
    d
}

fn eyes(b: &Blueprint) -> [Vec3; 2] {
    [1.0, -1.0].map(|side| {
        let az = (b.face.eye_az * side).to_radians();
        let el = b.face.eye_el.to_radians();
        let dir = Vec3::new(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
        b.head_centre + Vec3::new(dir.x * b.head_radius.x, dir.y * b.head_radius.y, dir.z * b.head_radius.z)
    })
}

fn sample_part(part: &Part) -> Vec3 {
    match part.shape {
        pitterpat_core::sdf::Shape::Ball { c, .. } => c,
        pitterpat_core::sdf::Shape::Cone { a, b, .. } => (a + b) * 0.5,
        pitterpat_core::sdf::Shape::Ring { c, .. } => c,
    }
}

fn walk_pose(b: &Blueprint) -> Pose {
    let mut pose = Pose::rest(b);
    pose.bend.x = 0.18;
    pose.bend.y = 0.10;
    pose.neck = 0.22;
    pose.twist = 0.12;
    pose
}

fn check_one(species: Species, design: u8, pose_name: &'static str, pose: &Pose) -> Vec<Flag> {
    let b = species.blueprint();
    let mut outfit = Outfit::NONE;
    outfit.set(Slot::Clothes, design);
    let parts = outfit.parts(&b);
    let name = Outfit::names(Slot::Clothes)[design as usize - 1];
    let mut flags = Vec::new();
    if parts.is_empty() {
        flags.push(Flag {
            species: species.id(),
            design,
            name,
            pose: pose_name,
            kind: "empty",
            score: 1.0,
            detail: "no parts".into(),
        });
        return flags;
    }
    let bones = pose.bones(&b);
    let rest = pose_name == "rest";
    let body = trunk(&b);
    let mut face_hits = 0usize;
    let mut detached = 0usize;
    let mut n = 0usize;
    let eye_r = b.face.eye_size.max_element().max(0.028) * 1.8;
    for part in &parts {
        n += 1;
        let rest_p = sample_part(part);
        let p = bones[part.bone].transform_point3(rest_p);
        if eyes(&b).into_iter().any(|e| {
            let eye = if rest { e } else { bones[HEAD].transform_point3(e) };
            let at = if rest { rest_p } else { p };
            (at - eye).length() < eye_r
        }) {
            face_hits += 1;
        }
        let gap = field(&body, rest_p);
        if gap > 0.16 {
            detached += 1;
        }
    }
    let eye_cover = eyes(&b).into_iter().any(|e| {
        let at = if rest { e } else { bones[HEAD].transform_point3(e) };
        let g = if rest { garment_field(&parts, e) } else { posed_garment_field(&parts, &bones, at) };
        g < 0.0
    });
    if face_hits > 0 || eye_cover {
        flags.push(Flag {
            species: species.id(),
            design,
            name,
            pose: pose_name,
            kind: "face",
            score: face_hits as f32 / n.max(1) as f32,
            detail: format!("face_hits={face_hits} eye_cover={eye_cover} parts={n}"),
        });
    }
    if detached * 3 > n && detached > 2 {
        flags.push(Flag {
            species: species.id(),
            design,
            name,
            pose: pose_name,
            kind: "detached",
            score: detached as f32 / n.max(1) as f32,
            detail: format!("detached={detached} parts={n}"),
        });
    }
    let side_need = side_coverage(&b, &parts, design, pose, rest);
    if side_need < 0.72 {
        flags.push(Flag {
            species: species.id(),
            design,
            name,
            pose: pose_name,
            kind: "side",
            score: 1.0 - side_need,
            detail: format!("side_cover={side_need:.2}"),
        });
    }
    let over = over_coverage(&b, &parts);
    if over > 0.34 {
        flags.push(Flag {
            species: species.id(),
            design,
            name,
            pose: pose_name,
            kind: "over",
            score: over,
            detail: format!("over={over:.2}"),
        });
    }
    let kind = cloth_cover_kind(design);
    if kind > 0 {
        let samples = surface_samples(&b, kind == 1);
        let mut poke = 0usize;
        let mut covered = 0usize;
        for (p, bone) in &samples {
            covered += 1;
            let at = if rest { *p } else { bones[*bone].transform_point3(*p) };
            let g = if rest { garment_field(&parts, *p) } else { posed_garment_field(&parts, &bones, at) };
            if g > 0.012 {
                poke += 1;
            }
        }
        let frac = poke as f32 / covered.max(1) as f32;
        if frac > 0.28 {
            flags.push(Flag {
                species: species.id(),
                design,
                name,
                pose: pose_name,
                kind: "poke",
                score: frac,
                detail: format!("poke={poke}/{covered}"),
            });
        }
    }
    flags
}

fn worn_here(parts: &[Part], bones: &[Affine3A], rest: bool, p: Vec3) -> f32 {
    if rest { garment_field(parts, p) } else { posed_garment_field(parts, bones, p) }
}

fn covers_skin(parts: &[Part], bones: &[Affine3A], rest: bool, p: Vec3, _dir: Vec3) -> bool {
    worn_here(parts, bones, rest, p) < 0.050
}

fn side_coverage(b: &Blueprint, parts: &[Part], design: u8, pose: &Pose, rest: bool) -> f32 {
    let bare = trunk(b);
    let bones = pose.bones(b);
    let neck_only = cloth_cover_kind(design) == 0 && !matches!(design, 4 | 9 | 12 | 16 | 36 | 37 | 41 | 64);
    let mut hit = 0usize;
    let mut n = 0usize;
    if neck_only {
        let neck = b.spine.neck.lerp(b.spine.atlas, 0.32);
        for i in 0..12 {
            let a = i as f32 / 12.0 * std::f32::consts::TAU;
            let dir = Vec3::new(a.cos() * 0.15, a.sin(), 0.0).normalize_or_zero();
            if let Some(p) = sit(&bare, neck, dir) {
                n += 1;
                let at = if rest { p } else { bones[NECK].transform_point3(p) };
                if covers_skin(parts, &bones, rest, at, dir) {
                    hit += 1;
                }
            }
        }
    } else {
        let ts = if b.swim.is_some() { [0.38, 0.46, 0.54, 0.62] } else { [0.18, 0.34, 0.50, 0.66] };
        for t in ts {
            let mid = spine_at(b, t);
            let ahead = spine_at(b, (t + 0.1).min(1.0)) - spine_at(b, (t - 0.1).max(0.0));
            let along = ahead.normalize_or(Vec3::X);
            let helper = if along.z.abs() > 0.82 { Vec3::X } else { Vec3::Z };
            let side = along.cross(helper).normalize_or(Vec3::Y);
            let up = side.cross(along).normalize_or(Vec3::Z);
            for dir in [side, -side, up, (up + side * 0.55).normalize(), (up - side * 0.55).normalize()] {
                if let Some(p) = sit(&bare, mid, dir) {
                    n += 1;
                    let bone = nearest_bone(&torso_skin(b), p);
                    let at = if rest { p } else { bones[bone].transform_point3(p) };
                    let out = if rest { dir } else { bones[bone].transform_vector3(dir) };
                    if covers_skin(parts, &bones, rest, at, out) {
                        hit += 1;
                    }
                }
            }
        }
    }
    hit as f32 / n.max(1) as f32
}

fn over_coverage(b: &Blueprint, parts: &[Part]) -> f32 {
    let mut hit = 0usize;
    let mut n = 0usize;
    for eye in eyes(b) {
        n += 1;
        if garment_field(parts, eye) < 0.0 {
            hit += 1;
        }
    }
    let head = b.head_centre + Vec3::X * b.head_radius.x * 0.7;
    n += 1;
    if garment_field(parts, head) < 0.0 {
        hit += 1;
    }
    hit as f32 / n.max(1) as f32
}

fn check_species(species: Species) -> Vec<Flag> {
    let b = species.blueprint();
    let rest = Pose::rest(&b);
    let walk = walk_pose(&b);
    let mut flags = Vec::new();
    for design in 1..=CLOTH_DESIGNS as u8 {
        flags.extend(check_one(species, design, "rest", &rest));
        flags.extend(check_one(species, design, "walk", &walk));
    }
    flags
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or("/tmp/clip-outfits");
    std::fs::create_dir_all(dir).unwrap();
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(2, 8);
    let flags = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for worker in 0..workers {
        let flags = flags.clone();
        handles.push(thread::spawn(move || {
            for (i, species) in Species::ALL.iter().copied().enumerate() {
                if i % workers != worker {
                    continue;
                }
                flags.lock().unwrap().extend(check_species(species));
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let mut flags = flags.lock().unwrap().clone();
    flags.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap().then(a.species.cmp(b.species)));
    let combos = Species::ALL.len() * CLOTH_DESIGNS;
    let posed = combos * 2;
    let mut report = std::fs::File::create(format!("{dir}/report.tsv")).unwrap();
    writeln!(report, "kind\tspecies\tdesign\tname\tpose\tscore\tdetail").unwrap();
    for flag in &flags {
        writeln!(
            report,
            "{}\t{}\t{}\t{}\t{}\t{:.3}\t{}",
            flag.kind, flag.species, flag.design, flag.name, flag.pose, flag.score, flag.detail
        )
        .unwrap();
    }
    let poke = flags.iter().filter(|f| f.kind == "poke").count();
    let face = flags.iter().filter(|f| f.kind == "face").count();
    let detached = flags.iter().filter(|f| f.kind == "detached").count();
    let empty = flags.iter().filter(|f| f.kind == "empty").count();
    let side = flags.iter().filter(|f| f.kind == "side").count();
    let over = flags.iter().filter(|f| f.kind == "over").count();
    println!(
        "checked {combos} rest combos and {posed} pose checks; flags poke={poke} face={face} detached={detached} empty={empty} side={side} over={over} total={}",
        flags.len()
    );
    for flag in flags.iter().take(40) {
        println!(
            "{} {} {} {} {} {:.3} {}",
            flag.kind, flag.species, flag.design, flag.name, flag.pose, flag.score, flag.detail
        );
    }
}
