use super::{Layer, letters, over, text_size};
use crate::anatomy::rgb;
use glam::Vec2;
use std::cell::RefCell;

pub fn name_colour(value: &str) -> u32 {
    let text = value.trim().trim_start_matches('#');
    if text.is_empty() || text == "0" || text.eq_ignore_ascii_case("default") {
        return 0;
    }
    match u32::from_str_radix(text, 16) {
        Ok(0) if text.len() == 6 => 0x01000000,
        Ok(hex) => hex & 0x00FFFFFF,
        Err(_) => 0,
    }
}

pub fn name_colour_text(hex: u32) -> String {
    if hex == 0 { "default".into() } else { format!("{:06X}", hex & 0x00FFFFFF) }
}

pub fn name_palette(border: u8) -> [u32; 3] {
    let (fill, edge) = match border {
        1 => (0xFFD6E0, 0xAC4D69),
        2 => (0xF6DFCA, 0x98623D),
        3 => (0xE5F5FF, 0x6C9BB7),
        4 => (0xFFF1B7, 0xB88A3A),
        5 => (0xFBE3A5, 0xA67534),
        6 => (0xF5E9CF, 0x9C7754),
        7 => (0xE5DEF9, 0x7764A2),
        8 => (0xFBE0E8, 0xB05C82),
        9 => (0xDFF1E8, 0x568C76),
        10 => (0xFFE3D1, 0xAF7652),
        11 => (0xDBE9FD, 0x536FA5),
        12 => (0xDCECC9, 0x5C8D59),
        13 => (0xFFECDB, 0xAF7756),
        14 => (0xE9DDFB, 0x8D6FA9),
        15 => (0xCDEDF3, 0x427E8C),
        _ => (0xF7F1EA, 0xC4A574),
    };
    [0x4E3C35, fill, edge]
}

fn chosen(value: u32, fallback: u32) -> u32 {
    if value == 0 { fallback } else { value & 0x00FFFFFF }
}

fn cloud() -> &'static [(f32, f32)] {
    &[
        (-1.0, 0.12),
        (-0.97, -0.24),
        (-0.78, -0.47),
        (-0.60, -0.46),
        (-0.55, -0.77),
        (-0.30, -0.96),
        (-0.04, -0.84),
        (0.11, -0.60),
        (0.26, -0.89),
        (0.53, -0.91),
        (0.73, -0.61),
        (0.72, -0.43),
        (0.94, -0.37),
        (1.0, -0.02),
        (0.94, 0.35),
        (0.78, 0.55),
        (0.57, 0.50),
        (0.46, 0.76),
        (0.23, 0.88),
        (0.0, 0.65),
        (-0.23, 0.87),
        (-0.49, 0.78),
        (-0.59, 0.55),
        (-0.86, 0.57),
    ]
}

fn outline(border: u8) -> Vec<Vec2> {
    let vertices: &[(f32, f32)] = match border {
        1 => &[
            (0.0, -0.48),
            (0.28, -0.91),
            (0.65, -1.0),
            (0.94, -0.77),
            (1.0, -0.38),
            (0.85, 0.06),
            (0.51, 0.57),
            (0.0, 1.0),
            (-0.51, 0.57),
            (-0.85, 0.06),
            (-1.0, -0.38),
            (-0.94, -0.77),
            (-0.65, -1.0),
            (-0.28, -0.91),
        ],
        2 => &[
            (-0.97, 0.32),
            (-0.95, -0.08),
            (-0.86, -0.58),
            (-0.67, -0.72),
            (-0.51, -0.51),
            (-0.44, -0.25),
            (-0.37, -0.84),
            (-0.18, -1.0),
            (0.0, -0.72),
            (0.18, -1.0),
            (0.37, -0.84),
            (0.44, -0.25),
            (0.51, -0.51),
            (0.67, -0.72),
            (0.86, -0.58),
            (0.95, -0.08),
            (0.97, 0.32),
            (0.83, 0.68),
            (0.50, 0.91),
            (0.0, 0.77),
            (-0.50, 0.91),
            (-0.83, 0.68),
        ],
        3 => cloud(),
        6 => &[
            (-0.62, -0.50),
            (-0.73, -0.92),
            (-0.94, -1.0),
            (-1.0, -0.66),
            (-0.94, -0.22),
            (-1.0, 0.22),
            (-1.0, 0.66),
            (-0.94, 1.0),
            (-0.73, 0.92),
            (-0.62, 0.50),
            (0.62, 0.50),
            (0.73, 0.92),
            (0.94, 1.0),
            (1.0, 0.66),
            (0.94, 0.22),
            (1.0, -0.22),
            (1.0, -0.66),
            (0.94, -1.0),
            (0.73, -0.92),
            (0.62, -0.50),
        ],
        7 => &[
            (-0.78, -0.77),
            (0.78, -0.77),
            (1.0, -0.53),
            (1.0, 0.53),
            (0.78, 0.77),
            (-0.78, 0.77),
            (-1.0, 0.53),
            (-1.0, -0.53),
        ],
        8 => &[
            (-1.0, -0.82),
            (-0.42, -0.49),
            (0.0, -0.62),
            (0.42, -0.49),
            (1.0, -0.82),
            (0.84, 0.0),
            (1.0, 0.82),
            (0.42, 0.49),
            (0.0, 0.62),
            (-0.42, 0.49),
            (-1.0, 0.82),
            (-0.84, 0.0),
        ],
        10 => &[
            (-1.0, 0.15),
            (-0.92, -0.44),
            (-0.84, -1.0),
            (-0.32, -0.65),
            (0.32, -0.65),
            (0.84, -1.0),
            (0.92, -0.44),
            (1.0, 0.15),
            (0.84, 0.61),
            (0.51, 0.85),
            (0.0, 0.96),
            (-0.51, 0.85),
            (-0.84, 0.61),
        ],
        11 => &[
            (-0.98, -0.75),
            (0.98, -0.75),
            (0.93, 0.20),
            (0.65, 0.62),
            (0.0, 1.0),
            (-0.65, 0.62),
            (-0.93, 0.20),
        ],
        12 => &[
            (-1.0, 0.18),
            (-0.84, -0.42),
            (-0.50, -0.77),
            (-0.12, -0.91),
            (0.46, -0.75),
            (1.0, -0.24),
            (0.77, 0.41),
            (0.36, 0.78),
            (-0.05, 0.91),
            (-0.56, 0.72),
        ],
        13 => &[
            (-0.83, -0.78),
            (0.83, -0.78),
            (1.0, -0.61),
            (1.0, -0.28),
            (0.85, -0.18),
            (0.85, 0.18),
            (1.0, 0.28),
            (1.0, 0.61),
            (0.83, 0.78),
            (-0.83, 0.78),
            (-1.0, 0.61),
            (-1.0, 0.28),
            (-0.85, 0.18),
            (-0.85, -0.18),
            (-1.0, -0.28),
            (-1.0, -0.61),
        ],
        14 => &[
            (-1.0, -0.61),
            (-0.81, -0.99),
            (-0.46, -0.91),
            (0.0, -0.48),
            (0.46, -0.91),
            (0.81, -0.99),
            (1.0, -0.61),
            (0.88, -0.07),
            (1.0, 0.47),
            (0.78, 0.88),
            (0.44, 0.78),
            (0.0, 0.50),
            (-0.44, 0.78),
            (-0.78, 0.88),
            (-1.0, 0.47),
            (-0.88, -0.07),
        ],
        15 => &[
            (-0.69, -0.78),
            (0.69, -0.78),
            (1.0, -0.32),
            (0.82, 0.32),
            (0.53, 0.74),
            (0.0, 0.98),
            (-0.53, 0.74),
            (-0.82, 0.32),
            (-1.0, -0.32),
        ],
        _ => &[],
    };
    if border == 4 {
        return (0..72)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 72.0;
                let radius = 0.81 + 0.19 * (a * 6.0).cos();
                Vec2::new(a.cos(), a.sin()) * radius
            })
            .collect();
    }
    if border == 5 {
        let points = (0..10)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 10.0 - std::f32::consts::FRAC_PI_2;
                let radius = if i % 2 == 0 { 1.0 } else { 0.67 };
                Vec2::new(a.cos(), a.sin()) * radius
            })
            .collect::<Vec<_>>();
        return rounded(&points, 0.12);
    }
    if vertices.is_empty() {
        return (0..48)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 48.0;
                Vec2::new(a.cos(), a.sin())
            })
            .collect();
    }
    let points: Vec<_> = vertices.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    if matches!(border, 7 | 10 | 11 | 12 | 13 | 15) {
        rounded(&points, 0.13)
    } else {
        rounded(&rounded(&points, 0.2), 0.2)
    }
}

fn rounded(points: &[Vec2], cut: f32) -> Vec<Vec2> {
    let mut result = Vec::with_capacity(points.len() * 2);
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        result.push(a.lerp(b, cut));
        result.push(a.lerp(b, 1.0 - cut));
    }
    result
}

fn signed_distance(point: Vec2, contour: &[Vec2]) -> f32 {
    let mut inside = false;
    let mut dist = f32::MAX;
    for i in 0..contour.len() {
        let a = contour[i];
        let b = contour[(i + 1) % contour.len()];
        let ab = b - a;
        let t = ((point - a).dot(ab) / ab.length_squared().max(0.000001)).clamp(0.0, 1.0);
        dist = dist.min(point.distance_squared(a + ab * t));
        if (a.y > point.y) != (b.y > point.y) && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    dist.sqrt() * if inside { -1.0 } else { 1.0 }
}

fn fits_text(contour: &[Vec2], text: Vec2, clearance: f32) -> bool {
    let half = text * 0.5;
    for i in 0..=10 {
        let x = half.x * (i as f32 / 5.0 - 1.0);
        if signed_distance(Vec2::new(x, half.y), contour) > -clearance
            || signed_distance(Vec2::new(x, -half.y), contour) > -clearance
        {
            return false;
        }
    }
    true
}

fn fitted(border: u8, text: Vec2, scale: f32, stroke: f32) -> Vec<Vec2> {
    let points = outline(border);
    let mut base = Vec2::new(9.2 * scale, (text.y * 0.5 + 3.7 * scale).max(7.4 * scale));
    let stretch = (text.x * 0.5 - 4.6 * scale).max(0.0);
    let sized = |base: Vec2| {
        points
            .iter()
            .map(|p| Vec2::new(p.x * base.x + (p.x * 2.5).clamp(-1.0, 1.0) * stretch, p.y * base.y))
            .collect::<Vec<_>>()
    };
    for _ in 0..14 {
        let contour = sized(base);
        if fits_text(&contour, text, stroke + 0.45 * scale) {
            return contour;
        }
        base += Vec2::new(0.8, 0.7) * scale;
    }
    sized(base)
}

#[derive(PartialEq)]
struct Key {
    name: String,
    scale: u32,
    border: u8,
    colours: [u32; 3],
}

struct Saved {
    key: Key,
    layer: Layer,
}

thread_local! {
    static LAST_PLATE: RefCell<Option<Saved>> = const { RefCell::new(None) };
}

fn raster(key: &Key) -> Layer {
    let scale = f32::from_bits(key.scale);
    let size = scale * 0.7;
    let text = text_size(&key.name, size);
    let stroke = if key.border == 0 { 0.0 } else { (1.2 * scale).max(0.85) };
    let path = fitted(key.border, text, scale, stroke);
    let half = path.iter().map(|p| p.abs()).fold(Vec2::ZERO, Vec2::max);
    let w = (half.x.ceil() as usize + 2) * 2;
    let h = (half.y.ceil() as usize + 2) * 2;
    let mut layer = Layer::new(w, h);
    let at = Vec2::new(w as f32 * 0.5, h as f32 * 0.5);
    let [ink, fill, edge] = key.colours;
    let fill = rgb(fill);
    let edge = rgb(edge);
    for y in 0..h {
        for x in 0..w {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at;
            let d = signed_distance(p, &path);
            let coverage = (0.5 - d).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            let pixel = if stroke > 0.0 {
                let rim = over(0, edge, coverage);
                over(rim, fill, (0.5 - d - stroke).clamp(0.0, 1.0))
            } else {
                over(0, fill, coverage)
            };
            layer.pixels[y * w + x] = pixel;
        }
    }
    let radius = (0.7 * size).max(1.0);
    letters(&mut layer, at - text * 0.5 + Vec2::splat(radius), size, &key.name, ink);
    layer
}

fn place(layer: &mut Layer, at: Vec2, stamp: &Layer) {
    let left = (at.x - stamp.width as f32 * 0.5).round() as i32;
    let top = (at.y - stamp.height as f32 * 0.5).round() as i32;
    for sy in 0..stamp.height {
        let y = top + sy as i32;
        if y < 0 || y as usize >= layer.height {
            continue;
        }
        for sx in 0..stamp.width {
            let x = left + sx as i32;
            if x < 0 || x as usize >= layer.width {
                continue;
            }
            let pixel = stamp.pixels[sy * stamp.width + sx];
            let [r, g, b, a] = pixel.to_le_bytes();
            if a == 0 {
                continue;
            }
            let dest = &mut layer.pixels[y as usize * layer.width + x as usize];
            if a == 255 || *dest == 0 {
                *dest = pixel;
            } else {
                let colour = glam::vec3(r as f32, g as f32, b as f32) / 255.0;
                *dest = over(*dest, colour, a as f32 / 255.0);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    layer: &mut Layer,
    at: Vec2,
    scale: f32,
    name: &str,
    border: u8,
    ink: u32,
    fill: u32,
    edge: u32,
) {
    let [default_ink, default_fill, default_edge] = name_palette(border);
    let key = Key {
        name: name.chars().take(20).collect(),
        scale: scale.max(0.25).to_bits(),
        border,
        colours: [chosen(ink, default_ink), chosen(fill, default_fill), chosen(edge, default_edge)],
    };
    LAST_PLATE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.as_ref().is_none_or(|saved| saved.key != key) {
            let layer = raster(&key);
            *cache = Some(Saved { key, layer });
        }
        if let Some(saved) = cache.as_ref() {
            place(layer, at, &saved.layer);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_plate_colour_keeps_black_distinct_from_default() {
        assert_eq!(name_colour("default"), 0);
        assert_ne!(name_colour("000000"), 0);
        assert_eq!(name_colour_text(name_colour("#000000")), "000000");
        assert_eq!(name_colour_text(name_colour("#FF76A9")), "FF76A9");
    }

    #[test]
    fn name_plate_contours_enclose_all_text_at_supported_scales() {
        for border in 0..=crate::wardrobe::BORDER_DESIGNS as u8 {
            for scale in [0.75, 1.0, 1.5, 2.0] {
                for name in ["I", "Terry", "Long Pet Name", "ABCDEFGHIJKLMNOPQRST"] {
                    let text = text_size(name, scale * 0.7);
                    let stroke = if border == 0 { 0.0 } else { (1.2 * scale).max(0.85) };
                    let contour = fitted(border, text, scale, stroke);
                    assert!(fits_text(&contour, text, stroke), "{border} {scale} {name}");
                }
            }
        }
    }
}
