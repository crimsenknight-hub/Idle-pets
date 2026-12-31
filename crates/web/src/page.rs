use crate::hand::straight;
use crate::panel::{self, Panel};
use crate::view::{Helper, View, move_to};
use crate::words::{SIZES, STAGES, SYSTEMS, hiding, label, short_code, wear_command};
use pitterpat_core::anatomy::rgb;
use pitterpat_core::animals::Species;
use pitterpat_core::cursor::Cursor;
use pitterpat_core::glam::{Vec2, Vec3, vec2};
use pitterpat_core::link::{HIDE, slug};
use pitterpat_core::look::Look;
use pitterpat_core::raster::{Outline, ground_to_screen, screen_to_ground};
use pitterpat_core::wardrobe::Outfit as Worn;
use pitterpat_core::wear::Accessory;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::Clamped;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, HtmlElement, ImageBitmap, ImageData,
    MessageEvent, PointerEvent, Window,
};

const BIG_PIXELS: f32 = 980.0;
const CANVAS_WIDTH: f32 = 2.5;
const NARROW: f64 = 736.0;
const LANE: f32 = 82.0;
const HELPERS: usize = 3;
const FIRST_RUNNER: u32 = 2;
const PATIENCE: f64 = 6000.0;
const NOTCH: f64 = 100.0;
const BODY: f64 = 0.45;
const BEYOND: f64 = 1.3;

type Outfit = (Species, usize, Accessory, Worn);

struct Actor {
    id: u32,
    helper: usize,
    view: View,
    gait: Option<js_sys::Uint8Array>,
    wears: Option<Outfit>,
    waiting: bool,
    due: f64,
    last: f64,
    held: bool,
    scroll: f64,
}

struct Step {
    pointer: Option<Vec2>,
    clicked: bool,
    scale: f32,
    density: f32,
    bubbles: bool,
}

impl Actor {
    fn new(id: u32, helper: usize, element: HtmlCanvasElement) -> Option<Actor> {
        let view = View::new(element)?;
        Some(Actor {
            id,
            helper,
            view,
            gait: None,
            wears: None,
            waiting: false,
            due: 0.0,
            last: 0.0,
            held: false,
            scroll: 0.0,
        })
    }

    fn start_over(&mut self) {
        self.wears = None;
        self.waiting = false;
        self.due = 0.0;
        self.view.stale = true;
    }

    fn step(&mut self, helpers: &[Helper], look: Look, worn: Worn, now: f64, step: Step) -> bool {
        let helper = &helpers[self.helper];
        if self.waiting || !helper.ready || now + 2.0 < self.due {
            return false;
        }
        let outfit = (look.species, look.coat, look.accessory, worn);
        if self.wears != Some(outfit) {
            let gait = self.gait.clone().map_or(JsValue::NULL, JsValue::from);
            let pixels = step.scale * step.density;
            helper.tell(&[
                "dress".into(),
                self.id.into(),
                look.code().into(),
                pixels.into(),
                (self.id * 2 + 7).into(),
                gait,
                worn.code().into(),
            ]);
            self.wears = Some(outfit);
        }
        let elapsed = ((now - self.last) / 1000.0).clamp(0.0, 1.0);
        let outline = Outline::ALL.iter().position(|o| *o == look.outline).unwrap_or(0) as u32;
        let [x, y] = step.pointer.map_or([JsValue::NULL; 2], |p| [p.x.into(), p.y.into()]);
        helper.tell(&[
            "step".into(),
            self.id.into(),
            elapsed.into(),
            x,
            y,
            u32::from(step.clicked).into(),
            step.scale.into(),
            step.density.into(),
            outline.into(),
            u32::from(self.held).into(),
            std::mem::take(&mut self.scroll).into(),
            u32::from(self.id == 1 && step.bubbles).into(),
        ]);
        self.last = now;
        self.waiting = true;
        true
    }
}

impl Page {
    fn actors(&mut self) -> impl Iterator<Item = &mut Actor> {
        [&mut self.small, &mut self.big].into_iter().chain(self.runners.iter_mut().map(|r| &mut r.actor))
    }

    fn unanswered(&mut self, now: f64) -> bool {
        self.actors().any(|a| a.waiting && now - a.last > PATIENCE)
    }
}

struct Runner {
    actor: Actor,
    at: f32,
    finish: f32,
    ground: f64,
}

pub struct Page {
    pub look: Look,
    pub cursor: Option<Cursor>,
    pub outfit: Worn,
    pub panel: Option<Panel>,
    helpers: Vec<Helper>,
    small: Actor,
    big: Actor,
    stage: HtmlElement,
    runners: Vec<Runner>,
    runners_met: u32,
    race: Option<Species>,
    portraits: Vec<View>,
    handle: HtmlElement,
    at: (f64, f64),
    pointer: Option<(f64, f64)>,
    clicked: bool,
    still: bool,
}

pub type Shared = Rc<RefCell<Page>>;
type Frame = Closure<dyn FnMut(f64)>;

pub fn window() -> Window {
    web_sys::window().expect("runs in a browser")
}

pub fn document() -> Document {
    window().document().expect("has a document")
}

pub fn find<T: JsCast>(id: &str) -> T {
    document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into().ok())
        .unwrap_or_else(|| panic!("#{id} is on the page"))
}

pub fn make<T: JsCast>(tag: &str) -> T {
    document()
        .create_element(tag)
        .ok()
        .and_then(|e| e.dyn_into().ok())
        .unwrap_or_else(|| panic!("can make a {tag}"))
}

pub fn on<E: wasm_bindgen::convert::FromWasmAbi + 'static>(
    target: &web_sys::EventTarget,
    name: &str,
    run: impl FnMut(E) + 'static,
) {
    let handler = Closure::<dyn FnMut(E)>::new(run);
    let _ = target.add_event_listener_with_callback(name, handler.as_ref().unchecked_ref());
    handler.forget();
}

fn size_of_view() -> (f64, f64) {
    let get = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
    (get(window().inner_width()), get(window().inner_height()))
}

fn density() -> f64 {
    window().device_pixel_ratio().clamp(1.0, 3.0)
}

pub fn open() {
    let hash = window().location().hash().unwrap_or_default();
    let panel = Panel::arrive(&hash);
    let chosen = || (Look::parse(hash.trim_start_matches('#')).unwrap_or_default(), None);
    let (look, cursor, outfit) = panel.as_ref().map_or_else(
        || {
            let (look, cursor) = chosen();
            (look, cursor, Worn::NONE)
        },
        Panel::wears,
    );
    let (Some(small), Some(big)) = (Actor::new(0, 0, find("pet")), Actor::new(1, 1, find("big"))) else {
        return;
    };
    let calm =
        window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    let (w, h) = size_of_view();
    let page = Rc::new(RefCell::new(Page {
        look,
        cursor,
        outfit,
        panel,
        helpers: Vec::new(),
        small,
        big,
        stage: find("stage"),
        runners: Vec::new(),
        runners_met: 0,
        race: None,
        portraits: Vec::new(),
        handle: make("div"),
        at: if w < NARROW { (w * 0.82, h * 0.86) } else { (w * 0.46, h * 0.5) },
        pointer: None,
        clicked: false,
        still: calm,
    }));
    listen(&page);
    feel(&page);
    offer_animals(&page);
    offer_systems();
    offer_copying();
    hire(&page);
    return_to_life(&page);
    refresh(&page);
    race(&page);
    panel::open(&page);
    animate(page);
}

fn listen(page: &Shared) {
    for name in ["pointermove", "pointerdown"] {
        let p = page.clone();
        on(&window(), name, move |e: PointerEvent| {
            let mut p = p.borrow_mut();
            p.pointer = Some((e.client_x().into(), e.client_y().into()));
            p.clicked |= e.type_() == "pointerdown";
        });
    }
    let still: HtmlElement = find("still");
    let p = page.clone();
    let show = move |on: bool| {
        let b: HtmlElement = find("still");
        b.set_text_content(Some(if on { "Let it follow" } else { "Keep it still" }));
        let _ = b.set_attribute("aria-pressed", if on { "true" } else { "false" });
    };
    show(page.borrow().still);
    on(&still, "click", move |_: web_sys::Event| {
        let mut p = p.borrow_mut();
        p.still = !p.still;
        show(p.still);
    });
    let p = page.clone();
    on(&find::<HtmlElement>("again"), "click", move |_: web_sys::Event| race(&p));
    let p = page.clone();
    on(&find::<HtmlElement>("stl"), "click", move |_: web_sys::Event| {
        let p = p.borrow();
        p.helpers[HELPERS - 1].tell(&["stl".into(), 0.into(), p.look.code().into()]);
    });
}

fn feel(page: &Shared) {
    let handle = page.borrow().handle.clone();
    handle.set_id("handle");
    let _ = handle.set_attribute("aria-hidden", "true");
    let _ = document().body().map(|b| b.append_child(&handle));
    let p = page.clone();
    on(&window(), "pointerdown", move |e: PointerEvent| {
        let mut p = p.borrow_mut();
        let (wide, tall) = size_of_view();
        let unit = f64::from(Look::fitted(p.look.size, wide as f32, tall as f32, 1.0));
        let off = (f64::from(e.client_x()) - p.at.0).hypot(f64::from(e.client_y()) - p.at.1 + unit * 0.4);
        let on_it = off < (unit * BODY).max(14.0) && !p.still;
        let touched = e.target() == Some(p.handle.clone().into());
        p.small.held = if e.pointer_type() == "mouse" { e.button() == 0 } else { touched };
        if on_it
            && p.small.held
            && let Some(body) = document().body()
        {
            let _ = body.class_list().add_1("holding");
        }
    });
    for name in ["pointerup", "pointercancel", "pointermove"] {
        let p = page.clone();
        on(&window(), name, move |e: PointerEvent| {
            let mut p = p.borrow_mut();
            if !p.small.held || (name == "pointermove" && e.buttons() != 0) {
                return;
            }
            p.small.held = false;
            let _ = document().body().map(|b| b.class_list().remove_1("holding"));
        });
    }
    let p = page.clone();
    let mut last = window().scroll_y().unwrap_or(0.0);
    on(&window(), "scroll", move |_: web_sys::Event| {
        let now = window().scroll_y().unwrap_or(last);
        let mut p = p.borrow_mut();
        if !p.still {
            p.small.scroll = (p.small.scroll + (now - last) / NOTCH).clamp(-9.0, 9.0);
        }
        last = now;
    });
    let through = handle.clone();
    on(&handle, "click", move |e: PointerEvent| {
        let _ = through.style().set_property("display", "none");
        let below = document().element_from_point(e.client_x() as f32, e.client_y() as f32);
        let _ = through.style().remove_property("display");
        if let Some(below) = below.and_then(|b| b.dyn_into::<HtmlElement>().ok()) {
            below.click();
        }
    });
}

fn return_to_life(page: &Shared) {
    let p = page.clone();
    on(&document(), "visibilitychange", move |_: web_sys::Event| {
        if !document().hidden() {
            revive(&p);
        }
    });
    let p = page.clone();
    on(&window(), "pageshow", move |e: web_sys::PageTransitionEvent| {
        if e.persisted() {
            revive(&p);
        }
    });
}

fn revive(page: &Shared) {
    {
        let mut p = page.borrow_mut();
        p.helpers.clear();
        p.actors().for_each(Actor::start_over);
        p.portraits.iter_mut().for_each(|v| v.stale = true);
    }
    hire(page);
}

fn hire(page: &Shared) {
    for i in 0..HELPERS {
        let p = page.clone();
        let helper = Helper::hire(move |e: MessageEvent| {
            let _ = hear(&mut p.borrow_mut(), i, &e.data().unchecked_into());
        });
        page.borrow_mut().helpers.extend(helper);
    }
}

fn hear(p: &mut Page, helper: usize, m: &js_sys::Array) -> Option<()> {
    let number = |i: u32| m.get(i).as_f64().unwrap_or(0.0);
    match m.get(0).as_string()?.as_str() {
        "ready" => {
            p.helpers[helper].ready = true;
            let side = (120.0 * density()).round();
            let mine = if helper == HELPERS - 1 { p.portraits.len() } else { 0 };
            for i in 0..mine {
                p.helpers[helper].tell(&["portrait".into(), (i as u32).into(), side.into()]);
            }
        }
        "portrait" => p.portraits.get_mut(number(1) as usize)?.show(&m.get(2).unchecked_into()),
        "stl" => save(&format!("{}.stl", m.get(1).as_string()?), &m.get(2)),
        "frame" => {
            let id = number(1) as u32;
            let picture: ImageBitmap = m.get(2).unchecked_into();
            let travel = vec2(number(8) as f32, number(9) as f32);
            let runner = p.runners.iter().position(|r| r.actor.id == id);
            let actor = match (id, runner) {
                (0, _) => &mut p.small,
                (1, _) => &mut p.big,
                (_, i) => &mut p.runners[i?].actor,
            };
            actor.waiting = false;
            actor.due = actor.last + 1000.0 / number(3).max(1.0);
            actor.view.show(&picture);
            actor.view.fit(number(4), number(5));
            if id == 1 {
                p.big.view.settle();
            }
            if id == 0 {
                let (w, h) = size_of_view();
                let unit = f64::from(Look::fitted(p.look.size, w as f32, h as f32, 1.0));
                let step = ground_to_screen(travel.extend(0.0));
                let beyond = unit * BEYOND;
                p.at.0 = (p.at.0 + f64::from(step.x) * unit).clamp(-beyond, w + beyond);
                p.at.1 = (p.at.1 + f64::from(step.y) * unit).clamp(-beyond, h + beyond);
                move_to(&p.handle, p.at.0 - unit * BODY, p.at.1 - unit * BODY * 1.7);
                move_to(&p.small.view.element, p.at.0 - number(6), p.at.1 - number(7));
            } else if let Some(r) = runner.map(|i| &mut p.runners[i]) {
                r.at = (r.at + travel.x).clamp(-0.3, r.finish + 0.2);
                let x = f64::from((r.at + 0.75) * LANE) - number(6);
                move_to(&r.actor.view.element, x, r.ground - number(7));
            }
        }
        _ => {}
    }
    Some(())
}

fn save(name: &str, data: &JsValue) {
    let parts = js_sys::Array::of1(data);
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let link: web_sys::HtmlAnchorElement = make("a");
    link.set_href(&url);
    link.set_download(name);
    link.click();
    let _ = web_sys::Url::revoke_object_url(&url);
}

fn offer_animals(page: &Shared) {
    let sheet: Element = find("animals");
    for species in Species::ALL {
        let canvas: HtmlCanvasElement = make("canvas");
        let _ = canvas.set_attribute("aria-hidden", "true");
        let button = choice(page, species.habits().name, move |l| {
            if l.species != species {
                *l = Look { species, coat: 0, ..*l };
            }
        });
        let _ = button.set_attribute("data-id", species.id());
        let _ = button.prepend_with_node_1(&canvas);
        let _ = sheet.append_child(&button);
        page.borrow_mut().portraits.extend(View::new(canvas));
    }
}

fn choice(page: &Shared, text: &str, change: impl Fn(&mut Look) + 'static) -> HtmlElement {
    let button: HtmlElement = make("button");
    let _ = button.set_attribute("type", "button");
    let _ = button.append_with_str_1(text);
    let page = page.clone();
    on(&button, "click", move |_: web_sys::Event| {
        change(&mut page.borrow_mut().look);
        refresh(&page);
        if page.borrow().race != Some(page.borrow().look.species) {
            race(&page);
        }
    });
    button
}

pub fn refresh(page: &Shared) {
    let look = page.borrow().look;
    let habits = look.species.habits();
    let named = page
        .borrow()
        .panel
        .as_ref()
        .map(|p| p.app_name())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| habits.name.to_string());
    find::<Element>("ask-title").set_text_content(Some(&format!("Ask {named} to")));
    if let Some(body) = document().body() {
        let _ = body.style().set_property("--ground", habits.ground);
    }
    let (view_w, view_h) = size_of_view();
    let shown = Look::fitted(look.size, view_w as f32, view_h as f32, 1.0);
    let wide = format!("{}px", (shown * BODY as f32 * 2.0).max(28.0));
    let _ = page.borrow().handle.style().set_property("--wide", &wide);
    let code = short_code(look);
    find::<Element>("wear").set_text_content(Some(&wear_command(look, None)));
    point(None);
    if let Ok(history) = window().history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("#{code}")));
    }
    let _ = find::<Element>("big")
        .set_attribute("aria-label", &format!("A {} {}", look.coat_name(), look.species.id()));

    let buttons = document().query_selector_all("#animals button").ok();
    for i in 0..buttons.as_ref().map_or(0, |b| b.length()) {
        if let Some(b) = buttons.as_ref().and_then(|b| b.item(i)).and_then(|b| b.dyn_into::<Element>().ok()) {
            press(&b, b.get_attribute("data-id").as_deref() == Some(look.species.id()));
        }
    }

    let fill = |id: &str, options: Vec<(HtmlElement, bool)>| {
        let row: Element = find(id);
        let had_focus =
            document().active_element().filter(|a| row.contains(Some(a))).and_then(|a| a.text_content());
        row.set_text_content(None);
        for (button, on) in options {
            press(&button, on);
            let _ = row.append_child(&button);
            if had_focus.is_some() && had_focus == button.text_content() {
                let _ = button.focus();
            }
        }
    };
    let coats = look.species.blueprint().coats;
    fill(
        "coats",
        coats
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let button = choice(page, &label(c.name), move |l| l.coat = i);
                let _ = button.prepend_with_node_1(&swatch(rgb(c.fur)));
                (button, i == look.coat % coats.len())
            })
            .collect(),
    );
    fill(
        "wears",
        Accessory::ALL
            .into_iter()
            .map(|a| {
                let name = if a == Accessory::None { "Nothing".into() } else { label(a.id()) };
                (choice(page, &name, move |l| l.accessory = a), a == look.accessory)
            })
            .collect(),
    );
    fill(
        "sizes",
        SIZES
            .into_iter()
            .map(|(name, px)| (choice(page, name, move |l| l.size = px), px == look.size))
            .collect(),
    );
    fill(
        "outlines",
        Outline::ALL
            .into_iter()
            .map(|o| (choice(page, &label(o.id()), move |l| l.outline = o), o == look.outline))
            .collect(),
    );
    let row: Element = find("moods");
    row.set_text_content(None);
    let moves = habits.moves.iter().enumerate().map(|(i, m)| (m.label, Some(i as u32)));
    for (name, wish) in moves.chain([(hiding(habits.den.kind), None)]) {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        button.set_text_content(Some(name));
        let page = page.clone();
        let trick = wish.map_or(HIDE.into(), |_| slug(name));
        on(&button, "click", move |_: web_sys::Event| {
            ask(&page, wish);
            panel::perform(&page, &trick);
        });
        let _ = row.append_child(&button);
    }
    panel::dress(page);
}

fn swatch(colour: Vec3) -> HtmlElement {
    let dot: HtmlElement = make("span");
    dot.set_class_name("swatch");
    let v = (colour * 255.0).as_uvec3();
    let _ = dot.style().set_property("background", &format!("rgb({} {} {})", v.x, v.y, v.z));
    dot
}

fn point(cursor: Option<Cursor>) {
    let Some(root) = document().document_element().and_then(|e| e.dyn_into::<HtmlElement>().ok()) else {
        return;
    };
    let picture = cursor.and_then(|c| {
        let art = c.art(32);
        let bytes: Vec<[u8; 4]> = art.pixels.iter().map(|p| straight(*p)).collect();
        let side = art.side as u32;
        let image = ImageData::new_with_u8_clamped_array(Clamped(bytes.as_flattened()), side).ok()?;
        let canvas: HtmlCanvasElement = make("canvas");
        canvas.set_width(side);
        canvas.set_height(side);
        let context: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
        context.put_image_data(&image, 0.0, 0.0).ok()?;
        let url = canvas.to_data_url().ok()?;
        Some(format!("url({url}) {} {}, auto", art.hot.0, art.hot.1))
    });
    let _ = match picture {
        Some(p) => root.style().set_property("--cursor", &p),
        None => root.style().remove_property("--cursor").map(|_| ()),
    };
}

fn ask(page: &Shared, wish: Option<u32>) {
    let mut p = page.borrow_mut();
    p.clicked = false;
    for actor in [&p.small, &p.big] {
        let Some(helper) = p.helpers.get(actor.helper) else {
            continue;
        };
        match wish {
            Some(i) => helper.tell(&["mood".into(), actor.id.into(), i.into()]),
            None => helper.tell(&["hide".into(), actor.id.into()]),
        }
    }
}

pub fn press(button: &Element, on: bool) {
    let _ = button.set_attribute("aria-pressed", if on { "true" } else { "false" });
}

fn offer_systems() {
    let agent = window().navigator().user_agent().unwrap_or_default();
    let here = if agent.contains("Windows") {
        "windows"
    } else if agent.contains("Mac") {
        "mac"
    } else {
        "linux"
    };
    let choose = |id: &str| {
        let system = SYSTEMS.iter().find(|s| s.id == id).unwrap_or(&SYSTEMS[2]);
        find::<Element>("how").set_text_content(Some(system.how));
        find::<Element>("command").set_text_content(Some(system.command));
        let file: Element = find("file");
        let _ = file.remove_attribute("href");
        file.set_text_content(Some(system.file));
        for s in &SYSTEMS {
            if let Ok(Some(b)) = document().query_selector(&format!("[data-os={}]", s.id)) {
                press(&b, s.id == system.id);
            }
        }
    };
    choose(here);
    for s in &SYSTEMS {
        if let Ok(Some(b)) = document().query_selector(&format!("[data-os={}]", s.id)) {
            on(&b, "click", move |_: web_sys::Event| choose(s.id));
        }
    }
}

fn offer_copying() {
    let buttons = document().query_selector_all("[data-copy]").ok();
    for i in 0..buttons.as_ref().map_or(0, |b| b.length()) {
        let Some(button) =
            buttons.as_ref().and_then(|b| b.item(i)).and_then(|b| b.dyn_into::<Element>().ok())
        else {
            continue;
        };
        let target = button.clone();
        on(&target, "click", move |_: web_sys::Event| {
            let button = button.clone();
            spawn_local(async move {
                let source = button.get_attribute("data-copy").unwrap_or_default();
                let text = find::<Element>(&source).text_content().unwrap_or_default();
                let done = JsFuture::from(window().navigator().clipboard().write_text(&text)).await;
                button.set_text_content(Some(if done.is_ok() { "Copied" } else { "Select it" }));
                let reset = Closure::once_into_js(move || button.set_text_content(Some("Copy")));
                let _ = window()
                    .set_timeout_with_callback_and_timeout_and_arguments_0(reset.unchecked_ref(), 1600);
            });
        });
    }
}

async fn gait_file(url: &str) -> Option<js_sys::Uint8Array> {
    let reply: web_sys::Response =
        JsFuture::from(window().fetch_with_str(url)).await.ok()?.dyn_into().ok()?;
    let body = JsFuture::from(reply.array_buffer().ok()?).await.ok()?;
    reply.ok().then(|| js_sys::Uint8Array::new(&body))
}

async fn stage(species: Species, index: usize) -> Option<js_sys::Uint8Array> {
    let last = index + 1 == STAGES.len();
    let name = if last { String::new() } else { format!(".stage{index}") };
    let wanted = format!("gaits/{}{name}.gait", species.id());
    if let Some(gait) = gait_file(&wanted).await {
        return Some(gait);
    }
    gait_file(&format!("gaits/{}.gait", species.id())).await
}

fn race(page: &Shared) {
    if page.borrow().panel.is_some() {
        return;
    }
    let page = page.clone();
    spawn_local(async move {
        let species = page.borrow().look.species;
        page.borrow_mut().race = Some(species);
        let swims = species.swim().is_some();
        find::<HtmlElement>("race").set_hidden(swims);
        let mut gaits = Vec::new();
        for i in 0..if swims { 0 } else { STAGES.len() } {
            gaits.extend(stage(species, i).await.map(|g| (i, g)));
        }
        let mut p = page.borrow_mut();
        if p.look.species != species {
            return;
        }
        let lanes: Element = find("lanes");
        lanes.set_text_content(None);
        for r in std::mem::take(&mut p.runners) {
            p.helpers[r.actor.helper].tell(&["leave".into(), r.actor.id.into()]);
        }
        for (i, gait) in gaits {
            let lane: Element = make("li");
            let name: Element = make("span");
            name.set_text_content(Some(STAGES[i]));
            let canvas: HtmlCanvasElement = make("canvas");
            let _ = canvas.set_attribute("aria-hidden", "true");
            let _ = lane.append_child(&name);
            let _ = lane.append_child(&canvas);
            let _ = lanes.append_child(&lane);
            let id = FIRST_RUNNER + p.runners_met;
            p.runners_met += 1;
            if let Some(mut actor) = Actor::new(id, 1 + i % (HELPERS - 1), canvas) {
                actor.gait = Some(gait);
                p.runners.push(Runner { actor, at: 0.0, finish: 0.0, ground: 0.0 });
            }
        }
    });
}

fn animate(page: Shared) {
    let next: Rc<RefCell<Option<Frame>>> = Rc::default();
    let again = next.clone();
    *next.borrow_mut() = Some(Closure::new(move |now: f64| {
        tick(&mut page.borrow_mut(), now);
        if page.borrow_mut().unanswered(now) {
            revive(&page);
        }
        if let Some(f) = again.borrow().as_ref() {
            let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
        }
    }));
    if let Some(f) = next.borrow().as_ref() {
        let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
    }
}

fn tick(p: &mut Page, now: f64) {
    if p.helpers.len() < HELPERS {
        return;
    }
    if document().hidden() || !document().has_focus().unwrap_or(true) {
        return;
    }
    let density = density() as f32;
    let look = p.look;

    let (wide, tall) = size_of_view();
    let scale = Look::fitted(look.size, wide as f32, tall as f32, 1.0);
    let pointer = p
        .pointer
        .filter(|_| !p.still)
        .map(|q| screen_to_ground(vec2((q.0 - p.at.0) as f32, (q.1 - p.at.1) as f32) / scale));
    if p.panel.is_none()
        && p.small.step(
            &p.helpers,
            look,
            Worn::NONE,
            now,
            Step { pointer, clicked: p.clicked, scale, density, bubbles: false },
        )
    {
        p.clicked = false;
    }

    let area = p.stage.get_bounding_client_rect();
    if area.bottom() > 0.0 {
        let scale = area.width() as f32 / CANVAS_WIDTH;
        let from = (area.left() + area.width() * 0.5, area.top() + area.height() * 0.74);
        let toward = p.pointer.map(|q| {
            let toward = screen_to_ground(vec2((q.0 - from.0) as f32, (q.1 - from.1) as f32) / scale);
            toward.clamp_length_max(0.55)
        });
        let pointer = toward.or(Some(vec2(-0.35, -0.45)));
        let density = density.min(BIG_PIXELS / scale);
        let bubbles = p.panel.as_ref().is_some_and(Panel::mood_bubbles);
        p.big.step(
            &p.helpers,
            look,
            p.outfit,
            now,
            Step { pointer, clicked: false, scale, density, bubbles },
        );
    }

    for r in &mut p.runners {
        let Some(lane) = r.actor.view.element.parent_element() else {
            continue;
        };
        let area = lane.get_bounding_client_rect();
        if area.bottom() < 0.0 || area.top() > tall {
            r.actor.last = now;
            continue;
        }
        r.finish = (area.width() as f32 * 0.93 - LANE) / LANE;
        r.ground = area.height() * 0.84;
        let left = r.finish - r.at;
        let pointer = Some(if left > 0.0 { vec2(left + 0.45, 0.0) } else { vec2(0.3, -0.4) });
        r.actor.step(
            &p.helpers,
            look,
            Worn::NONE,
            now,
            Step { pointer, clicked: false, scale: LANE, density, bubbles: false },
        );
    }
}
