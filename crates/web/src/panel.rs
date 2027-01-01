use crate::app::{App, FRAMES, IDLE, NAPS, Pairs, Reach, news, status};
use crate::page::{Shared, document, find, make, on, press, refresh, window};
use pitterpat_core::cursor::Cursor;
use pitterpat_core::gacha::{self, Item};
use pitterpat_core::link::{PACES, Version};
use pitterpat_core::look::Look;
use pitterpat_core::wardrobe::{Outfit, Slot};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Element, HtmlElement, RequestCache, RequestCredentials, RequestInit, Storage};

const KEPT: &str = "pitterpat-app";
const KEPT_DIRECT: &str = "pitterpat-app-direct";
const SETTLE: i32 = 900;
const LONGEST_UPDATE: f64 = 90_000.0;
const SWITCHES: [(&str, &str); 4] = [
    ("sound", "Sounds"),
    ("paused", "Hide Me!"),
    ("starts", "Start with this computer"),
    ("obs", "OBS mode"),
];

pub struct Panel {
    app: App,
    reach: Reach,
    refused: bool,
    changed: Pairs,
    look: Look,
    cursor: Option<Cursor>,
    outfit: Outfit,
    last_random_outfit: Outfit,
    turn: u32,
    watching: bool,
    last_told: f64,
    preview_signature: String,
}

impl Panel {
    pub fn mood_bubbles(&self) -> bool {
        self.app.is_on("mood_bubbles")
    }

    pub fn arrive(hash: &str) -> Option<Panel> {
        if is_inside_another_page() {
            return None;
        }
        let fresh = App::parse(hash);
        if fresh.is_some() {
            let _ = window().history().ok()?.replace_state_with_url(&JsValue::NULL, "", Some("./"));
        }
        let kept = || App::parse(&storage()?.get_item(KEPT).ok()??);
        let is_fresh = fresh.is_some();
        let app = fresh.or_else(kept)?;
        if is_fresh {
            keep(KEPT_DIRECT, "");
        }
        let look = Look::parse(app.get("look")).unwrap_or_default();
        let cursor = cursor_of(&app);
        let outfit = Outfit::parse(app.get("outfit"));
        let mut panel = Panel {
            app,
            reach: Reach::Trying,
            refused: false,
            changed: Pairs::default(),
            look,
            cursor,
            outfit,
            last_random_outfit: outfit,
            turn: 0,
            watching: false,
            last_told: js_sys::Date::now(),
            preview_signature: String::new(),
        };
        panel.keep();
        Some(panel)
    }

    pub fn wears(&self) -> (Look, Option<Cursor>, Outfit) {
        (self.look, self.cursor, self.outfit)
    }

    pub fn app_name(&self) -> String {
        self.app.get("name").to_string()
    }

    fn keep(&mut self) {
        keep(KEPT, &self.app.render());
    }
}

fn is_inside_another_page() -> bool {
    let parent = window().parent().ok().flatten();
    parent.is_none_or(|p| !js_sys::Object::is(p.as_ref(), window().as_ref()))
}

fn storage() -> Option<Storage> {
    window().session_storage().ok()?
}

fn keep(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

fn cursor_of(_: &App) -> Option<Cursor> {
    None
}

pub fn open(page: &Shared) {
    if page.borrow().panel.is_none() {
        return;
    }
    if let Some(body) = document().body() {
        let _ = body.class_list().add_1("connected");
    }
    document().set_title("Desktop Freeloaders settings");
    let _ = find::<Element>("panel").remove_attribute("hidden");
    offer_numbers(page, "paces", "speed", &PACES);
    offer_numbers(page, "naps", "nap_after", &NAPS);
    offer_numbers(page, "frames", "max_fps", &FRAMES);
    offer_switches(page);
    offer_wardrobe(page);
    offer_hoard(page);
    offer_toys(page);
    offer_pets(page);
    offer_looks(page);
    arrange_pages();
    match with(page, |p| p.app.get("focus").to_string()).as_deref() {
        Some("starter") => select_page("unlocks"),
        Some("name") => {
            select_page("general");
            let _ = find::<HtmlElement>("pet-name").focus();
        }
        _ => select_page("general"),
    }
    let p = page.clone();
    on(&find::<HtmlElement>("retry"), "click", move |_: web_sys::Event| connect(&p));
    let again = page.clone();
    on(&find::<HtmlElement>("retry-again"), "click", move |_: web_sys::Event| connect(&again));
    on(&find::<HtmlElement>("leave"), "click", move |_: web_sys::Event| {
        if let Some(s) = storage() {
            let _ = s.remove_item(KEPT);
        }
        let _ = window().location().reload();
    });
    let p = page.clone();
    on(&window(), "focus", move |_: web_sys::Event| {
        if with(&p, |panel| panel.reach) == Some(Reach::Direct) {
            watch(&p, 0);
        }
    });
    let p = page.clone();
    on(&find::<HtmlElement>("panel"), "pointerdown", move |_: web_sys::Event| {
        if with(&p, |panel| panel.reach) == Some(Reach::Direct) {
            tell(&p, "do", "active=1".into());
        }
    });
    let p = page.clone();
    on(&window(), "pagehide", move |_: web_sys::Event| {
        if with(&p, |panel| panel.reach) == Some(Reach::Direct)
            && let Some(url) = with(&p, |panel| panel.app.address.url("do"))
        {
            let _ = window().navigator().send_beacon_with_opt_str(&url, Some("close=1"));
        }
    });
    connect(page);
}

fn move_into(id: &str, parent: &str) {
    let _ = find::<Element>(parent).append_child(&find::<Element>(id));
}

fn fold(id: &str, label: &str) {
    let row: Element = find(id);
    let details: HtmlElement = make("details");
    let summary: HtmlElement = make("summary");
    summary.set_text_content(Some(label));
    let _ = details.append_child(&summary);
    let _ = row.parent_element().map(|p| p.insert_before(&details, Some(&row)));
    let _ = details.append_child(&row);
}

fn arrange_pages() {
    for id in
        ["name-row", "size-row", "outline-row", "coat-row", "opacity-row", "name-colours-row", "print-colour"]
    {
        move_into(id, "general-appearance");
    }
    for id in ["pet-switches", "home-row", "bowl-look", "toy-box-row"] {
        move_into(id, "general-home");
    }
    for (id, label) in
        [("home-row", "Bed / home style"), ("bowl-look", "Bowls"), ("toy-box-row", "Toy chest")]
    {
        fold(id, label);
    }
    for id in ["care-block", "toys-row"] {
        move_into(id, "general-care");
    }
    move_into("animals", "pet-list");
    move_into("ask", "behavior-ask");
    for id in ["home-ways", "speed-row", "nap-row"] {
        move_into(id, "behavior-motion");
    }
    for id in ["places", "placing-hint"] {
        move_into(id, "behavior-placement");
    }
    move_into("controls", "behavior-performance");
    move_into("hoard", "unlocks-gacha");
    for id in ["wear-row", "wardrobe-actions", "wardrobe"] {
        move_into(id, "unlocks-wardrobe");
    }
    show("choose", false);
    show("settings-nav", true);
    show("settings-pages", true);
    each("#settings-nav [data-page]", |button| {
        let page = button.get_attribute("data-page").unwrap_or_default();
        on(&button, "click", move |_: web_sys::Event| {
            select_page(&page);
            window().scroll_to_with_x_and_y(0.0, 0.0);
        });
    });
}

fn select_page(page: &str) {
    for id in ["general", "pets", "behavior", "unlocks"] {
        show(&format!("settings-{id}"), id == page);
    }
    each("#settings-nav [data-page]", |button| {
        press(&button, button.get_attribute("data-page").as_deref() == Some(page));
    });
}

fn with<T>(page: &Shared, run: impl FnOnce(&mut Panel) -> T) -> Option<T> {
    page.borrow_mut().panel.as_mut().map(run)
}

fn offer_numbers(page: &Shared, row: &str, key: &'static str, options: &[(&'static str, f32)]) {
    let row: Element = find(row);
    for &(name, value) in options {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-key", key);
        let _ = button.set_attribute("data-value", &value.to_string());
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, key, value.to_string()));
        let _ = row.append_child(&button);
    }
}

fn offer_looks(page: &Shared) {
    let slider: web_sys::HtmlInputElement = find("see-through");
    let page_slide = page.clone();
    on(&slider, "input", move |_: web_sys::Event| {
        let value = find::<web_sys::HtmlInputElement>("see-through").value();
        change(&page_slide, "see_through", value);
    });
    for (id, key) in [
        ("name-ink", "name_ink"),
        ("name-back", "name_back"),
        ("name-edge", "name_edge"),
        ("nameplate-ink", "name_ink"),
        ("nameplate-back", "name_back"),
        ("nameplate-edge", "name_edge"),
    ] {
        let input: web_sys::HtmlInputElement = find(id);
        let page = page.clone();
        on(&input, "input", move |_: web_sys::Event| {
            let value = find::<web_sys::HtmlInputElement>(id).value().trim_start_matches('#').to_string();
            change(&page, key, value);
        });
    }
    for id in ["name-reset", "nameplate-reset"] {
        let reset: HtmlElement = find(id);
        let page_reset = page.clone();
        on(&reset, "click", move |_: web_sys::Event| {
            change_many(
                &page_reset,
                &[("name_ink", "default"), ("name_back", "default"), ("name_edge", "default")],
            );
            refresh(&page_reset);
        });
    }
}

fn offer_pets(page: &Shared) {
    let name: web_sys::HtmlInputElement = find("pet-name");
    let page_name = page.clone();
    on(&name, "input", move |_: web_sys::Event| {
        let value =
            find::<web_sys::HtmlInputElement>("pet-name").value().chars().take(20).collect::<String>();
        change(&page_name, "name", value);
        refresh(&page_name);
    });
    let care: Element = find("care");
    for (label, tool) in [("Hands", "none"), ("Brush", "brush"), ("Treat", "treat")] {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-tool", tool);
        button.set_text_content(Some(label));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "tool", tool.into()));
        let _ = care.append_child(&button);
    }
    let bath: HtmlElement = make("button");
    let _ = bath.set_attribute("type", "button");
    let _ = bath.set_attribute("id", "bath");
    bath.set_text_content(Some("Bath"));
    let page_bath = page.clone();
    on(&bath, "click", move |_: web_sys::Event| ask_for(&page_bath, "bath", "now"));
    let _ = care.append_child(&bath);
    let toys: Element = find("toys");
    for toy in pitterpat_core::yard::Toy::ALL {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-toy", toy.id());
        button.set_text_content(Some(if toy == pitterpat_core::yard::Toy::None {
            "None"
        } else {
            match toy.id() {
                "ball" => "Ball",
                "bell" => "Bell",
                "feather" => "Feather",
                "laser" => "Laser",
                "mouse" => "Mouse",
                other => other,
            }
        }));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "toy", toy.id().into()));
        let _ = toys.append_child(&button);
    }
    let sizes: Element = find("toy-size");
    for (label, value) in [("Small", "0.7"), ("Medium", "1"), ("Large", "1.5")] {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-key", "toy_size");
        let _ = button.set_attribute("data-value", value);
        button.set_text_content(Some(label));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "toy_size", value.into()));
        let _ = sizes.append_child(&button);
    }
    let row: Element = find("pet-switches");
    for (key, label) in [
        ("bell", "Bell sound"),
        ("prints", "Paw prints"),
        ("mood_bubbles", "Mood bubbles"),
        ("toy_box", "Show toy chest"),
        ("show_home", "Show bed / home"),
        ("show_bowls", "Bowls"),
    ] {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("role", "switch");
        let _ = button.set_attribute("data-key", key);
        button.set_text_content(Some(label));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| {
            let on = !with(&page, |p| pet_switch(&p.app, key)).unwrap_or(false);
            change(&page, key, on.to_string());
        });
        let _ = row.append_child(&button);
    }
    let boxes: Element = find("toy-box-styles");
    for (i, name) in pitterpat_core::toybox::NAMES.iter().enumerate() {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-box", &i.to_string());
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "toy_box_style", i.to_string()));
        let _ = boxes.append_child(&button);
    }
    let colour: web_sys::HtmlInputElement = find("toy-box-colour");
    let page_colour = page.clone();
    on(&colour, "input", move |_: web_sys::Event| {
        let value =
            find::<web_sys::HtmlInputElement>("toy-box-colour").value().trim_start_matches('#').to_string();
        change(&page_colour, "toy_box_colour", value);
    });
    let reset: HtmlElement = find("toy-box-reset");
    let page_reset = page.clone();
    on(&reset, "click", move |_: web_sys::Event| {
        change(&page_reset, "toy_box_colour", "default".into());
        refresh(&page_reset);
    });
    let print_ink: web_sys::HtmlInputElement = find("print-ink");
    let page_print = page.clone();
    on(&print_ink, "input", move |_: web_sys::Event| {
        let value =
            find::<web_sys::HtmlInputElement>("print-ink").value().trim_start_matches('#').to_string();
        change(&page_print, "print_ink", value);
    });
    let print_reset: HtmlElement = find("print-reset");
    let page_print_reset = page.clone();
    on(&print_reset, "click", move |_: web_sys::Event| {
        change(&page_print_reset, "print_ink", "default".into());
        refresh(&page_print_reset);
    });
    let random: HtmlElement = find("random-outfit");
    let page_random = page.clone();
    on(&random, "click", move |_: web_sys::Event| {
        let seed = (js_sys::Math::random() * (f64::from(u32::MAX) + 1.0)) as u32;
        let outfit = random_unlocked(&page_random, seed);
        change(&page_random, "outfit", outfit.code());
        refresh(&page_random);
    });
    let clear: HtmlElement = find("remove-all");
    let page_clear = page.clone();
    on(&clear, "click", move |_: web_sys::Event| {
        with(&page_clear, |p| {
            if p.outfit != Outfit::NONE {
                p.last_random_outfit = p.outfit;
            }
            p.outfit = Outfit::NONE;
            p.look.accessory = pitterpat_core::wear::Accessory::None;
        });
        change(&page_clear, "outfit", Outfit::NONE.code());
        let look = with(&page_clear, |p| p.look.code()).unwrap_or_default();
        change(&page_clear, "look", look);
        refresh(&page_clear);
    });
    let homes: Element = find("homes");
    for (i, name) in pitterpat_core::wardrobe::HOMES.iter().enumerate() {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-home", &i.to_string());
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "home_style", i.to_string()));
        let _ = homes.append_child(&button);
    }
    let bowls: Element = find("bowl-skins");
    for (i, name) in pitterpat_core::bowls::BOWLS.iter().enumerate() {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-bowl", &i.to_string());
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "bowl_skin", i.to_string()));
        let _ = bowls.append_child(&button);
    }
    let bowl_colour: web_sys::HtmlInputElement = find("bowl-colour");
    let page_bowl = page.clone();
    on(&bowl_colour, "input", move |_: web_sys::Event| {
        let value =
            find::<web_sys::HtmlInputElement>("bowl-colour").value().trim_start_matches('#').to_string();
        change(&page_bowl, "bowl_colour", value);
    });
    let bowl_reset: HtmlElement = find("bowl-reset");
    let page_bowl_reset = page.clone();
    on(&bowl_reset, "click", move |_: web_sys::Event| {
        change(&page_bowl_reset, "bowl_colour", "default".into());
        refresh(&page_bowl_reset);
    });
    let ways: Element = find("home-ways");
    for (label, roam, hint) in [
        (
            "Follow the cursor",
            "follow",
            "Trots after your mouse everywhere, then sits, grooms and naps when you stop.",
        ),
        (
            "Stay home",
            "stay",
            "Hangs around its bed and bowls. Click anywhere and it runs over to watch your mouse for 30 seconds.",
        ),
        (
            "Focus",
            "focus",
            "Stays in its home area and ignores clicks, so it won't chase your mouse while you game or work. It still reacts when you pet it.",
        ),
    ] {
        let block: HtmlElement = make("div");
        let _ = block.set_attribute("class", "home-way");
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-roam", roam);
        button.set_text_content(Some(label));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, "roam", roam.into()));
        let note: HtmlElement = make("p");
        let _ = note.set_attribute("class", "small");
        note.set_text_content(Some(hint));
        let _ = block.append_child(&button);
        let _ = block.append_child(&note);
        let _ = ways.append_child(&block);
    }
    let play: HtmlElement = make("button");
    let _ = play.set_attribute("type", "button");
    let _ = play.set_attribute("role", "switch");
    let _ = play.set_attribute("data-key", "playtime");
    play.set_text_content(Some("Playtime"));
    let page_play = page.clone();
    on(&play, "click", move |_: web_sys::Event| {
        let on = !with(&page_play, |p| pet_switch(&p.app, "playtime")).unwrap_or(true);
        change(&page_play, "playtime", on.to_string());
    });
    let _ = ways.append_child(&play);
    let play_hint: HtmlElement = make("p");
    let _ = play_hint.set_attribute("class", "small");
    play_hint.set_text_content(Some("When your mouse is still, your pet plays with any toys that are out."));
    let _ = ways.append_child(&play_hint);
    for (row, label, placing, visible) in [
        ("home-placement", "Place home", "1", "show_home"),
        ("places", "Place bed", "1", "show_home"),
        ("places", "Place food bowl", "2", "show_bowls"),
        ("places", "Place water bowl", "3", "show_bowls"),
        ("places", "Place toy box", "4", "toy_box"),
    ] {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-placing", placing);
        button.set_text_content(Some(label));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| {
            let active = with(&page, |p| p.app.get("placing") == placing).unwrap_or(false);
            if active {
                change(&page, "placing", "0".into());
            } else {
                change_many(&page, &[(visible, "true"), ("placing", placing)]);
            }
        });
        let _ = find::<Element>(row).append_child(&button);
    }
}

fn offer_wardrobe(page: &Shared) {
    for slot in Slot::ALL {
        let row: Element = find(slot.id());
        let mut choices = vec![0];
        choices.extend(1..=slot.most());
        for design in choices {
            let button: HtmlElement = make("button");
            let _ = button.set_attribute("type", "button");
            let _ = button.set_attribute("data-slot", slot.id());
            let _ = button.set_attribute("data-design", &design.to_string());
            let name = if design == 0 { "None" } else { Outfit::names(slot)[(design - 1) as usize] };
            if slot == Slot::Border {
                use pitterpat_core::yard::{self, Layer, Plate};
                let canvas: web_sys::HtmlCanvasElement = make("canvas");
                let _ = canvas.set_attribute("aria-hidden", "true");
                let mut layer = Layer::new(112, 64);
                yard::plate(
                    &mut layer,
                    pitterpat_core::glam::vec2(56.0, 32.0),
                    2.0,
                    Plate { name: "Pet", design: 0, border: design, ink: 0, back: 0, edge: 0 },
                );
                paint_canvas(&canvas, &layer);
                let _ = button.append_child(&canvas);
                let label: HtmlElement = make("span");
                label.set_text_content(Some(name));
                let _ = button.append_child(&label);
            } else {
                button.set_text_content(Some(name));
            }
            if design > 0 {
                let item =
                    Item { slot: if slot == Slot::CharmRight { Slot::CharmLeft } else { slot }, design };
                let _ = button.set_attribute("data-rarity", item.rarity().id());
            }
            let page = page.clone();
            on(&button, "click", move |_: web_sys::Event| {
                if design > 0 && locked(&page, slot, design) {
                    return;
                }
                let mut outfit = with(&page, |p| p.outfit).unwrap_or(Outfit::NONE);
                outfit.set(slot, design);
                with(&page, |p| p.outfit = outfit);
                change(&page, "outfit", outfit.code());
                refresh(&page);
            });
            let _ = row.append_child(&button);
        }
    }
}

fn offer_toys(page: &Shared) {
    let row: Element = find("toy-cards");
    for kind in 1..=pitterpat_core::toys::COUNT as u8 {
        let card: HtmlElement = make("button");
        let _ = card.set_attribute("type", "button");
        let _ = card.set_attribute("data-toy", &kind.to_string());
        let _ = card.set_attribute("data-rarity", pitterpat_core::toys::rarity(kind).id());
        card.set_text_content(Some(pitterpat_core::toys::NAMES[(kind - 1) as usize]));
        let page = page.clone();
        on(&card, "click", move |_: web_sys::Event| {
            let owned = with(&page, |p| {
                !p.app.is_on("gacha")
                    || p.app.get("toys").parse::<u16>().unwrap_or(1) & (1 << (kind - 1)) != 0
                    || kind == 1
            })
            .unwrap_or(kind == 1);
            if !owned {
                return;
            }
            let mut mask = with(&page, |p| p.app.get("toys_out").parse::<u16>().unwrap_or(1)).unwrap_or(1);
            mask ^= 1 << (kind - 1);
            change(&page, "toys_out", mask.to_string());
        });
        let _ = row.append_child(&card);
    }
}

fn offer_hoard(page: &Shared) {
    let _ = find::<Element>("hoard").remove_attribute("hidden");
    let row: Element = find("gacha-switch");
    let button: HtmlElement = make("button");
    let _ = button.set_attribute("type", "button");
    let _ = button.set_attribute("role", "switch");
    let _ = button.set_attribute("data-key", "gacha");
    button.set_text_content(Some("Idle coins"));
    let page_switch = page.clone();
    on(&button, "click", move |_: web_sys::Event| {
        let on = !with(&page_switch, |p| p.app.is_on("gacha")).unwrap_or(true);
        change(&page_switch, "gacha", on.to_string());
    });
    let _ = row.append_child(&button);
    let starters: Element = find("starters");
    for item in gacha::catalog().into_iter().filter(|item| gacha::starter_ok(*item)) {
        let pick: HtmlElement = make("button");
        let _ = pick.set_attribute("type", "button");
        let _ = pick.set_attribute("data-starter", &item.code());
        let _ = pick.set_attribute("data-rarity", item.rarity().id());
        pick.set_text_content(Some(item.name()));
        let page_pick = page.clone();
        on(&pick, "click", move |_: web_sys::Event| {
            if with(&page_pick, |p| {
                !p.app.get("starter").is_empty()
                    || p.app.get("owned").split(',').any(|code| code == item.code())
            })
            .unwrap_or(false)
            {
                return;
            }
            change(&page_pick, "starter", item.code());
        });
        let _ = starters.append_child(&pick);
    }
    let buy: HtmlElement = find("buy-chest");
    let page_buy = page.clone();
    on(&buy, "click", move |_: web_sys::Event| {
        ask_for(&page_buy, "pull", "now");
    });
}

fn locked(page: &Shared, slot: Slot, design: u8) -> bool {
    with(page, |p| {
        if !p.app.is_on("gacha") {
            return false;
        }
        let owned = p.app.get("owned");
        !owned.split(',').any(|code| code == format!("{}.{}", slot.item_id(), design))
    })
    .unwrap_or(false)
}

fn random_unlocked(page: &Shared, seed: u32) -> Outfit {
    with(page, |p| {
        let locked = p.app.is_on("gacha");
        let mut hoard = gacha::Hoard::default();
        if locked {
            for item in gacha::Hoard::parse_owned(p.app.get("owned")) {
                hoard.grant("pet", item);
            }
        }
        let previous = if p.outfit == Outfit::NONE { p.last_random_outfit } else { p.outfit };
        let outfit = gacha::random_outfit_after(&hoard, locked, "pet", seed, previous);
        p.outfit = outfit;
        p.last_random_outfit = outfit;
        outfit
    })
    .unwrap_or_else(|| Outfit::random(seed))
}

fn offer_switches(page: &Shared) {
    let row: Element = find("switches");
    for (key, name) in SWITCHES {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("role", "switch");
        let _ = button.set_attribute("data-key", key);
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| {
            let on = !with(&page, |p| p.app.is_on(key)).unwrap_or_default();
            if key == "starts" {
                with(&page, |p| p.app.hear(&format!("{key}={on}")));
                ask_for(&page, key, &on.to_string());
            } else {
                change(&page, key, on.to_string());
            }
        });
        let _ = row.append_child(&button);
    }
}

fn each(selector: &str, mut run: impl FnMut(Element)) {
    let found = document().query_selector_all(selector).ok();
    let count = found.as_ref().map_or(0, |f| f.length());
    let elements = (0..count).filter_map(|i| found.as_ref()?.item(i)?.dyn_into::<Element>().ok());
    elements.for_each(&mut run);
}

fn show(id: &str, on: bool) {
    let _ = find::<Element>(id).toggle_attribute_with_force("hidden", !on);
}

fn say(id: &str, text: &str) {
    let place: Element = find(id);
    if place.text_content().as_deref() != Some(text) {
        place.set_text_content(Some(text));
    }
}

fn pet_switch(app: &App, key: &str) -> bool {
    if app.knows(key) { app.is_on(key) } else { matches!(key, "bell" | "prints" | "playtime") }
}

fn preview(panel: &mut Panel) {
    use pitterpat_core::glam::vec2;
    use pitterpat_core::yard::{self, Layer, Plate};

    let app = &panel.app;
    let fields = [
        "name",
        "name_ink",
        "name_back",
        "name_edge",
        "see_through",
        "show_home",
        "home_style",
        "show_bowls",
        "bowl_skin",
        "bowl_colour",
        "toy_box",
        "toy_box_style",
        "toy_box_colour",
        "prints",
        "mood_bubbles",
        "print_ink",
    ];
    let signature =
        format!("{:?}|{}|{}", fields.map(|key| app.get(key)), panel.look.code(), panel.outfit.code());
    if panel.preview_signature == signature {
        return;
    }
    panel.preview_signature = signature;
    let colour = |key| u32::from_str_radix(app.get(key).trim_start_matches('#'), 16).unwrap_or(0);
    let style = |key| app.get(key).parse::<u8>().unwrap_or(0);
    let alpha = 1.0 - app.get("see_through").parse::<f32>().unwrap_or(0.0).clamp(0.0, 80.0) / 100.0;
    let size = panel.look.size;
    let _ = size;
    let _ = find::<HtmlElement>("preview-pet").style().set_property("opacity", &alpha.to_string());
    let _ = find::<HtmlElement>("preview-home").style().set_property("opacity", &alpha.to_string());
    say("preview-label", &format!("{} · {} px", panel.look.species.habits().name, size));

    let mut name = Layer::new(300, 80);
    yard::plate(
        &mut name,
        vec2(150.0, 40.0),
        2.0,
        Plate {
            name: app.get("name"),
            design: 0,
            border: panel.outfit.border,
            ink: yard::name_colour(app.get("name_ink")),
            back: yard::name_colour(app.get("name_back")),
            edge: yard::name_colour(app.get("name_edge")),
        },
    );
    let name = crop(&name);
    paint_preview("preview-name", &name);
    let _ = find::<HtmlElement>("preview-name")
        .style()
        .set_property("width", &format!("{}%", name.width as f32 / 3.0));

    let mut prints = Layer::new(120, 64);
    if pet_switch(app, "prints")
        && let Some(kind) = panel.look.species.tracks()
    {
        for at in [vec2(72.0, 20.0), vec2(46.0, 42.0)] {
            yard::track_in(&mut prints, at, 1.4, 1.0, kind, colour("print_ink"));
        }
    }
    let prints = crop(&prints);
    paint_preview("preview-prints", &prints);
    let _ = find::<HtmlElement>("preview-prints")
        .style()
        .set_property("width", &format!("{}%", prints.width as f32 / 3.0));

    let mut home = Layer::new(300, 200);
    let home_style = style("home_style");
    let home_scale = if home_style == 7 { 0.46 } else { 0.78 };
    let mut slots = Vec::new();
    if pet_switch(app, "show_home") {
        slots.push(pitterpat_core::homes::half_wide(home_scale) * 2.0);
    }
    if pet_switch(app, "show_bowls") {
        slots.extend([36.0, 36.0]);
    }
    if pet_switch(app, "toy_box") {
        slots.push(52.0);
    }
    let gap = ((300.0 - slots.iter().sum::<f32>()) / (slots.len() as f32 + 1.0)).max(6.0);
    let mut x = gap;
    let mut next = slots.into_iter();
    if pet_switch(app, "show_home") {
        let wide = next.next().unwrap_or(0.0);
        yard::home(&mut home, vec2(x + wide * 0.5, 168.0), home_scale, home_style);
        x += wide + gap;
    }
    if pet_switch(app, "show_bowls") {
        for water in [false, true] {
            let wide = next.next().unwrap_or(36.0);
            yard::bowl_look(
                &mut home,
                vec2(x + wide * 0.5, 162.0),
                1.0,
                1.0,
                water,
                style("bowl_skin"),
                colour("bowl_colour"),
            );
            x += wide + gap;
        }
    }
    if pet_switch(app, "toy_box") {
        let wide = next.next().unwrap_or(52.0);
        pitterpat_core::toybox::paint(
            &mut home,
            vec2(x + wide * 0.5, 168.0),
            0.8,
            style("toy_box_style"),
            colour("toy_box_colour"),
        );
    }
    paint_preview("preview-home", &home);
}

fn crop(layer: &pitterpat_core::yard::Layer) -> pitterpat_core::yard::Layer {
    let mut x0 = layer.width;
    let mut y0 = layer.height;
    let mut x1 = 0;
    let mut y1 = 0;
    for (i, pixel) in layer.pixels.iter().enumerate() {
        if pixel >> 24 > 20 {
            let (x, y) = (i % layer.width, i / layer.width);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + 1);
            y1 = y1.max(y + 1);
        }
    }
    if x0 >= x1 || y0 >= y1 {
        return pitterpat_core::yard::Layer::new(1, 1);
    }
    let mut cut = pitterpat_core::yard::Layer::new(x1 - x0, y1 - y0);
    for y in y0..y1 {
        let from = y * layer.width + x0;
        let to = (y - y0) * cut.width;
        cut.pixels[to..to + cut.width].copy_from_slice(&layer.pixels[from..from + cut.width]);
    }
    cut
}

fn paint_preview(id: &str, layer: &pitterpat_core::yard::Layer) {
    let canvas: web_sys::HtmlCanvasElement = find(id);
    paint_canvas(&canvas, layer);
}

fn paint_canvas(canvas: &web_sys::HtmlCanvasElement, layer: &pitterpat_core::yard::Layer) {
    let Some(context) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
    else {
        return;
    };
    let bytes: Vec<[u8; 4]> = layer.pixels.iter().map(|p| crate::hand::straight(*p)).collect();
    if let Ok(image) = web_sys::ImageData::new_with_u8_clamped_array(
        wasm_bindgen::Clamped(bytes.as_flattened()),
        layer.width as u32,
    ) {
        canvas.set_width(layer.width as u32);
        canvas.set_height(layer.height as u32);
        let _ = context.put_image_data(&image, 0.0, 0.0);
    }
}

fn draw(page: &Shared) {
    let mut page = page.borrow_mut();
    let Some(p) = page.panel.as_mut() else {
        return;
    };
    p.keep();
    let lost = p.reach == Reach::Lost;
    say("reach", status(p.reach));
    show("retry-again", p.reach == Reach::OneWay);
    show("closed", lost);
    show("news", false);
    say("news-text", &news(&p.app, p.refused, Version::running()));
    show("step", false);
    if let Some(body) = document().body() {
        let _ = body.class_list().toggle_with_force("lost", lost);
    }
    each("body > *", |part| {
        let id = part.id();
        if id != "closed" && id != "pet" {
            let _ = part.toggle_attribute_with_force("inert", lost);
        }
    });
    each(".settings-page", |part| {
        let _ = part.toggle_attribute_with_force("inert", lost);
    });
    each("#settings-pages [data-value]", |b| {
        let (key, value) = (b.get_attribute("data-key"), b.get_attribute("data-value"));
        press(&b, value.as_deref() == Some(p.app.get(&key.unwrap_or_default())));
    });
    each("#care [data-tool]", |b| {
        let tool = p.app.get("tool");
        let wanted = if tool.is_empty() { "none" } else { tool };
        press(&b, b.get_attribute("data-tool").as_deref() == Some(wanted));
    });
    each("#toys [data-toy]", |b| {
        press(&b, b.get_attribute("data-toy").as_deref() == Some(p.app.get("toy")));
    });
    each("#homes [data-home]", |b| {
        press(&b, b.get_attribute("data-home").as_deref() == Some(p.app.get("home_style")));
    });
    each("#bowl-skins [data-bowl]", |b| {
        let skin = p.app.get("bowl_skin");
        let wanted = if skin.is_empty() { "0" } else { skin };
        press(&b, b.get_attribute("data-bowl").as_deref() == Some(wanted));
    });
    each("#toy-box-styles [data-box]", |b| {
        let style = p.app.get("toy_box_style");
        let wanted = if style.is_empty() { "0" } else { style };
        press(&b, b.get_attribute("data-box").as_deref() == Some(wanted));
    });
    each("#home-ways [data-roam]", |b| {
        let roam = p.app.get("roam");
        let wanted = match roam {
            "true" | "follow" | "" => "follow",
            "false" | "stay" => "stay",
            "focus" | "gaming" => "focus",
            other => other,
        };
        press(&b, b.get_attribute("data-roam").as_deref() == Some(wanted));
    });
    each("#home-ways [data-key=playtime]", |b| {
        let on = pet_switch(&p.app, "playtime");
        let _ = b.set_attribute("aria-checked", if on { "true" } else { "false" });
    });
    each("[data-placing]", |b| {
        press(&b, b.get_attribute("data-placing").as_deref() == Some(p.app.get("placing")));
    });
    show("placing-hint", matches!(p.app.get("placing"), "1" | "2" | "3" | "4"));
    show("home-placement-hint", p.app.get("placing") == "1");
    each("#pet-switches [role=switch]", |b| {
        let key = b.get_attribute("data-key").unwrap_or_default();
        let on = pet_switch(&p.app, &key);
        let _ = b.set_attribute("aria-checked", if on { "true" } else { "false" });
    });
    let slider: web_sys::HtmlInputElement = find("see-through");
    if document().active_element().as_ref() != Some(slider.unchecked_ref()) {
        let wanted = p.app.get("see_through");
        if !wanted.is_empty() && slider.value() != wanted {
            slider.set_value(wanted);
        }
    }
    say(
        "see-through-value",
        &format!("{}%", p.app.get("see_through").parse::<f32>().unwrap_or(0.0).round() as i32),
    );
    let [ink, fill, edge] = pitterpat_core::yard::name_palette(p.outfit.border);
    for (id, key, fallback) in [
        ("name-ink", "name_ink", format!("#{ink:06x}")),
        ("name-back", "name_back", format!("#{fill:06x}")),
        ("name-edge", "name_edge", format!("#{edge:06x}")),
        ("nameplate-ink", "name_ink", format!("#{ink:06x}")),
        ("nameplate-back", "name_back", format!("#{fill:06x}")),
        ("nameplate-edge", "name_edge", format!("#{edge:06x}")),
        ("print-ink", "print_ink", "#c49a88".to_string()),
    ] {
        let input: web_sys::HtmlInputElement = find(id);
        if document().active_element().as_ref() != Some(input.unchecked_ref()) {
            let wanted = p.app.get(key);
            let value = if wanted.is_empty() || wanted == "default" {
                fallback.to_string()
            } else if wanted.starts_with('#') {
                wanted.to_ascii_lowercase()
            } else {
                format!("#{}", wanted.to_ascii_lowercase())
            };
            if input.value() != value {
                input.set_value(&value);
            }
        }
    }
    let bowl_colour: web_sys::HtmlInputElement = find("bowl-colour");
    if document().active_element().as_ref() != Some(bowl_colour.unchecked_ref()) {
        let wanted = p.app.get("bowl_colour");
        let value = if wanted.is_empty() || wanted == "default" {
            "#f4e6d8".to_string()
        } else if wanted.starts_with('#') {
            wanted.to_ascii_lowercase()
        } else {
            format!("#{}", wanted.to_ascii_lowercase())
        };
        if bowl_colour.value() != value {
            bowl_colour.set_value(&value);
        }
    }
    let box_colour: web_sys::HtmlInputElement = find("toy-box-colour");
    if document().active_element().as_ref() != Some(box_colour.unchecked_ref()) {
        let wanted = p.app.get("toy_box_colour");
        let style = p.app.get("toy_box_style").parse::<u8>().unwrap_or(0);
        let fallback = format!("#{:06x}", pitterpat_core::toybox::default_colour(style));
        let value = if wanted.is_empty() || wanted == "default" {
            fallback
        } else if wanted.starts_with('#') {
            wanted.to_ascii_lowercase()
        } else {
            format!("#{}", wanted.to_ascii_lowercase())
        };
        if box_colour.value() != value {
            box_colour.set_value(&value);
        }
    }
    let name: web_sys::HtmlInputElement = find("pet-name");
    if document().active_element().as_ref() != Some(name.unchecked_ref()) {
        let wanted = p.app.get("name");
        if name.value() != wanted {
            name.set_value(wanted);
        }
    }
    each("#controls [role=switch]", |b| {
        let key = b.get_attribute("data-key").unwrap_or_default();
        let _ = b.set_attribute("aria-checked", if p.app.is_on(&key) { "true" } else { "false" });
        let _ = b.toggle_attribute_with_force("hidden", !p.app.knows(&key));
    });
    each("#wardrobe [data-slot]", |b| {
        let slot = Slot::ALL.into_iter().find(|s| Some(s.id()) == b.get_attribute("data-slot").as_deref());
        let design = b.get_attribute("data-design").and_then(|d| d.parse().ok()).unwrap_or(0);
        if let Some(slot) = slot {
            press(&b, p.outfit.get(slot) == design);
            let locked = design > 0
                && p.app.is_on("gacha")
                && !p
                    .app
                    .get("owned")
                    .split(',')
                    .any(|code| code == format!("{}.{}", slot.item_id(), design));
            let _ = b.toggle_attribute_with_force("disabled", locked);
            if locked {
                b.set_attribute("title", "Locked").ok();
            } else {
                b.remove_attribute("title").ok();
            }
        }
    });
    each("#toy-cards [data-toy]", |b| {
        let kind = b.get_attribute("data-toy").and_then(|text| text.parse::<u8>().ok()).unwrap_or(0);
        let owned = !p.app.is_on("gacha")
            || kind == 1
            || p.app.get("toys").parse::<u16>().unwrap_or(1) & (1 << kind.saturating_sub(1)) != 0;
        let out = p.app.get("toys_out").parse::<u16>().unwrap_or(1) & (1 << kind.saturating_sub(1)) != 0;
        press(&b, owned && out);
        let _ = b.toggle_attribute_with_force("disabled", !owned);
        if owned {
            b.remove_attribute("title").ok();
        } else {
            b.set_attribute("title", "Locked").ok();
        }
    });
    each("#gacha-switch [role=switch]", |b| {
        let _ = b.set_attribute("aria-checked", if p.app.is_on("gacha") { "true" } else { "false" });
    });
    let coins = p.app.get("coins");
    let balance = if coins.is_empty() { "0 coins".into() } else { format!("{coins} coins") };
    say("coin-balance", &balance);
    show("coin-balance", p.app.is_on("gacha"));
    let complete = p.app.is_on("complete");
    say(
        "collection",
        if !p.app.is_on("gacha") {
            "Idle coins are off, so every item is unlocked."
        } else if complete {
            "Collection complete"
        } else if p.app.get("starter").is_empty() {
            "Choose one free gift this pet does not already own."
        } else {
            ""
        },
    );
    let need_starter = p.app.is_on("gacha") && p.app.get("starter").is_empty();
    show("starters", need_starter);
    show("starter-help", need_starter);
    show("chest-card", p.app.is_on("gacha"));
    let coins = p.app.get("coins").parse::<u32>().unwrap_or(0);
    let ready = p.app.is_on("pull") || coins >= gacha::PULL_COST;
    say(
        "chest-ready",
        if ready && !p.app.is_on("show_home") {
            "Ready to open from this page"
        } else if ready {
            "Ready to open"
        } else {
            "Need 50 coins"
        },
    );
    let buy: HtmlElement = find("buy-chest");
    let _ = buy.toggle_attribute_with_force("disabled", !ready);
    each("#starters [data-starter]", |b| {
        let code = b.get_attribute("data-starter").unwrap_or_default();
        let chosen = code == p.app.get("starter");
        let owned = p.app.get("owned").split(',').any(|owned| owned == code);
        press(&b, chosen);
        let _ = b.toggle_attribute_with_force("hidden", owned && !chosen);
        let _ =
            b.toggle_attribute_with_force("disabled", owned || (!p.app.get("starter").is_empty() && !chosen));
    });
    let hunger = p.app.get("hunger").parse::<f32>().unwrap_or(0.0) * 100.0;
    let thirst = p.app.get("thirst").parse::<f32>().unwrap_or(0.0) * 100.0;
    let energy = p.app.get("energy").parse::<f32>().unwrap_or(0.0) * 100.0;
    say("needs", &format!("Hunger {hunger:.0}%  thirst {thirst:.0}%  energy {energy:.0}%"));
    preview(p);
}

fn change(page: &Shared, key: &str, value: String) {
    change_many(page, &[(key, &value)]);
}

fn change_many(page: &Shared, changes: &[(&str, &str)]) {
    with(page, |p| {
        for &(key, value) in changes {
            p.app.hear(&format!("{key}={value}"));
            p.changed.put(key, value);
        }
        p.turn += 1;
        p.refused = false;
    });
    if let Some(outfit) = with(page, |p| p.outfit) {
        page.borrow_mut().outfit = outfit;
    }
    draw(page);
    let all = with(page, |p| p.changed.render()).unwrap_or_default();
    tell(page, "set", all);
}

fn ask_for(page: &Shared, key: &str, value: &str) {
    draw(page);
    tell(page, "do", format!("{key}={value}"));
}

pub fn perform(page: &Shared, name: &str) {
    if page.borrow().panel.is_some() {
        ask_for(page, "perform", name);
    }
}

pub fn dress(page: &Shared) {
    let (look, cursor) = (page.borrow().look, page.borrow().cursor);
    let Some((old_look, old_cursor, cursors)) =
        with(page, |p| (p.look, p.cursor, p.app.is_on("cursors") && p.app.knows("cursor")))
    else {
        return;
    };
    with(page, |p| (p.look, p.cursor) = (look, cursor));
    if look != old_look {
        change(page, "look", look.code());
    }
    let _ = (cursor, old_cursor, cursors);
}

fn tell(page: &Shared, what: &'static str, text: String) {
    let Some((reach, url, quiet_for)) = with(page, |p| {
        let now = js_sys::Date::now();
        let quiet_for = now - std::mem::replace(&mut p.last_told, now);
        (p.reach, p.app.address.url(what), quiet_for)
    }) else {
        return;
    };
    match reach {
        Reach::Direct => {
            let page = page.clone();
            let turn = with(&page, |p| p.turn);
            spawn_local(async move {
                match talk(&url, Some(&text)).await {
                    Some(state) if what == "set" && with(&page, |p| p.turn) == turn => {
                        adopt(&page, &state);
                    }
                    Some(_) if what == "do" => watch(&page, SETTLE),
                    Some(_) => {}
                    None => lose(&page),
                }
            });
        }
        Reach::OneWay if quiet_for > IDLE => lose(page),
        Reach::Trying | Reach::OneWay => {
            let _ = window().location().assign(&format!("{url}?{text}"));
        }
        Reach::Lost => {}
    }
}

fn lose(page: &Shared) {
    with(page, |p| p.reach = Reach::Lost);
    rest_preview();
    draw(page);
}

fn rest_preview() {
    for id in ["big", "preview-name", "preview-prints", "preview-home"] {
        let canvas: web_sys::HtmlCanvasElement = find(id);
        canvas.set_width(1);
        canvas.set_height(1);
    }
}

fn adopt(page: &Shared, state: &str) {
    let worn = with(page, |p| {
        let changed = p.changed.take();
        p.app.hear(state);
        p.refused |= changed.get("look").is_some_and(|look| look != p.app.get("look"));
        p.look = Look::parse(p.app.get("look")).unwrap_or(p.look);
        p.cursor = if p.app.is_on("cursors") { cursor_of(&p.app) } else { p.cursor };
        p.outfit = Outfit::parse(p.app.get("outfit"));
        p.wears()
    });
    let Some((look, cursor, outfit)) = worn else {
        return;
    };
    let differs = (page.borrow().look, page.borrow().cursor, page.borrow().outfit) != (look, cursor, outfit);
    if differs {
        {
            let mut page = page.borrow_mut();
            page.look = look;
            page.cursor = cursor;
            page.outfit = outfit;
        }
        refresh(page);
    }
    draw(page);
}

fn connect(page: &Shared) {
    let Some(url) = with(page, |p| {
        p.reach = Reach::Trying;
        p.app.address.url("state")
    }) else {
        return;
    };
    draw(page);
    let page = page.clone();
    spawn_local(async move {
        let state = talk(&url, None).await;
        let was_direct = storage().and_then(|s| s.get_item(KEPT_DIRECT).ok()?).is_some_and(|v| !v.is_empty());
        with(&page, |p| {
            p.reach = match (&state, was_direct) {
                (Some(_), _) => Reach::Direct,
                (None, true) => Reach::Lost,
                (None, false) => Reach::OneWay,
            }
        });
        let Some(state) = state else {
            return draw(&page);
        };
        keep(KEPT_DIRECT, "yes");
        let waiting = with(&page, |p| p.changed.render());
        match waiting.filter(|w| !w.is_empty()) {
            Some(changes) => tell(&page, "set", changes),
            None => adopt(&page, &state),
        }
        watch(&page, SETTLE);
        draw(&page);
    });
}

fn watch(page: &Shared, first: i32) {
    if with(page, |p| std::mem::replace(&mut p.watching, true)) != Some(false) {
        return;
    }
    let page = page.clone();
    spawn_local(async move {
        let until = js_sys::Date::now() + LONGEST_UPDATE;
        let mut wait = first;
        loop {
            sleep(wait).await;
            wait = SETTLE;
            let Some((url, turn)) = with(&page, |p| (p.app.address.url("state"), p.turn)) else {
                return;
            };
            let state = talk(&url, None).await;
            let late = js_sys::Date::now() > until;
            match state {
                Some(state) => {
                    if with(&page, |p| p.turn) == Some(turn) {
                        adopt(&page, &state);
                    }
                    let direct = with(&page, |p| p.reach) == Some(Reach::Direct);
                    if !direct && (late || !with(&page, |p| p.app.is_busy()).unwrap_or_default()) {
                        break;
                    }
                    if direct && late && !with(&page, |p| p.app.is_busy()).unwrap_or_default() {
                        wait = SETTLE;
                    }
                }
                None => {
                    with(&page, |p| p.reach = Reach::Lost);
                    break;
                }
            }
            draw(&page);
        }
        with(&page, |p| p.watching = false);
        draw(&page);
    });
}

async fn sleep(milliseconds: i32) {
    let wake = js_sys::Promise::new(&mut |done, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, milliseconds);
    });
    let _ = JsFuture::from(wake).await;
}

async fn talk(url: &str, change: Option<&str>) -> Option<String> {
    let how = RequestInit::new();
    how.set_cache(RequestCache::NoStore);
    how.set_credentials(RequestCredentials::Omit);
    if let Some(text) = change {
        how.set_method("POST");
        how.set_body(&text.into());
    }
    let reply = JsFuture::from(window().fetch_with_str_and_init(url, &how)).await.ok()?;
    let reply: web_sys::Response = reply.dyn_into().ok()?;
    let text = JsFuture::from(reply.text().ok()?).await.ok()?;
    text.as_string().filter(|_| reply.ok())
}
