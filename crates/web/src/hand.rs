use crate::pace::Pace;
use js_sys::{Array, Uint8Array};
use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::look::Look;
use pitterpat_core::model::{CELL, Model};
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::{Input, Pet};
use pitterpat_core::policy::Policy;
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::wardrobe::Outfit as Worn;
use pitterpat_core::wear::Accessory;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{
    DedicatedWorkerGlobalScope, ImageBitmap, ImageData, MessageEvent, OffscreenCanvas,
    OffscreenCanvasRenderingContext2d,
};

const FINEST: f32 = 0.014;
const CELL_PIXELS: f32 = 9.0;
const REMEMBERED: usize = 4;
const AWAY: f32 = 1.4;

type Outfit = (Species, usize, Accessory, Worn, u32);

struct Actor {
    id: u32,
    pet: Pet,
    canvas: Canvas,
    away: f32,
    bubble: pitterpat_core::yard::BubbleGlide,
}

struct Easel {
    paper: OffscreenCanvas,
    context: OffscreenCanvasRenderingContext2d,
    bytes: Vec<[u8; 4]>,
}

struct Hand {
    scope: DedicatedWorkerGlobalScope,
    actors: Vec<Actor>,
    models: Vec<(Outfit, Arc<Model>)>,
    easel: Easel,
    pace: Pace,
}

pub fn open() {
    let scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    let Some(easel) = Easel::new() else {
        return;
    };
    let mut hand =
        Hand { scope: scope.clone(), actors: Vec::new(), models: Vec::new(), easel, pace: Pace::default() };
    let listen = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
        let _ = hand.hear(&e.data().unchecked_into());
    });
    scope.set_onmessage(Some(listen.as_ref().unchecked_ref()));
    listen.forget();
    let _ = scope.post_message(&Array::of1(&"ready".into()));
}

fn number(message: &Array, at: u32) -> f32 {
    message.get(at).as_f64().unwrap_or(0.0) as f32
}

fn stamp_bubble(
    canvas: &mut Canvas,
    pet: &Pet,
    scale: f32,
    seconds: f32,
    glide: &mut pitterpat_core::yard::BubbleGlide,
) {
    let pose = pet.pose();
    let blueprint = &pet.model.blueprint;
    let bones = pose.bones(blueprint);
    let head = canvas.anchor
        + pitterpat_core::raster::ground_to_screen(
            bones[pitterpat_core::anatomy::HEAD].transform_point3(blueprint.head_centre),
        ) * scale;
    let neck_at = blueprint.head_centre - pitterpat_core::glam::Vec3::Z * blueprint.head_radius.z;
    let neck = canvas.anchor
        + pitterpat_core::raster::ground_to_screen(
            bones[pitterpat_core::anatomy::HEAD].transform_point3(neck_at),
        ) * scale;
    let ears = [pitterpat_core::anatomy::EAR_L, pitterpat_core::anatomy::EAR_R].map(|bone| {
        canvas.anchor
            + pitterpat_core::raster::ground_to_screen(bones[bone].transform_point3(blueprint.ear)) * scale
    });
    let tail: Vec<_> = pose
        .rope
        .iter()
        .map(|point| canvas.anchor + pitterpat_core::raster::ground_to_screen(*point) * scale)
        .collect();
    let face = pose.rotation * pitterpat_core::glam::Vec3::X;
    let behind = if face.x >= 0.0 { -1.0 } else { 1.0 };
    let reach = blueprint.head_radius.x.max(blueprint.head_radius.y) * scale * 1.7;
    let tall = blueprint.head_radius.z * scale * 3.4;
    let bubble_scale = (scale / 96.0).clamp(0.8, 2.4);
    let marked = pitterpat_core::yard::head_mark(
        &canvas.pixels,
        canvas.width,
        canvas.height,
        &pitterpat_core::yard::HeadFrame { head, neck_y: neck.y, ears, tail: &tail, reach, tall, behind },
    );
    let (rear, crown, bounds) = match marked {
        Some((tip, bounds)) => {
            let (rear, crown) = pitterpat_core::yard::bubble_mark(tip, head, behind);
            (rear, crown, Some(bounds))
        }
        None => {
            let rear = pet.model.blueprint.head_radius.x.max(pet.model.blueprint.head_radius.y) * scale;
            (rear, head.y - tall * 0.35, None)
        }
    };
    let placed = glide.place(
        pitterpat_core::yard::BubbleMark { head, rear, crown, behind, tall, scale: bubble_scale, bounds },
        seconds,
    );
    let placed = pitterpat_core::yard::emote_clamp(placed, bubble_scale, canvas.width, canvas.height);
    let mut layer = pitterpat_core::yard::Layer::new(canvas.width, canvas.height);
    let mark = pet.emote().unwrap_or('z');
    pitterpat_core::yard::emote(&mut layer, placed, bubble_scale, mark);
    for (dst, src) in canvas.pixels.iter_mut().zip(layer.pixels) {
        if src >> 24 == 0 {
            continue;
        }
        *dst = src;
    }
    canvas.cover(placed, pitterpat_core::yard::emote_radius(bubble_scale) + 2.0);
}

impl Hand {
    fn hear(&mut self, m: &Array) -> Option<()> {
        let id = number(m, 1) as u32;
        match m.get(0).as_string()?.as_str() {
            "dress" => {
                let look = Look::parse(&m.get(2).as_string()?).ok()?;
                let worn = Worn::parse(&m.get(6).as_string().unwrap_or_default());
                let model = self.model(
                    look,
                    worn,
                    (CELL_PIXELS / (number(m, 3) * self.pace.sharp)).clamp(FINEST, CELL),
                );
                let known = self.actors.iter_mut().find(|a| a.id == id);
                if let Some(actor) = known.filter(|a| a.pet.species == look.species) {
                    actor.pet.outfit = worn;
                    actor.pet.wear(model);
                    return None;
                }
                let mut pet = Pet::with_model(look.species, model, number(m, 4) as u32);
                pet.outfit = worn;
                if let Ok(gait) = m.get(5).dyn_into::<Uint8Array>() {
                    pet.race_with(Policy::decode(&gait.to_vec())?);
                    pet.set_off();
                }
                self.actors.retain(|a| a.id != id);
                self.actors.push(Actor {
                    id,
                    pet,
                    canvas: Canvas::default(),
                    away: 0.0,
                    bubble: pitterpat_core::yard::BubbleGlide::default(),
                });
            }
            "leave" => self.actors.retain(|a| a.id != id),
            "mood" => {
                let pet = &mut self.actors.iter_mut().find(|a| a.id == id)?.pet;
                pet.start(pet.species.habits().moves.get(number(m, 2) as usize)?.mood);
            }
            "hide" => self.actors.iter_mut().find(|a| a.id == id)?.pet.hide(),
            "step" => self.step(id, m)?,
            "portrait" => {
                let species = *Species::ALL.get(id as usize)?;
                let side = number(m, 2) as u32;
                let model = Arc::new(Model::build(species, 0, Accessory::None));
                let picture = self.easel.portrait(&Pet::with_model(species, model, 3), side)?;
                self.reply(&["portrait".into(), id.into(), picture.clone().into()], &picture);
            }
            "stl" => {
                let look = Look::parse(&m.get(2).as_string()?).ok()?;
                let data = Model::build_at(look.species, look.coat, look.accessory, 0.012).stl(60.0);
                let data = Uint8Array::from(data.as_slice());
                self.reply(&["stl".into(), look.species.id().into(), data.clone().into()], &data.buffer());
            }
            _ => {}
        }
        Some(())
    }

    fn model(&mut self, look: Look, worn: Worn, grain: f32) -> Arc<Model> {
        let outfit = (look.species, look.coat, look.accessory, worn, (grain * 1e4) as u32);
        if let Some((_, model)) = self.models.iter().find(|(o, _)| *o == outfit) {
            return model.clone();
        }
        let model = Arc::new(Model::dressed(look.species, look.coat, look.accessory, worn, grain));
        self.models.truncate(REMEMBERED - 1);
        self.models.insert(0, (outfit, model.clone()));
        model
    }

    fn step(&mut self, id: u32, m: &Array) -> Option<()> {
        let clock = self.scope.performance()?;
        let began = clock.now();
        let actor = self.actors.iter_mut().find(|a| a.id == id)?;
        let pointer = m.get(3).as_f64().map(|_| vec2(number(m, 3), number(m, 4)));
        let input =
            Input { pointer, clicked: number(m, 5) > 0.0, held: number(m, 9) > 0.0, scroll: number(m, 10) };
        let (scale, most) = (number(m, 6), number(m, 7));
        let outline = *Outline::ALL.get(number(m, 8) as usize)?;
        let travel = actor.pet.update(number(m, 2), input);
        actor.pet.sounds();
        if actor.pet.hidden() {
            actor.away += number(m, 2);
            if actor.away > AWAY {
                actor.away = 0.0;
                actor.pet.emerge();
            }
        }
        let density = most * self.pace.sharp;
        actor.pet.draw(&mut actor.canvas, scale * density, outline, self.pace.fine);
        if number(m, 11) > 0.0 {
            stamp_bubble(&mut actor.canvas, &actor.pet, scale * density, number(m, 2), &mut actor.bubble);
        } else {
            actor.bubble.rest();
        }
        let picture = self.easel.picture(&actor.canvas)?;
        let size = vec2(actor.canvas.width as f32, actor.canvas.height as f32) / density;
        let anchor = actor.canvas.anchor / density;
        let wanted = actor.pet.wanted_fps();
        let fps = if actor.pet.mood() == Some(Mood::Nap) { wanted } else { wanted.max(60.0) };
        let ended = clock.now();
        self.pace.took(id, ended, ended - began);
        let numbers = [size, anchor, travel].map(|v| v.to_array()).concat();
        let mut parts: Vec<JsValue> = vec!["frame".into(), id.into(), picture.clone().into(), fps.into()];
        parts.extend(numbers.into_iter().map(JsValue::from));
        self.reply(&parts, &picture);
        Some(())
    }

    fn reply(&self, parts: &[JsValue], handed_over: &JsValue) {
        let message: Array = parts.iter().collect();
        let _ = self.scope.post_message_with_transfer(&message, &Array::of1(handed_over));
    }
}

impl Easel {
    fn new() -> Option<Easel> {
        let paper = OffscreenCanvas::new(1, 1).ok()?;
        let kept_in_memory = js_sys::Object::new();
        js_sys::Reflect::set(&kept_in_memory, &"willReadFrequently".into(), &true.into()).ok()?;
        let context = paper.get_context_with_context_options("2d", &kept_in_memory).ok()??;
        let context = context.dyn_into().ok()?;
        Some(Easel { paper, context, bytes: Vec::new() })
    }

    fn picture(&mut self, canvas: &Canvas) -> Option<ImageBitmap> {
        let [x0, y0, x1, y1] = canvas.bounds();
        self.lay(canvas.width as u32, canvas.height as u32);
        self.bytes.clear();
        for y in y0..y1 {
            let row = &canvas.pixels[y * canvas.width + x0..y * canvas.width + x1];
            self.bytes.extend(row.iter().map(|p| straight(*p)));
        }
        self.put(x1.saturating_sub(x0) as u32, vec2(x0 as f32, y0 as f32));
        self.paper.transfer_to_image_bitmap().ok()
    }

    fn portrait(&mut self, pet: &Pet, side: u32) -> Option<ImageBitmap> {
        let mut canvas = Canvas::default();
        pet.draw_portrait(&mut canvas, side as f32 * 0.84, Outline::Sticker);
        let [x0, y0, x1, y1] = canvas.solid_bounds();
        self.lay(side, side);
        self.bytes.clear();
        self.bytes.extend(canvas.pixels.iter().map(|p| straight(*p)));
        let middle = vec2((x0 + x1) as f32, (y0 + y1) as f32) * 0.5;
        self.put(canvas.width as u32, (Vec2::splat(side as f32 * 0.5) - middle).round());
        self.paper.transfer_to_image_bitmap().ok()
    }

    fn lay(&self, width: u32, height: u32) {
        if self.paper.width() != width || self.paper.height() != height {
            self.paper.set_width(width);
            self.paper.set_height(height);
        }
    }

    fn put(&self, width: u32, at: Vec2) {
        let bytes = Clamped(self.bytes.as_flattened());
        if let Ok(image) = ImageData::new_with_u8_clamped_array(bytes, width) {
            let _ = self.context.put_image_data(&image, at.x.into(), at.y.into());
        }
    }
}

pub fn straight(p: u32) -> [u8; 4] {
    let [r, g, b, a] = p.to_le_bytes();
    if a == 0 || a == 255 {
        return [r, g, b, a];
    }
    let whole = |v: u8| (u32::from(v) * 255 / u32::from(a)).min(255) as u8;
    [whole(r), whole(g), whole(b), a]
}
