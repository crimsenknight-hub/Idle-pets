use crate::beds::{self, Sprite};
use crate::yard::Layer;
use glam::Vec2;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

pub const CAP_PX: f32 = 320.0;
const CACHE_CAP: usize = 6;

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    static REBUILDS: Cell<u64> = const { Cell::new(0) };
}

#[derive(Default)]
struct Cache {
    items: HashMap<(u8, u32, bool), Arc<Sprite>>,
    order: VecDeque<(u8, u32, bool)>,
}

pub fn bed_rebuilds() -> u64 {
    REBUILDS.with(Cell::get)
}

pub fn cache_bytes() -> usize {
    CACHE.with(|cache| cache.borrow().items.values().map(|sprite| sprite.pixels.len() * 4).sum())
}

pub fn scale_key(scale: f32) -> u32 {
    (scale * 64.0).round().max(1.0) as u32
}

pub fn scale_for(pet_px: f32) -> f32 {
    (pet_px / 96.0).clamp(0.5, 10.0)
}

pub fn bed_scale_for(pet_px: f32) -> f32 {
    scale_for(pet_px.min(CAP_PX))
}

pub fn from_old(style: u8) -> u8 {
    match style {
        1 => 14,
        2 => 3,
        3 => 0,
        4 => 1,
        5 | 10 => 8,
        6 => 16,
        7 | 9 => 2,
        8 => 10,
        _ => 0,
    }
}

pub fn sleep_ground(style: u8) -> Vec2 {
    match style {
        2 => Vec2::new(0.0, -0.06),
        4 => Vec2::new(-0.04, -0.02),
        16 => Vec2::new(0.0, -0.04),
        17 => Vec2::new(-0.02, -0.04),
        18 => Vec2::new(0.0, -0.08),
        _ => Vec2::ZERO,
    }
}

pub fn rest_lift(style: u8) -> f32 {
    match style {
        2 | 18 => 8.0,
        4 => 28.0,
        16 | 17 => 12.0,
        5 | 6 | 7 | 8 | 13 | 15 | 19 => 8.0,
        1 | 9 | 11 | 12 => 12.0,
        10 | 14 => 11.0,
        3 => 16.0,
        _ => 9.0,
    }
}

pub fn sleep_fit(style: u8) -> f32 {
    match style {
        2 | 18 => 0.62,
        4 | 16 | 17 => 0.68,
        3 | 5 | 12 => 0.74,
        1 | 10 | 11 => 0.78,
        _ => 0.80,
    }
}

pub fn cushion_wide(style: u8) -> f32 {
    match style {
        2 | 18 => 42.0,
        4 | 16 | 17 => 46.0,
        5 | 8 | 19 => 50.0,
        _ => 56.0,
    }
}

pub fn reach(style: u8, scale: f32) -> f32 {
    let tall = match style {
        2 => 128.0,
        5 => 118.0,
        12 => 122.0,
        17 => 124.0,
        18 => 148.0,
        _ => 108.0,
    };
    tall * scale
}

pub fn half_wide(scale: f32) -> f32 {
    86.0 * scale
}

pub fn bed_near() -> f32 {
    1.15
}

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, style: u8) {
    with_cached(style, scale, false, |sprite| blit(layer, at, sprite));
    shade(layer, at, scale);
}

fn shade(layer: &mut Layer, at: Vec2, scale: f32) {
    let centre = at + Vec2::new(0.0, 28.0) * scale;
    let radius = Vec2::new(118.0, 26.0) * scale;
    let colour = crate::anatomy::rgb(0x8A7A92);
    let x0 = (centre.x - radius.x - 1.0).floor().max(0.0) as usize;
    let y0 = (centre.y - radius.y - 1.0).floor().max(0.0) as usize;
    let x1 = ((centre.x + radius.x + 1.0).ceil() as usize).min(layer.width);
    let y1 = ((centre.y + radius.y + 1.0).ceil() as usize).min(layer.height);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = y * layer.width + x;
            if layer.pixels[i] >> 24 > 40 {
                continue;
            }
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - centre;
            let d = (p / radius.max(Vec2::splat(1.0))).length();
            if d >= 1.0 {
                continue;
            }
            let cover = (1.0 - d).powf(1.5) * 0.22;
            layer.pixels[i] = over_rgb(layer.pixels[i], colour, cover);
        }
    }
}

fn over_rgb(under: u32, colour: glam::Vec3, alpha: f32) -> u32 {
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

pub fn front(layer: &mut Layer, at: Vec2, scale: f32, style: u8) {
    with_cached(style, scale, true, |sprite| blit(layer, at, sprite));
}

pub fn cover_pet(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    at: Vec2,
    scale: f32,
    style: u8,
    lip: &mut Layer,
) {
    lip.fit(width, height);
    front(lip, at, scale, style);
    for (dst, src) in pixels.iter_mut().zip(&lip.pixels) {
        if src >> 24 == 0 {
            continue;
        }
        *dst = over_px(*dst, *src);
    }
}

fn with_cached(style: u8, scale: f32, lip: bool, paint: impl FnOnce(&Sprite)) {
    let style = style.min(crate::wardrobe::HOME_STYLES as u8 - 1);
    let key = (style, scale_key(scale), lip);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let sprite = cache.items.get(&key).map(Arc::clone);
        let sprite = if let Some(sprite) = sprite {
            if let Some(at) = cache.order.iter().position(|held| *held == key) {
                cache.order.remove(at);
                cache.order.push_back(key);
            }
            sprite
        } else {
            let sprite = Arc::new(beds::sprite(style, key.1 as f32 / 64.0, lip));
            cache.items.insert(key, Arc::clone(&sprite));
            cache.order.push_back(key);
            REBUILDS.with(|n| n.set(n.get() + 1));
            while cache.order.len() > CACHE_CAP {
                if let Some(old) = cache.order.pop_front() {
                    cache.items.remove(&old);
                }
            }
            sprite
        };
        paint(&sprite);
    })
}

fn blit(layer: &mut Layer, at: Vec2, sprite: &Sprite) {
    let origin = at - sprite.anchor;
    for y in 0..sprite.height {
        for x in 0..sprite.width {
            let src = sprite.pixels[y * sprite.width + x];
            if src >> 24 == 0 {
                continue;
            }
            let dx = origin.x.round() as i32 + x as i32;
            let dy = origin.y.round() as i32 + y as i32;
            if dx < 0 || dy < 0 || dx >= layer.width as i32 || dy >= layer.height as i32 {
                continue;
            }
            let i = dy as usize * layer.width + dx as usize;
            layer.pixels[i] = over_px(layer.pixels[i], src);
        }
    }
}

fn over_px(under: u32, src: u32) -> u32 {
    let [sr, sg, sb, sa] = src.to_le_bytes();
    if sa == 0 {
        return under;
    }
    if sa == 255 || under >> 24 == 0 {
        return src;
    }
    let [br, bg, bb, ba] = under.to_le_bytes();
    let alpha = sa as f32 / 255.0;
    let ua = ba as f32 / 255.0;
    let out_a = alpha + ua * (1.0 - alpha);
    if out_a <= 0.0 {
        return 0;
    }
    let mix = |src: u8, dst: u8| {
        let d = dst as f32 / 255.0;
        ((src as f32 / 255.0 * alpha + d * (1.0 - alpha)) * 255.0).clamp(0.0, 255.0) as u8
    };
    u32::from_le_bytes([mix(sr, br), mix(sg, bg), mix(sb, bb), (out_a * 255.0) as u8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_home_style_has_a_sleep_spot_and_paints() {
        for style in 0..crate::wardrobe::HOME_STYLES as u8 {
            let mut layer = Layer::new(280, 280);
            paint(&mut layer, Vec2::new(140.0, 200.0), 1.0, style);
            front(&mut layer, Vec2::new(140.0, 200.0), 1.0, style);
            assert!(layer.pixels.iter().any(|p| *p >> 24 > 20), "home {style}");
            let _ = sleep_ground(style);
            assert!(sleep_fit(style) > 0.5 && sleep_fit(style) <= 1.0);
            assert!(cushion_wide(style) > 40.0);
            assert!(reach(style, 1.0) > 80.0);
        }
        assert!(rest_lift(2) < 40.0);
        assert!(rest_lift(18) < 40.0);
        assert!(reach(18, 1.0) > reach(0, 1.0));
    }

    #[test]
    fn homes_cast_a_soft_shadow_instead_of_a_brown_base() {
        for style in 0..crate::wardrobe::HOME_STYLES as u8 {
            let mut layer = Layer::new(360, 360);
            paint(&mut layer, Vec2::new(180.0, 240.0), 1.0, style);
            assert!(
                layer.pixels.iter().any(|p| {
                    let [r, _, b, a] = p.to_le_bytes();
                    a > 8 && a < 80 && r < 160 && b > r
                }),
                "home {style} should keep a faint cool shadow"
            );
        }
    }

    #[test]
    fn old_home_styles_map_onto_the_new_beds() {
        assert_eq!(from_old(3), 0);
        assert_eq!(from_old(4), 1);
        assert_eq!(from_old(2), 3);
        assert_eq!(from_old(6), 16);
        assert_eq!(from_old(0), 0);
        assert_eq!(from_old(7), 2);
        assert_eq!(from_old(9), 2);
    }

    #[test]
    fn beds_stop_growing_at_absolute_unit() {
        assert_eq!(bed_scale_for(96.0), scale_for(96.0));
        assert_eq!(bed_scale_for(320.0), scale_for(320.0));
        assert_eq!(bed_scale_for(680.0), scale_for(320.0));
        assert!(scale_for(680.0) > bed_scale_for(680.0));
    }

    #[test]
    fn a_cached_bed_paints_the_same_pixels_twice() {
        let mut a = Layer::new(220, 220);
        let mut b = Layer::new(220, 220);
        paint(&mut a, Vec2::new(110.0, 160.0), 1.0, 0);
        paint(&mut b, Vec2::new(110.0, 160.0), 1.0, 0);
        assert_eq!(a.pixels, b.pixels);
    }

    #[test]
    fn a_cached_bed_rebuilds_only_when_style_or_size_changes() {
        let before = bed_rebuilds();
        let mut layer = Layer::new(220, 220);
        paint(&mut layer, Vec2::new(110.0, 160.0), 1.0, 1);
        let after_first = bed_rebuilds();
        paint(&mut layer, Vec2::new(110.0, 160.0), 1.0, 1);
        paint(&mut layer, Vec2::new(110.0, 160.0), 1.001, 1);
        assert_eq!(bed_rebuilds(), after_first, "same cloud size rebuilt");
        paint(&mut layer, Vec2::new(110.0, 160.0), 1.0, 2);
        assert!(bed_rebuilds() > after_first, "style change should rebuild");
        assert!(after_first > before);
        front(&mut layer, Vec2::new(110.0, 160.0), 1.0, 2);
        let after_lip = bed_rebuilds();
        front(&mut layer, Vec2::new(110.0, 160.0), 1.0, 2);
        assert_eq!(bed_rebuilds(), after_lip, "lip rebuilt without a size change");
    }
}
