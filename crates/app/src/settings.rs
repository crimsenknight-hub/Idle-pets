use pitterpat_core::care::Needs;
use pitterpat_core::cursor::Cursor;
use pitterpat_core::gacha::{Hoard, Item};
use pitterpat_core::link::pairs;
use pitterpat_core::look::Look;
use pitterpat_core::pet::INSTANT;
use pitterpat_core::wardrobe::Outfit;
use pitterpat_core::yard::{Tool, Toy};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const SAVE_WAIT: Duration = Duration::from_secs(2);
pub const CHECKPOINT: Duration = Duration::from_secs(3600);
pub const HOUR: u64 = 3600;

pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
thread_local! {
    static TEST_FOLDER: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MoveMode {
    #[default]
    Follow,
    Stay,
    Focus,
}

impl MoveMode {
    pub fn parse(value: &str) -> Option<MoveMode> {
        match value {
            "true" | "yes" | "on" | "1" | "follow" => Some(MoveMode::Follow),
            "false" | "no" | "off" | "0" | "stay" => Some(MoveMode::Stay),
            "focus" | "gaming" => Some(MoveMode::Focus),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            MoveMode::Follow => "follow",
            MoveMode::Stay => "stay",
            MoveMode::Focus => "focus",
        }
    }

    pub fn follows(self) -> bool {
        self == MoveMode::Follow
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Look,
    pub cursor: Option<Cursor>,
    pub speed: f32,
    pub nap_after: f32,
    pub max_fps: f32,
    pub sound: bool,
    pub paused: bool,
    pub obs: bool,
    pub asked_to_start: bool,
    pub home: Option<(f64, f64)>,
    pub home_style: u8,
    pub food: Option<(f64, f64)>,
    pub water: Option<(f64, f64)>,
    pub food_fill: f32,
    pub water_fill: f32,
    pub needs: Needs,
    pub outfit: Outfit,
    pub play: f32,
    pub unlock_minutes: f32,
    pub name: String,
    pub tool: Tool,
    pub toy: Toy,
    pub toy_size: f32,
    pub toy_box: bool,
    pub toy_box_at: Option<(f64, f64)>,
    pub show_home: bool,
    pub show_bowls: bool,
    pub toy_box_style: u8,
    pub toy_box_colour: u32,
    pub toys_out: u16,
    pub bell: bool,
    pub prints: bool,
    pub mood_bubbles: bool,
    pub print_ink: u32,
    pub placing: u8,
    pub roam: MoveMode,
    pub playtime: bool,
    pub outfits: Vec<(String, Outfit)>,
    pub names: Vec<(String, String)>,
    pub gacha: bool,
    pub hoard: Hoard,
    pub see_through: f32,
    pub name_ink: u32,
    pub name_back: u32,
    pub name_edge: u32,
    pub bowl_skin: u8,
    pub bowl_colour: u32,
    pub wardrobe: u8,
    pub homes: u8,
    pub session_started: u64,
    pub checkpoint_at: u64,
    pub session_open: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            look: Look::default(),
            cursor: None,
            speed: 1.0,
            nap_after: 25.0,
            max_fps: 60.0,
            sound: false,
            paused: false,
            obs: false,
            asked_to_start: false,
            home: None,
            home_style: 0,
            food: None,
            water: None,
            food_fill: 1.0,
            water_fill: 1.0,
            needs: Needs::default(),
            outfit: Outfit::NONE,
            play: 0.0,
            unlock_minutes: 25.0,
            name: String::from("Mochi"),
            tool: Tool::None,
            toy: Toy::None,
            toy_size: 1.0,
            toy_box: false,
            toy_box_at: None,
            show_home: false,
            show_bowls: false,
            toy_box_style: 0,
            toy_box_colour: 0,
            toys_out: 1,
            bell: true,
            prints: true,
            mood_bubbles: false,
            print_ink: 0,
            placing: 0,
            roam: MoveMode::Follow,
            playtime: true,
            outfits: Vec::new(),
            names: Vec::new(),
            gacha: true,
            hoard: Hoard::default(),
            see_through: 0.0,
            name_ink: 0,
            name_back: 0,
            name_edge: 0,
            bowl_skin: 0,
            bowl_colour: 0,
            wardrobe: 2,
            homes: 2,
            session_started: 0,
            checkpoint_at: 0,
            session_open: false,
        }
    }
}

pub fn folder() -> PathBuf {
    #[cfg(test)]
    if let Some(folder) = TEST_FOLDER.with(|folder| folder.borrow().clone()) {
        return folder;
    }
    #[cfg(windows)]
    let base = crate::platform::roaming();
    #[cfg(not(windows))]
    let base = {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = || var("HOME").unwrap_or_else(|| PathBuf::from("."));
        if cfg!(target_os = "macos") {
            home().join("Library/Application Support")
        } else {
            var("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config"))
        }
    };
    base.join("pitterpat")
}

fn file() -> PathBuf {
    folder().join("settings.conf")
}

pub fn claim() -> std::io::Result<Option<std::fs::File>> {
    std::fs::create_dir_all(folder())?;
    let lock = std::fs::File::create(folder().join("lock"))?;
    let taken = matches!(lock.try_lock(), Err(std::fs::TryLockError::WouldBlock));
    Ok((!taken).then_some(lock))
}

impl Settings {
    pub fn load() -> Settings {
        let raw = std::fs::read(file()).ok();
        let text = raw.as_ref().map(|bytes| String::from_utf8_lossy(bytes).into_owned()).unwrap_or_default();
        let mut settings = if raw.is_some() { Settings::parse(&text) } else { Settings::default() };
        settings.keep_name();
        settings.settle_wardrobe();
        if raw.is_some()
            && text.lines().any(|line| {
                let line = line.split('#').next().unwrap_or("").trim();
                line.split_once('=').is_some_and(|(key, value)| key.trim() == "toy" && value.trim() != "none")
            })
        {
            let _ = settings.save();
        }
        settings
    }

    pub fn settle_wardrobe(&mut self) {
        let id = self.look.species.id();
        if self.gacha {
            self.outfit = self.hoard.welcome(id, self.outfit);
        }
    }

    pub fn keep_name(&mut self) {
        let id = self.look.species.id().to_string();
        if self.names.iter().all(|(who, _)| who != &id) && !self.name.is_empty() {
            self.names.push((id, self.name.clone()));
        } else if let Some((_, kept)) = self.names.iter().find(|(who, _)| who == &id)
            && self.name.is_empty()
        {
            self.name = kept.clone();
        }
    }

    pub fn remember_name(&mut self, id: &str, name: &str) {
        if let Some(slot) = self.names.iter_mut().find(|(who, _)| who == id) {
            slot.1 = name.to_string();
        } else {
            self.names.push((id.to_string(), name.to_string()));
        }
    }

    pub fn name_for(&self, id: &str) -> String {
        self.names.iter().find(|(who, _)| who == id).map(|(_, name)| name.clone()).unwrap_or_else(|| {
            if id == self.look.species.id() && !self.name.is_empty() {
                self.name.clone()
            } else {
                "Mochi".into()
            }
        })
    }

    pub fn settle(memory: Settings, seen: &mut Option<SystemTime>) -> Settings {
        let stamp = Self::changed_at();
        if stamp != *seen {
            *seen = stamp;
            return Self::load();
        }
        memory
    }

    pub fn save(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(folder())?;
        let draft = folder().join(format!("settings.{}.tmp", std::process::id()));
        std::fs::write(&draft, self.render())?;
        std::fs::rename(draft, file())
    }

    pub fn away_coins(&self) -> u32 {
        if !self.session_open || !self.gacha {
            return 0;
        }
        if self.session_started == 0 || self.checkpoint_at < self.session_started.saturating_add(HOUR) {
            return 0;
        }
        pitterpat_core::gacha::idle_coins(HOUR as f32)
    }

    pub fn take_away_credit(&mut self, now: u64) -> u32 {
        let coins = self.away_coins();
        if coins > 0 {
            self.hoard.add(coins);
        }
        self.session_started = now;
        self.checkpoint_at = 0;
        self.session_open = true;
        coins
    }

    pub fn mark_checkpoint(&mut self, now: u64) {
        if self.session_started == 0 {
            self.session_started = now.saturating_sub(HOUR);
        }
        self.checkpoint_at = now;
        self.session_open = true;
    }

    pub fn mark_clean(&mut self) {
        self.session_open = false;
    }

    pub fn changed_at() -> Option<SystemTime> {
        std::fs::metadata(file()).and_then(|m| m.modified()).ok()
    }

    pub fn parse(text: &str) -> Settings {
        Settings { wardrobe: 0, homes: 0, ..Settings::default() }.with(text)
    }

    pub fn with(&self, text: &str) -> Settings {
        let mut s = self.clone();
        let migrate = self.wardrobe < 2
            && !text.lines().any(|line| {
                let line = line.trim();
                line.starts_with("wardrobe") && line.split('=').nth(1).is_some_and(|v| v.trim() == "2")
            });
        let migrate_homes = self.homes < 2
            && !text.lines().any(|line| {
                let line = line.trim();
                line.starts_with("homes") && line.split('=').nth(1).is_some_and(|v| v.trim() == "2")
            });
        for (key, raw) in pairs(text) {
            let decoded = pitterpat_core::link::plain(text, raw);
            let value = decoded.as_ref();
            let number = |lo: f32, hi: f32, old: f32| {
                value.parse::<f32>().ok().filter(|v| v.is_finite()).map_or(old, |v| v.clamp(lo, hi))
            };
            let switch = matches!(value, "true" | "yes" | "on" | "1");
            match key {
                "look" => s.look = Look::parse(value).unwrap_or(s.look),
                "cursor" => {
                    s.cursor = if value == "off" { None } else { Cursor::parse(value).ok().or(s.cursor) }
                }
                "speed" => s.speed = number(0.3, INSTANT, s.speed),
                "nap_after" => s.nap_after = number(3.0, 3600.0, s.nap_after),
                "max_fps" => s.max_fps = number(10.0, 240.0, s.max_fps),
                "sound" => s.sound = switch,
                "paused" => s.paused = switch,
                "obs" => s.obs = switch,
                "asked_to_start" => s.asked_to_start = switch,
                "home" => s.home = spot(value).or(s.home),
                "home_style" => {
                    s.home_style = value.parse().unwrap_or(0);
                }
                "homes" => s.homes = value.parse().unwrap_or(s.homes),
                "food" => s.food = spot(value).or(s.food),
                "water" => s.water = spot(value).or(s.water),
                "food_fill" => s.food_fill = number(0.0, 1.0, s.food_fill),
                "water_fill" => s.water_fill = number(0.0, 1.0, s.water_fill),
                "needs" => s.needs = Needs::parse(&value.replace(';', "\n")),
                "outfit" => {
                    if value.chars().any(|c| c.is_ascii_digit()) {
                        s.outfit = if migrate { Outfit::parse_legacy(value) } else { Outfit::parse(value) };
                    }
                }
                "wardrobe" => s.wardrobe = value.parse().unwrap_or(s.wardrobe),
                "play" => s.play = number(0.0, 1.0e9, s.play),
                "unlock_minutes" => s.unlock_minutes = number(1.0, 180.0, s.unlock_minutes),
                "name" => s.name = clean_name(value),
                "tool" => {
                    s.tool = match value {
                        "brush" => Tool::Brush,
                        "treat" => Tool::Treat,
                        "bath" => Tool::Bath,
                        _ => Tool::None,
                    }
                }
                "toy" => s.toy = Toy::None,
                "toy_size" => s.toy_size = number(0.5, 2.0, s.toy_size),
                "toy_box" => s.toy_box = switch,
                "toy_box_at" => s.toy_box_at = spot(value).or(s.toy_box_at),
                "show_home" => s.show_home = switch,
                "show_bowls" => s.show_bowls = switch,
                "toy_box_style" => {
                    s.toy_box_style = value.parse().unwrap_or(0).min(pitterpat_core::toybox::STYLES - 1)
                }
                "toy_box_colour" => s.toy_box_colour = colour(value),
                "toys_out" => {
                    s.toys_out = value.parse::<u16>().unwrap_or(0) & 0x01FF;
                }
                "bell" => s.bell = switch,
                "prints" => s.prints = switch,
                "mood_bubbles" => s.mood_bubbles = switch,
                "print_ink" => s.print_ink = colour(value),
                "placing" => s.placing = value.parse().unwrap_or(0),
                "roam" => {
                    if let Some(mode) = MoveMode::parse(value) {
                        s.roam = mode;
                        if mode != MoveMode::Follow {
                            s.show_home = true;
                        }
                    }
                }
                "playtime" => s.playtime = switch,
                "gacha" => s.gacha = switch,
                "see_through" => s.see_through = number(0.0, 80.0, s.see_through),
                "name_ink" => s.name_ink = pitterpat_core::yard::name_colour(value),
                "name_back" => s.name_back = pitterpat_core::yard::name_colour(value),
                "name_edge" => s.name_edge = pitterpat_core::yard::name_colour(value),
                "bowl_skin" => {
                    s.bowl_skin = value.parse().unwrap_or(0).min(pitterpat_core::bowls::BOWL_SKINS as u8 - 1)
                }
                "bowl_colour" => s.bowl_colour = colour(value),
                "session_started" => s.session_started = value.parse().unwrap_or(s.session_started),
                "checkpoint_at" => s.checkpoint_at = value.parse().unwrap_or(s.checkpoint_at),
                "session_open" => s.session_open = switch,
                "starter" => {
                    if let Some(item) = Item::parse(value) {
                        s.hoard.choose_starter(s.look.species.id(), item);
                    }
                }
                key if s.hoard.read_line(key, value) => {}
                key if key.starts_with("outfit.") => {
                    let id = key.trim_start_matches("outfit.").to_string();
                    if !value.chars().any(|c| c.is_ascii_digit()) {
                        continue;
                    }
                    let outfit = if migrate { Outfit::parse_legacy(value) } else { Outfit::parse(value) };
                    if let Some(slot) = s.outfits.iter_mut().find(|(who, _)| who == &id) {
                        slot.1 = outfit;
                    } else {
                        s.outfits.push((id, outfit));
                    }
                }
                key if key.starts_with("name.") => {
                    let id = key.trim_start_matches("name.").to_string();
                    let name = clean_name(value);
                    if let Some(slot) = s.names.iter_mut().find(|(who, _)| who == &id) {
                        slot.1 = name;
                    } else {
                        s.names.push((id, name));
                    }
                }
                _ => {}
            }
        }
        s.wardrobe = 2;
        if migrate_homes {
            s.home_style = pitterpat_core::homes::from_old(s.home_style);
        } else {
            s.home_style = s.home_style.min(pitterpat_core::wardrobe::HOME_STYLES as u8 - 1);
        }
        s.homes = 2;
        s.toy = Toy::None;
        if s.roam != MoveMode::Follow {
            s.show_home = true;
        }
        s
    }

    pub fn render(&self) -> String {
        let mut text = format!(
            "# Pitterpat reloads this file as soon as it changes.\n\
             look = {}\n\
             cursor = {}\n\
             speed = {}\n\
             nap_after = {}\n\
             max_fps = {}\n\
             sound = {}\n\
             paused = {}\n\
             obs = {}\n\
             asked_to_start = {}\n\
             home = {}\n\
             home_style = {}\n\
             food = {}\n\
             water = {}\n\
             food_fill = {}\n\
             water_fill = {}\n\
             needs = {}\n\
             outfit = {}\n\
             play = {}\n\
             unlock_minutes = {}\n\
             name = {}\n\
             tool = {}\n\
             toy = {}\n\
             toy_size = {}\n\
             toy_box = {}\n\
             toy_box_at = {}\n\
             show_home = {}\n\
             show_bowls = {}\n\
             toy_box_style = {}\n\
             toy_box_colour = {}\n\
             toys_out = {}\n\
             bell = {}\n\
             prints = {}\n\
             mood_bubbles = {}\n\
             print_ink = {}\n\
             placing = {}\n\
             roam = {}\n\
             playtime = {}\n\
             gacha = {}\n\
             see_through = {}\n\
             name_ink = {}\n\
             name_back = {}\n\
             name_edge = {}\n\
             bowl_skin = {}\n\
             bowl_colour = {}\n\
             wardrobe = {}\n\
             homes = {}\n\
             session_started = {}\n\
             checkpoint_at = {}\n\
             session_open = {}\n",
            self.look.code(),
            self.cursor.map_or("off".into(), |c| c.code()),
            self.speed,
            self.nap_after,
            self.max_fps,
            self.sound,
            self.paused,
            self.obs,
            self.asked_to_start,
            show(self.home),
            self.home_style,
            show(self.food),
            show(self.water),
            self.food_fill,
            self.water_fill,
            self.needs.render().replace('\n', ";"),
            self.outfit.code(),
            self.play,
            self.unlock_minutes,
            self.name,
            match self.tool {
                Tool::Brush => "brush",
                Tool::Treat => "treat",
                Tool::Bath => "bath",
                Tool::None => "none",
            },
            self.toy.id(),
            self.toy_size,
            self.toy_box,
            show(self.toy_box_at),
            self.show_home,
            self.show_bowls,
            self.toy_box_style,
            show_colour(self.toy_box_colour),
            self.toys_out,
            self.bell,
            self.prints,
            self.mood_bubbles,
            show_colour(self.print_ink),
            self.placing,
            self.roam.id(),
            self.playtime,
            self.gacha,
            self.see_through,
            pitterpat_core::yard::name_colour_text(self.name_ink),
            pitterpat_core::yard::name_colour_text(self.name_back),
            pitterpat_core::yard::name_colour_text(self.name_edge),
            self.bowl_skin,
            show_colour(self.bowl_colour),
            self.wardrobe,
            self.homes,
            self.session_started,
            self.checkpoint_at,
            self.session_open
        );
        text.push_str(&self.hoard.write_lines());
        for (id, outfit) in &self.outfits {
            text.push_str(&format!("outfit.{id} = {}\n", outfit.code()));
        }
        for (id, name) in &self.names {
            text.push_str(&format!("name.{id} = {name}\n"));
        }
        text
    }
}

fn clean_name(value: &str) -> String {
    value.chars().filter(|c| *c != '#' && *c != '\n' && *c != '\r').take(20).collect()
}

fn spot(value: &str) -> Option<(f64, f64)> {
    let (x, y) = value.split_once(',')?;
    let (x, y) = (x.trim().parse::<f64>().ok()?, y.trim().parse::<f64>().ok()?);
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

impl Settings {
    pub fn shown_home(&self) -> Option<(f64, f64)> {
        self.show_home.then_some(self.home).flatten()
    }

    pub fn shown_food(&self) -> Option<(f64, f64)> {
        self.show_bowls.then_some(self.food).flatten()
    }

    pub fn shown_water(&self) -> Option<(f64, f64)> {
        self.show_bowls.then_some(self.water).flatten()
    }
}

fn show(at: Option<(f64, f64)>) -> String {
    at.map_or_else(|| "none".into(), |(x, y)| format!("{x:.1},{y:.1}"))
}

fn colour(value: &str) -> u32 {
    let text = value.trim().trim_start_matches('#');
    if text.is_empty() || text == "0" || text.eq_ignore_ascii_case("default") {
        return 0;
    }
    u32::from_str_radix(text, 16).unwrap_or(0) & 0x00FF_FFFF
}

fn show_colour(hex: u32) -> String {
    if hex == 0 { "default".into() } else { format!("{hex:06X}") }
}

pub struct Saves {
    soon: Option<Instant>,
    background: bool,
    checkpoint: Instant,
}

impl Saves {
    pub fn new(now: Instant) -> Saves {
        Saves { soon: None, background: false, checkpoint: now + CHECKPOINT }
    }

    pub fn user(&mut self, now: Instant) {
        self.soon = Some(now + SAVE_WAIT);
    }

    pub fn background(&mut self) {
        self.background = true;
    }

    pub fn due(&mut self, now: Instant, settings: &Settings, seen: &mut Option<SystemTime>) {
        if self.soon.is_some_and(|at| now >= at) {
            write(settings, seen);
            self.soon = None;
            self.background = false;
        }
    }

    pub fn checkpoint(&mut self, now: Instant, settings: &mut Settings, seen: &mut Option<SystemTime>) {
        if now < self.checkpoint {
            return;
        }
        self.checkpoint = now + CHECKPOINT;
        if !self.background {
            return;
        }
        settings.mark_checkpoint(unix_now());
        write(settings, seen);
        self.soon = None;
        self.background = false;
    }
}

fn write(settings: &Settings, seen: &mut Option<SystemTime>) {
    if let Err(e) = settings.save() {
        eprintln!("pitterpat: could not save settings: {e}");
    }
    *seen = Settings::changed_at();
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::link::PACES;

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            look: Look::parse("axolotl.wild.crown.140").unwrap(),
            cursor: Cursor::parse("dot.grape").ok(),
            speed: 0.5,
            nap_after: 90.0,
            max_fps: 30.0,
            sound: true,
            paused: true,
            obs: true,
            asked_to_start: true,
            print_ink: 0xC45A78,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&s.render()), s);
    }

    #[test]
    fn name_plate_colours_survive_a_save_including_black() {
        let s = Settings::parse("name_ink=000000\nname_back=FE92CC\nname_edge=1F497D");
        assert_eq!(pitterpat_core::yard::name_colour_text(s.name_ink), "000000");
        assert_eq!(s.name_back, 0xFE92CC);
        assert_eq!(s.name_edge, 0x1F497D);
        assert_eq!(Settings::parse(&s.render()), s);
    }

    #[test]
    fn a_print_colour_survives_a_save_and_can_go_back_to_default() {
        let dyed = Settings::parse("print_ink = C45A78\n");
        assert_eq!(dyed.print_ink, 0xC45A78);
        assert_eq!(Settings::parse(&dyed.render()).print_ink, 0xC45A78);
        assert_eq!(dyed.with("print_ink = default").print_ink, 0);
    }

    #[test]
    fn a_name_with_an_ampersand_survives_a_save() {
        let folder = scratch("amp");
        let mut settings = Settings { name: "Tom & Jerry".into(), ..Settings::default() };
        settings.remember_name("mainecoon", "Tom & Jerry");
        settings.save().unwrap();
        let loaded = Settings::load();
        assert_eq!(loaded.name, "Tom & Jerry");
        assert_eq!(loaded.name_for("mainecoon"), "Tom & Jerry");
        let from_page = loaded.with("name=Tom %26 Jerry");
        assert_eq!(from_page.name, "Tom & Jerry");
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn an_old_settings_file_with_unlock_minutes_still_loads() {
        let s = Settings::parse("play = 12\nunlock_minutes = 25\noutfit = 1.2.3.4.5\n");
        assert_eq!(s.play, 12.0);
        assert_eq!(s.unlock_minutes, 25.0);
        assert_eq!(s.outfit.code(), "1.2.14.4.5.0.0");
        assert!(s.gacha);
        assert_eq!(Settings::parse(&s.render()).outfit, s.outfit);
        assert_eq!(s.wardrobe, 2);
        assert_eq!(s.bowl_skin, 0);
        assert_eq!(s.bowl_colour, 0);
    }

    #[test]
    fn bowl_skin_and_colour_survive_a_save_and_old_files_stay_classic() {
        let old = Settings::parse("home_style = 3\nfood_fill = 0.4\n");
        assert_eq!(old.home_style, 0);
        assert_eq!(old.homes, 2);
        let kept = Settings::parse("homes = 2\nhome_style = 3\n");
        assert_eq!(kept.home_style, 3);
        assert_eq!(old.bowl_skin, 0);
        assert_eq!(old.bowl_colour, 0);
        let dressed = old.with("bowl_skin = 5\nbowl_colour = A9D4F5\n");
        assert_eq!(dressed.bowl_skin, 5);
        assert_eq!(dressed.bowl_colour, 0xA9D4F5);
        let kept = Settings::parse(&dressed.render());
        assert_eq!(kept.bowl_skin, 5);
        assert_eq!(kept.bowl_colour, 0xA9D4F5);
        assert_eq!(kept.with("bowl_colour = default").bowl_colour, 0);
        assert_eq!(Settings::parse("bowl_skin = 99").bowl_skin, 5);
    }

    #[test]
    fn an_old_settings_file_without_toy_box_looks_still_loads() {
        let s = Settings::parse("toy_box = true\ntoy_box_at = 12.0,34.0\n");
        assert!(s.toy_box);
        assert_eq!(s.toy_box_at, Some((12.0, 34.0)));
        assert_eq!(s.toy_box_style, 0);
        assert_eq!(s.toy_box_colour, 0);
        let kept = Settings::parse("toy_box_style = 3\ntoy_box_colour = 7EC8E8\n");
        assert_eq!(kept.toy_box_style, 3);
        assert_eq!(kept.toy_box_colour, 0x7EC8E8);
        assert_eq!(Settings::parse(&kept.render()).toy_box_style, 3);
        assert_eq!(Settings::parse("toy_box_style = 99\n").toy_box_style, 4);
        assert_eq!(Settings::parse("toy_box_colour = default\n").toy_box_colour, 0);
    }

    #[test]
    fn gacha_progress_survives_a_save_and_turning_the_mode_off() {
        let folder = scratch("gacha");
        let mut settings = Settings { gacha: true, ..Settings::default() };
        let gift = pitterpat_core::gacha::catalog()
            .into_iter()
            .find(|item| pitterpat_core::gacha::starter_ok(*item))
            .unwrap();
        settings.hoard.choose_starter("mainecoon", gift);
        settings.hoard.coins = 64;
        settings.hoard.bowl = 5;
        settings.save().unwrap();
        let loaded = Settings::load();
        assert!(loaded.gacha);
        assert_eq!(loaded.hoard.coins, 64);
        assert_eq!(loaded.hoard.bowl, 5);
        assert_eq!(loaded.hoard.starter("mainecoon"), Some(gift));
        let off = loaded.with("gacha = false");
        assert!(!off.gacha);
        assert_eq!(off.hoard.coins, 64);
        assert!(off.hoard.owns("mainecoon", gift));
        let locked = pitterpat_core::gacha::catalog()
            .into_iter()
            .find(|item| !off.hoard.owns("mainecoon", *item))
            .unwrap();
        assert!(off.hoard.unlocked(false, "mainecoon", locked.slot, locked.design));
        let page = off.with("speed = 1.5\nname = Pip\n");
        assert_eq!(page.hoard.coins, 64);
        assert!(!page.gacha);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn broken_lines_fall_back_to_defaults() {
        let s = Settings::parse("look = unicorn\nspeed = NaN\n???\nmax_fps = 9999\n");
        assert_eq!(s.look, Look::default());
        assert_eq!(s.speed, 1.0);
        assert_eq!(s.max_fps, 240.0);
    }

    #[test]
    fn a_fresh_install_starts_with_the_maine_coon() {
        let folder = scratch("fresh");
        let loaded = Settings::load();
        assert_eq!(loaded.look.species, pitterpat_core::animals::Species::MaineCoon);
        assert_eq!(loaded.look, Look::default());
        assert!(!loaded.show_home && !loaded.show_bowls && !loaded.toy_box && !loaded.mood_bubbles);
        let kept = Settings::parse("look = cat.ginger\nname = Pip\n");
        assert_eq!(kept.look.species, pitterpat_core::animals::Species::Cat);
        assert_eq!(kept.name, "Pip");
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn an_old_cursor_key_still_loads() {
        let loaded = Settings::parse("look = fox.arctic\ncursor = dot.grape\nspeed = 1.5\n");
        assert_eq!(loaded.look.species, pitterpat_core::animals::Species::Fox);
        assert_eq!(loaded.speed, 1.5);
        assert_eq!(loaded.cursor, Cursor::parse("dot.grape").ok());
    }

    #[test]
    fn a_change_leaves_everything_else_alone() {
        let before = Settings {
            look: Look::parse("fox.arctic.scarf.80").unwrap(),
            cursor: Cursor::parse("dot.grape").ok(),
            sound: true,
            ..Settings::default()
        };
        let after = before.with("speed = 1.5");
        assert_eq!(after, Settings { speed: 1.5, ..before.clone() });
        assert_eq!(before.with("look = unicorn.blue&cursor = laser&magic = on"), before);
        assert_eq!(before.with("cursor = off").cursor, None);
    }

    #[test]
    fn every_follow_speed_on_offer_is_kept_and_none_goes_past_instant() {
        for (name, speed) in PACES {
            assert_eq!(Settings::parse(&format!("speed = {speed}")).speed, speed, "{name}");
        }
        assert_eq!(Settings::parse("speed = 50").speed, INSTANT);
    }

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("pitterpat-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = Some(folder.clone()));
        folder
    }

    #[test]
    fn a_placed_bed_stays_where_it_was_put() {
        let folder = scratch("bed");
        let mut settings = Settings { home: Some((120.0, 80.0)), play: 1.0, ..Settings::default() };
        settings.save().unwrap();
        let mut seen = Settings::changed_at();
        settings.home = Some((-640.5, 900.0));
        settings.food = Some((-600.0, 940.0));
        settings.water = Some((-560.0, 940.0));
        settings.placing = 0;
        settings.play = 2.0;
        let kept = Settings::settle(settings.clone(), &mut seen);
        assert_eq!(kept.home, settings.home);
        assert_eq!(Settings::load().home, Some((120.0, 80.0)));
        kept.save().unwrap();
        seen = Settings::changed_at();
        let again = Settings::settle(kept, &mut seen);
        assert_eq!(again.home, Some((-640.5, 900.0)));
        assert_eq!(Settings::parse(&again.render()).home, Some((-640.5, 900.0)));
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn an_old_update_key_is_ignored_and_not_written_back() {
        let folder = scratch("updates");
        std::fs::write(folder.join("settings.conf"), "updates = true\noffered = 9.9.9\nhome = 10.0,20.0\n")
            .unwrap();
        let loaded = Settings::load();
        assert_eq!(loaded.home, Some((10.0, 20.0)));
        let written = loaded.render();
        assert!(!written.contains("updates"));
        assert!(!written.contains("offered"));
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn hide_me_stays_put_when_the_click_lands_on_the_save_tick() {
        let folder = scratch("hide");
        let settings = Settings { play: 1.0, ..Settings::default() };
        settings.save().unwrap();
        let mut fresh = settings.clone();
        fresh.paused = true;
        fresh.save().unwrap();
        let mut seen = Settings::changed_at();
        for play in 2..8 {
            fresh.play = play as f32;
            fresh = Settings::settle(fresh, &mut seen);
            assert!(fresh.paused);
            assert!(Settings::load().paused);
        }
        let kept = Settings::load();
        assert!(kept.paused);
        let mut shown = fresh;
        shown.paused = false;
        shown.save().unwrap();
        seen = Settings::changed_at();
        for play in 8..14 {
            shown.play = play as f32;
            shown = Settings::settle(shown, &mut seen);
            assert!(!shown.paused);
            assert!(!Settings::load().paused);
        }
        let restarted = Settings::load();
        assert!(!restarted.paused);
        let mut hidden = Settings { paused: true, play: 20.0, ..Settings::default() };
        hidden.save().unwrap();
        let mut seen = Settings::changed_at();
        hidden.play = 21.0;
        let still = Settings::settle(hidden, &mut seen);
        assert!(still.paused);
        assert!(Settings::load().paused);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn drifting_play_and_needs_do_not_rewrite_the_settings_file() {
        let folder = scratch("drift");
        let mut settings = Settings { play: 1.0, ..Settings::default() };
        settings.save().unwrap();
        let mut seen = Settings::changed_at();
        let before = std::fs::read(folder.join("settings.conf")).unwrap();
        settings.play = 9.0;
        settings.needs.hunger = 0.2;
        let kept = Settings::settle(settings, &mut seen);
        assert_eq!(kept.play, 9.0);
        assert_eq!(std::fs::read(folder.join("settings.conf")).unwrap(), before);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn a_restart_can_take_the_lock_after_the_old_copy_lets_go() {
        let folder = scratch("lock");
        let first = claim().unwrap().expect("the lock is free");
        assert!(claim().unwrap().is_none());
        drop(first);
        let again = claim().unwrap().expect("the lock is free after the first copy lets go");
        drop(again);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn name_outfit_and_care_survive_a_save() {
        let folder = scratch("care");
        let mut settings = Settings::default();
        settings.save().unwrap();
        let mut seen = Settings::changed_at();
        settings.name = "Pip".into();
        settings.outfit.hat = 20;
        settings.needs.hunger = 0.4;
        settings.food_fill = 0.5;
        settings.save().unwrap();
        let kept = Settings::settle(settings, &mut seen);
        let loaded = Settings::load();
        assert_eq!(kept.name, "Pip");
        assert_eq!(loaded.name, "Pip");
        assert_eq!(loaded.outfit.hat, 20);
        assert!((loaded.needs.hunger - 0.4).abs() < 0.001);
        assert!((loaded.food_fill - 0.5).abs() < 0.001);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn each_pet_keeps_the_name_it_was_given() {
        let folder = scratch("names");
        let mut settings = Settings::parse("look = mainecoon.butter\nname = Mochi\n");
        settings.keep_name();
        settings.remember_name("mainecoon", "Mochi");
        settings.remember_name("wolf", "Luna");
        settings.look = Look::parse("wolf").unwrap();
        settings.name = settings.name_for("wolf");
        settings.save().unwrap();
        let loaded = Settings::load();
        assert_eq!(loaded.name_for("mainecoon"), "Mochi");
        assert_eq!(loaded.name_for("wolf"), "Luna");
        assert_eq!(loaded.name, "Luna");
        let old = Settings::parse("look = cat.ginger\nname = Pip\n");
        let mut migrated = old;
        migrated.keep_name();
        assert_eq!(migrated.name_for("cat"), "Pip");
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn desktop_items_are_opt_in_and_keep_their_saved_preferences() {
        let fresh = Settings::parse("look = cat.ginger\n");
        assert!(!fresh.show_home && !fresh.show_bowls && !fresh.toy_box);
        let hidden = Settings::parse(
            "home = 10.0,20.0\nfood = 12.0,22.0\nwater = 14.0,24.0\ntoy_box_at = 16.0,26.0\n",
        );
        assert_eq!(hidden.shown_home(), None);
        assert_eq!(hidden.shown_food(), None);
        assert_eq!(hidden.shown_water(), None);
        assert!(!hidden.toy_box);
        let visible = hidden.with("show_home = true\nshow_bowls = true\ntoy_box = true\n");
        assert_eq!(visible.shown_home(), Some((10.0, 20.0)));
        assert_eq!(visible.shown_food(), Some((12.0, 22.0)));
        assert_eq!(visible.shown_water(), Some((14.0, 24.0)));
        assert!(visible.toy_box);
        assert_eq!(visible.toy_box_at, Some((16.0, 26.0)));
        assert_eq!(Settings::parse(&visible.render()), visible);
        let again = visible.with("show_home = false\nshow_bowls = false\ntoy_box = false\n");
        assert_eq!(again, hidden);
        assert_eq!(Settings::parse(&again.render()), hidden);
        let bad = Settings::parse("home = NaN,4\nfood = inf,1\nwater = 3,NaN\ntoy_box_at = -inf,2\n");
        assert_eq!(bad.home, None);
        assert_eq!(bad.food, None);
        assert_eq!(bad.water, None);
        assert_eq!(bad.toy_box_at, None);
    }

    #[test]
    fn old_tags_become_charms_and_bad_lines_stay_quiet() {
        let s = Settings::parse(
            "outfit = 1.2.5.0.0.0.0\noutfit.wolf = 0.0.3.0.0.0.0\nowned.mainecoon = charm.2,tag.5,tag.nope,???\nstarter.mainecoon = tag.5\n",
        );
        assert_eq!(s.outfit.charm_left, 2);
        assert_eq!(s.outfit.charm_right, 16);
        assert_eq!(s.outfits.iter().find(|(id, _)| id == "wolf").map(|(_, o)| o.charm_right), Some(14));
        assert!(
            s.hoard.owns("mainecoon", Item { slot: pitterpat_core::wardrobe::Slot::CharmLeft, design: 2 })
        );
        assert!(
            s.hoard.owns("mainecoon", Item { slot: pitterpat_core::wardrobe::Slot::CharmLeft, design: 16 })
        );
        assert_eq!(s.hoard.starter("mainecoon").map(|item| item.design), Some(16));
        let again = Settings::parse(&s.render());
        assert_eq!(again.outfit, s.outfit);
        let fresh = again.with("outfit = 1.4.4.0.0.0.0\n");
        assert_eq!(fresh.outfit.charm_left, 4);
        assert_eq!(fresh.outfit.charm_right, 4);
        let junk = Settings::parse("outfit = nope\nowned.cat = tag.\nstarter.cat = ???\nwardrobe = zz\n");
        assert_eq!(junk.outfit, Outfit::NONE);
        let kept = Settings::parse(
            "look = mainecoon.butter\noutfit = 2.3.4.0.0.0.0\nowned.mainecoon = hat.2\ncoins = 18\nwardrobe = 2\n",
        );
        let hurt = kept.with("look = ???\noutfit = nope\nowned.mainecoon = ???\ncoins = nope\n");
        assert_eq!(hurt.look.species, pitterpat_core::animals::Species::MaineCoon);
        assert_eq!(hurt.outfit, kept.outfit);
        assert!(hurt.hoard.owns("mainecoon", Item { slot: pitterpat_core::wardrobe::Slot::Hat, design: 2 }));
        assert_eq!(hurt.hoard.coins, 18);
    }

    #[test]
    fn a_damaged_settings_file_keeps_the_lines_it_can_still_read() {
        let folder = scratch("damaged");
        let mut bytes = b"look = mainecoon.butter\nname = Mochi\ncoins = 22\n".to_vec();
        bytes.extend_from_slice(&[0xff, b'\n']);
        bytes.extend_from_slice(b"speed = nope\nshow_home = true\n");
        std::fs::write(folder.join("settings.conf"), bytes).unwrap();
        let loaded = Settings::load();
        assert_eq!(loaded.look.species, pitterpat_core::animals::Species::MaineCoon);
        assert_eq!(loaded.name, "Mochi");
        assert_eq!(loaded.hoard.coins, 22);
        assert!(loaded.show_home);
        assert_eq!(loaded.speed, 1.0);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    fn hour_session() -> Settings {
        let mut settings = Settings {
            gacha: true,
            session_started: 1_000,
            checkpoint_at: 1_000 + HOUR,
            session_open: true,
            ..Settings::default()
        };
        settings.hoard.coins = 7;
        settings
    }

    #[test]
    fn a_clean_quit_does_not_credit_away_coins() {
        let mut settings = hour_session();
        settings.mark_clean();
        assert_eq!(settings.away_coins(), 0);
        assert_eq!(settings.take_away_credit(9_000), 0);
        assert_eq!(settings.hoard.coins, 7);
    }

    #[test]
    fn a_session_shorter_than_an_hour_gets_no_away_credit() {
        let mut settings = hour_session();
        settings.checkpoint_at = 0;
        assert_eq!(settings.away_coins(), 0);
        settings.checkpoint_at = settings.session_started + HOUR - 1;
        assert_eq!(settings.away_coins(), 0);
        assert_eq!(settings.take_away_credit(9_000), 0);
        assert_eq!(settings.hoard.coins, 7);
    }

    #[test]
    fn an_unclean_hour_credits_one_hour_of_idle_coins() {
        let mut settings = hour_session();
        let credit = pitterpat_core::gacha::idle_coins(HOUR as f32);
        assert!(credit > 0);
        assert_eq!(settings.away_coins(), credit);
        assert_eq!(settings.take_away_credit(9_000), credit);
        assert_eq!(settings.hoard.coins, 7 + credit);
        assert_eq!(settings.checkpoint_at, 0);
        assert!(settings.session_open);
    }

    #[test]
    fn away_credit_stays_at_one_hour_when_the_clock_jumped() {
        let mut settings = hour_session();
        settings.checkpoint_at = 1_000 + HOUR;
        let later = 1_000 + HOUR * 6;
        let credit = settings.take_away_credit(later);
        assert_eq!(credit, pitterpat_core::gacha::idle_coins(HOUR as f32));
        assert_ne!(credit, pitterpat_core::gacha::idle_coins((HOUR * 5) as f32));
    }

    #[test]
    fn away_credit_is_not_paid_twice() {
        let mut settings = hour_session();
        let first = settings.take_away_credit(9_000);
        assert!(first > 0);
        assert_eq!(settings.take_away_credit(9_100), 0);
        assert_eq!(settings.hoard.coins, 7 + first);
    }

    #[test]
    fn a_save_replaces_the_file_and_leaves_no_draft() {
        let folder = scratch("atomic");
        let settings = Settings { name: "Pip".into(), ..Settings::default() };
        settings.save().unwrap();
        let draft = folder.join(format!("settings.{}.tmp", std::process::id()));
        assert!(!draft.exists());
        assert_eq!(Settings::load().name, "Pip");
        let text = std::fs::read_to_string(folder.join("settings.conf")).unwrap();
        assert!(text.contains("name = Pip"));
        assert!(!text.contains("print_at"));
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn idle_progress_writes_nothing_until_the_hourly_checkpoint() {
        let folder = scratch("hourly");
        let mut settings =
            Settings { play: 1.0, session_started: 50, session_open: true, ..Settings::default() };
        settings.save().unwrap();
        let before = std::fs::read(folder.join("settings.conf")).unwrap();
        let start = Instant::now();
        let mut saves = Saves::new(start);
        let mut seen = Settings::changed_at();
        settings.play = 40.0;
        settings.needs.hunger = 0.3;
        saves.background();
        saves.due(start + Duration::from_secs(30), &settings, &mut seen);
        saves.checkpoint(start + Duration::from_secs(30), &mut settings, &mut seen);
        saves.checkpoint(start + CHECKPOINT - Duration::from_secs(1), &mut settings, &mut seen);
        assert_eq!(std::fs::read(folder.join("settings.conf")).unwrap(), before);
        saves.checkpoint(start + CHECKPOINT, &mut settings, &mut seen);
        let written = Settings::load();
        assert_eq!(written.play, 40.0);
        assert!(written.checkpoint_at > 0);
        assert!(written.session_open);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn a_user_change_saves_once_after_two_seconds() {
        let folder = scratch("debounce");
        let mut settings = Settings { name: "Mochi".into(), ..Settings::default() };
        settings.save().unwrap();
        let start = Instant::now();
        let mut saves = Saves::new(start);
        let mut seen = Settings::changed_at();
        settings.name = "Pip".into();
        saves.user(start);
        saves.user(start + Duration::from_millis(400));
        saves.due(start + Duration::from_secs(1), &settings, &mut seen);
        assert_eq!(Settings::load().name, "Mochi");
        saves.due(start + SAVE_WAIT + Duration::from_millis(400), &settings, &mut seen);
        assert_eq!(Settings::load().name, "Pip");
        let stamp = Settings::changed_at();
        saves.due(start + SAVE_WAIT + Duration::from_secs(3), &settings, &mut seen);
        assert_eq!(Settings::changed_at(), stamp);
        let _ = std::fs::remove_dir_all(folder);
        TEST_FOLDER.with(|slot| *slot.borrow_mut() = None);
    }

    #[test]
    fn live_paw_prints_are_not_part_of_the_settings_file() {
        let text = Settings::default().render();
        assert!(text.contains("prints = true"));
        assert!(text.contains("mood_bubbles = false"));
        assert!(!Settings::parse("look = cat.ginger\n").mood_bubbles);
        assert!(!text.contains("print_at"));
        assert!(!text.contains("planted"));
    }

    #[test]
    fn the_rubber_ball_can_be_left_out_of_the_toy_picker() {
        let settings = Settings::parse("toys_out = 0\n");
        assert_eq!(settings.toys_out, 0);
        let yarn = Settings::parse("toys_out = 2\n");
        assert_eq!(yarn.toys_out, 2);
    }

    #[test]
    fn roam_keeps_old_saves_and_fresh_installs_follow() {
        assert_eq!(Settings::default().roam, MoveMode::Follow);
        assert_eq!(Settings::default().toy, Toy::None);
        assert_eq!(Settings::parse("toy = ball\n").toy, Toy::None);
        assert_eq!(Settings::parse("toy = laser\n").toy, Toy::None);
        assert!(Settings::default().playtime);
        assert_eq!(Settings::parse("roam = false\n").roam, MoveMode::Stay);
        assert_eq!(Settings::parse("roam = true\n").roam, MoveMode::Follow);
        let focus = Settings::parse("roam = focus\nshow_home = false\n");
        assert_eq!(focus.roam, MoveMode::Focus);
        assert!(focus.show_home);
        let stay = Settings::default().with("roam=stay");
        assert_eq!(stay.roam, MoveMode::Stay);
        assert!(stay.show_home);
    }
}
