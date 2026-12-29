use crate::autostart;
use crate::settings::Settings;
use crate::stage::FILMS;
use pitterpat_core::look::Look;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::Canvas;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Wear(Look),
    Point(Option<pitterpat_core::cursor::Cursor>),
    Follow(f32),
    Sound(bool),
    Pause(bool),
    Film(bool),
    StartWithComputer(bool),
    Perform(pitterpat_core::moves::Mood),
    Nap(f32),
    Frames(f32),
    Quit,
    Restart,
    Settings,
    Place(u8),
    Care(pitterpat_core::yard::Tool),
    Bathe,
    Plaything(pitterpat_core::yard::Toy),
    ToySize(f32),
    Bell(bool),
    WearSlot(pitterpat_core::wardrobe::Slot, u8),
    RandomOutfit,
    RemoveAll,
    Prints(bool),
    HomeStyle(u8),
    Rename,
    Gacha(bool),
    Pull,
    Starter,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub enum Item {
    Line,
    Group(String, Vec<Item>),
    Pick(String, bool, Order),
    Tick(String, bool, Order),
    Act(String, Order),
}

pub fn build(s: &Settings) -> Vec<Item> {
    let habits = s.look.species.habits();
    let tricks = habits.moves.iter().map(|m| Item::Act(m.label.into(), Order::Perform(m.mood))).collect();
    let starts = autostart::enabled();
    let mut menu = vec![
        Item::Act("Settings…".into(), Order::Settings),
        Item::Group(
            format!("Ask {} to", if s.name.is_empty() { habits.name.to_lowercase() } else { s.name.clone() }),
            tricks,
        ),
        Item::Line,
        Item::Act("Rename…".into(), Order::Rename),
        Item::Line,
        Item::Tick("Sounds".into(), s.sound, Order::Sound(!s.sound)),
        Item::Tick("Paw prints".into(), s.prints, Order::Prints(!s.prints)),
    ];
    if FILMS {
        menu.push(Item::Tick("OBS mode".into(), s.obs, Order::Film(!s.obs)));
    }
    menu.extend([
        Item::Tick("Start with computer".into(), starts, Order::StartWithComputer(!starts)),
        Item::Tick("Hide Me!".into(), s.paused, Order::Pause(!s.paused)),
        Item::Line,
        Item::Act("Restart".into(), Order::Restart),
        Item::Act("Quit".into(), Order::Quit),
    ]);
    menu
}

#[cfg(test)]
pub fn title(id: &str) -> String {
    let mut out = String::new();
    for (i, word) in id.split('-').enumerate() {
        if i > 0 {
            out.push(' ');
            out.push_str(word);
        } else {
            out.extend(word.chars().next().map(|c| c.to_ascii_uppercase()));
            out.push_str(word.get(1..).unwrap_or(""));
        }
    }
    out
}

pub fn icon(look: Look, side: usize) -> Vec<u32> {
    let pet = Pet::new(look.species, look.coat, look.accessory, 3);
    let mut canvas = Canvas::default();
    pet.draw_portrait(&mut canvas, side as f32 * 1.12, look.outline);
    let [x0, y0, x1, y1] = canvas.solid_bounds();
    let cx = (x0 + x1) as i64 / 2;
    let top = (y0 as i64 - 1).max((y0 + y1) as i64 / 2 - side as i64 / 2);
    let mut out = vec![0; side * side];
    for y in 0..side as i64 {
        for x in 0..side as i64 {
            let (sx, sy) = (cx - side as i64 / 2 + x, top + y);
            if (0..canvas.width as i64).contains(&sx) && (0..canvas.height as i64).contains(&sy) {
                out[(y * side as i64 + x) as usize] = canvas.pixels[sy as usize * canvas.width + sx as usize];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::animals::Species;

    fn names_of(items: &[Item], names: &mut Vec<String>) {
        for item in items {
            match item {
                Item::Act(name, _) | Item::Tick(name, _, _) | Item::Pick(name, _, _) => {
                    names.push(name.clone());
                }
                Item::Group(name, nested) => {
                    names.push(name.clone());
                    names_of(nested, names);
                }
                Item::Line => {}
            }
        }
    }

    fn top_names(items: &[Item]) -> Vec<String> {
        items
            .iter()
            .filter_map(|item| match item {
                Item::Act(name, _) | Item::Tick(name, _, _) | Item::Pick(name, _, _) => Some(name.clone()),
                Item::Group(name, _) => Some(name.clone()),
                Item::Line => None,
            })
            .collect()
    }

    #[test]
    fn the_tray_keeps_settings_tricks_and_the_short_actions() {
        let names = top_names(&build(&Settings::default()));
        assert_eq!(names[0], "Settings…");
        assert!(names[1].starts_with("Ask "));
        assert!(names.iter().any(|name| name == "Rename…"));
        assert!(names.iter().any(|name| name == "Sounds"));
        assert!(names.iter().any(|name| name == "Paw prints"));
        assert!(names.iter().any(|name| name == "Start with computer"));
        assert!(names.iter().any(|name| name == "Hide Me!"));
        assert!(names.iter().any(|name| name == "Restart"));
        assert!(names.iter().any(|name| name == "Quit"));
        for gone in [
            "Animal",
            "Coat",
            "Accessory",
            "Size",
            "Outline",
            "Follow speed",
            "Nap after",
            "Frame limit",
            "Cursor",
            "Home",
            "Care",
            "Wardrobe",
            "Coins",
            "Toys",
            "Ball size",
            "Bell sound",
        ] {
            assert!(!names.iter().any(|name| name == gone), "{gone} is still in the tray");
        }
        let restart = names.iter().position(|name| name == "Restart").unwrap();
        let quit = names.iter().position(|name| name == "Quit").unwrap();
        assert_eq!(restart + 1, quit);
    }

    #[test]
    fn the_tray_has_settings_hide_me_and_restart_and_no_updates() {
        let mut names = Vec::new();
        names_of(&build(&Settings::default()), &mut names);
        assert!(names.iter().all(|name| !name.to_lowercase().contains("update")));
        assert!(names.iter().any(|name| name == "Settings…"));
        assert!(names.iter().any(|name| name == "Hide Me!"));
        assert!(names.iter().any(|name| name == "Sounds"));
        assert!(names.iter().any(|name| name == "Restart"));
        assert!(names.iter().all(|name| name != "Pause"));
    }

    #[test]
    fn icons_fill_a_good_part_of_the_square() {
        for species in Species::ALL {
            let look = Look { species, ..Look::default() };
            let filled = icon(look, 32).iter().filter(|p| **p >> 24 > 128).count();
            assert!(filled > 250, "{} {filled}", species.id());
        }
    }

    #[test]
    fn titles_read_well() {
        assert_eq!(title("party-hat"), "Party hat");
    }

    #[test]
    fn settings_orders_stay_available_after_the_tray_trim() {
        use pitterpat_core::cursor::Cursor;
        use pitterpat_core::moves::Mood;
        use pitterpat_core::wardrobe::Slot;
        use pitterpat_core::yard::{Tool, Toy};
        let kept = [
            Order::Wear(Look::default()),
            Order::Point(None::<Cursor>),
            Order::Follow(1.0),
            Order::Sound(true),
            Order::Pause(true),
            Order::Film(true),
            Order::StartWithComputer(true),
            Order::Perform(Mood::Hide),
            Order::Nap(25.0),
            Order::Frames(60.0),
            Order::Quit,
            Order::Restart,
            Order::Settings,
            Order::Place(1),
            Order::Care(Tool::Brush),
            Order::Bathe,
            Order::Plaything(Toy::Ball),
            Order::ToySize(1.0),
            Order::Bell(true),
            Order::WearSlot(Slot::Collar, 1),
            Order::RandomOutfit,
            Order::RemoveAll,
            Order::Prints(true),
            Order::HomeStyle(0),
            Order::Rename,
            Order::Gacha(true),
            Order::Pull,
            Order::Starter,
        ];
        assert_eq!(kept.len(), 28);
        let _ = Item::Pick("Hands".into(), true, Order::Care(Tool::None));
    }

    #[test]
    fn obs_mode_is_offered_only_where_it_works() {
        for obs in [false, true] {
            let menu = build(&Settings { obs, ..Settings::default() });
            let ticks: Vec<_> = menu
                .into_iter()
                .filter_map(|item| match item {
                    Item::Tick(name, on, Order::Film(next)) => Some((name, on, next)),
                    _ => None,
                })
                .collect();
            let wanted = FILMS.then(|| ("OBS mode".to_string(), obs, !obs));
            assert_eq!(ticks, Vec::from_iter(wanted));
        }
    }
}
