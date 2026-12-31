use crate::wardrobe::{Outfit, Slot};

pub const SPAWN_MIN: f32 = 30.0;
pub const SPAWN_MAX: f32 = 90.0;
pub const COIN: u32 = 1;
pub const PILE: u32 = 4;
pub const GEM: u32 = 12;
pub const PILE_CHANCE: f32 = 0.10;
pub const GEM_CHANCE: f32 = 0.03;
pub const SLEEP_SHARE: f32 = 0.25;
pub const PULL_COST: u32 = 50;
pub const CHEST_ITEMS: usize = 3;
pub const DUP_REFUND: f32 = 0.20;
pub const REACH: f32 = 42.0;
pub const CHEST_REACH: f32 = 84.0;
pub const FALLBACK: f32 = 14.0;
pub const OPEN_FOR: f32 = 1.1;
pub const REVEAL_FOR: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const ALL: [Rarity; 4] = [Rarity::Common, Rarity::Rare, Rarity::Epic, Rarity::Legendary];

    pub fn id(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Legendary => "legendary",
        }
    }

    pub fn hex(self) -> u32 {
        match self {
            Rarity::Common => 0xB7E4C7,
            Rarity::Rare => 0xA9D4F5,
            Rarity::Epic => 0xCDB4F0,
            Rarity::Legendary => 0xF0D36A,
        }
    }

    fn weight(self) -> u32 {
        match self {
            Rarity::Common => 70,
            Rarity::Rare => 22,
            Rarity::Epic => 7,
            Rarity::Legendary => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub slot: Slot,
    pub design: u8,
}

impl Item {
    pub fn parse(text: &str) -> Option<Item> {
        let (slot, design) = text.split_once('.')?;
        let design: u8 = design.parse().ok()?;
        if slot == "tag" {
            if design == 0 {
                return None;
            }
            let design = design.checked_add(crate::wardrobe::OLD_CHARMS)?;
            return (1..=Slot::CharmLeft.most())
                .contains(&design)
                .then_some(Item { slot: Slot::CharmLeft, design });
        }
        let slot = match slot {
            "charm" | "charm-left" | "charm-right" => Slot::CharmLeft,
            other => Slot::ALL.into_iter().find(|s| s.id() == other)?,
        };
        (1..=slot.most()).contains(&design).then_some(Item { slot, design })
    }

    pub fn code(self) -> String {
        format!("{}.{}", self.slot.item_id(), self.design)
    }

    pub fn rarity(self) -> Rarity {
        rarity(self.slot, self.design)
    }

    pub fn name(self) -> &'static str {
        Outfit::names(self.slot).get(self.design.saturating_sub(1) as usize).copied().unwrap_or("Item")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Find {
    Coin,
    Pile,
    Gem,
}

impl Find {
    pub fn worth(self) -> u32 {
        match self {
            Find::Coin => COIN,
            Find::Pile => PILE,
            Find::Gem => GEM,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hoard {
    pub coins: u32,
    pub bowl: u32,
    pub chest: bool,
    owned: Vec<(String, Vec<Item>)>,
    starter: Vec<(String, Item)>,
    toys: Vec<(String, u16)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pull {
    pub items: Vec<Item>,
    pub fresh: Vec<bool>,
    pub refund: u32,
}

pub fn catalog() -> Vec<Item> {
    let mut items = Vec::new();
    for slot in Slot::ITEMS {
        for design in 1..=slot.most() {
            items.push(Item { slot, design });
        }
    }
    items
}

pub fn rarity(slot: Slot, design: u8) -> Rarity {
    if slot == Slot::Clothes && design > 20 {
        return match design {
            66..=70 => Rarity::Legendary,
            59..=65 => Rarity::Epic,
            43..=58 => Rarity::Rare,
            _ => Rarity::Common,
        };
    }
    if slot == Slot::Collar && design > 10 {
        return match design {
            11 | 13 | 15 | 19 => Rarity::Rare,
            14 | 17 => Rarity::Epic,
            20 | 21 => Rarity::Legendary,
            _ => Rarity::Common,
        };
    }
    if matches!(slot, Slot::CharmLeft | Slot::CharmRight) && design > 10 {
        return match design {
            11 => Rarity::Rare,
            21 => Rarity::Legendary,
            20 => Rarity::Epic,
            18 | 19 => Rarity::Rare,
            36 => Rarity::Legendary,
            29 | 33 => Rarity::Epic,
            23 | 26 | 31 => Rarity::Rare,
            _ => Rarity::Common,
        };
    }
    if slot == Slot::Border {
        return match design {
            15 => Rarity::Legendary,
            10 | 14 => Rarity::Epic,
            4 | 8 | 12 => Rarity::Rare,
            _ => Rarity::Common,
        };
    }
    if slot == Slot::Extra && design > 10 {
        return Rarity::Rare;
    }
    if slot == Slot::Hat && design > 40 {
        return Rarity::Epic;
    }
    let most = match slot {
        Slot::Collar | Slot::CharmLeft | Slot::CharmRight | Slot::Extra => 10,
        Slot::Hat => 40,
        Slot::Clothes => 20,
        _ => slot.most().max(1) as u16,
    };
    let i = design.saturating_sub(1) as u16;
    let legendary = (most / 10).max(1);
    let epic = (most / 7).max(1);
    let rare = (most / 3).max(1);
    if i + legendary >= most {
        Rarity::Legendary
    } else if i + legendary + epic >= most {
        Rarity::Epic
    } else if i + legendary + epic + rare >= most {
        Rarity::Rare
    } else {
        Rarity::Common
    }
}

fn canon(item: Item) -> Item {
    match item.slot {
        Slot::CharmRight => Item { slot: Slot::CharmLeft, design: item.design },
        _ => item,
    }
}

pub fn starter_ok(item: Item) -> bool {
    let item = canon(item);
    item.design > 0 && item.design <= item.slot.most() && item.rarity() != Rarity::Legendary
}

pub fn expected_spawn() -> f32 {
    (SPAWN_MIN + SPAWN_MAX) * 0.5
}

pub fn expected_worth() -> f32 {
    let pile = PILE_CHANCE;
    let gem = GEM_CHANCE;
    let coin = (1.0 - pile - gem).max(0.0);
    coin * COIN as f32 + pile * PILE as f32 + gem * GEM as f32
}

pub fn awake_rate() -> f32 {
    expected_worth() / expected_spawn()
}

pub fn sleep_rate() -> f32 {
    awake_rate() * SLEEP_SHARE
}

pub fn idle_coins(seconds: f32) -> u32 {
    (awake_rate() * seconds.max(0.0)).floor() as u32
}

pub fn refund_for(dupes: usize) -> u32 {
    ((PULL_COST as f32) * DUP_REFUND * dupes as f32).round() as u32
}

impl Hoard {
    pub fn owns(&self, pet: &str, item: Item) -> bool {
        let item = canon(item);
        self.owned.iter().find(|(who, _)| who == pet).is_some_and(|(_, bag)| bag.contains(&item))
    }

    pub fn unlocked(&self, gacha: bool, pet: &str, slot: Slot, design: u8) -> bool {
        let slot = match slot {
            Slot::CharmRight => Slot::CharmLeft,
            other => other,
        };
        design == 0 || !gacha || self.owns(pet, Item { slot, design })
    }

    pub fn bag(&self, pet: &str) -> &[Item] {
        self.owned.iter().find(|(who, _)| who == pet).map(|(_, bag)| bag.as_slice()).unwrap_or(&[])
    }

    pub fn starter(&self, pet: &str) -> Option<Item> {
        self.starter.iter().find(|(who, _)| who == pet).map(|(_, item)| *item)
    }

    pub fn complete(&self, pet: &str) -> bool {
        catalog().iter().all(|item| self.owns(pet, *item))
    }

    pub fn grant(&mut self, pet: &str, item: Item) -> bool {
        let item = canon(item);
        if item.design == 0 || item.design > item.slot.most() || self.owns(pet, item) {
            return false;
        }
        if let Some((_, bag)) = self.owned.iter_mut().find(|(who, _)| who == pet) {
            bag.push(item);
        } else {
            self.owned.push((pet.to_string(), vec![item]));
        }
        true
    }

    pub fn choose_starter(&mut self, pet: &str, item: Item) -> bool {
        let item = canon(item);
        if self.starter(pet).is_some() || !starter_ok(item) || self.owns(pet, item) {
            return false;
        }
        self.starter.push((pet.to_string(), item));
        self.grant(pet, item);
        true
    }

    pub fn welcome(&mut self, pet: &str, outfit: Outfit) -> Outfit {
        if self.starter(pet).is_none() {
            let worn = Slot::ALL.into_iter().find_map(|slot| {
                let design = outfit.get(slot);
                let item = canon(Item { slot, design });
                (design > 0 && starter_ok(item) && !self.owns(pet, item)).then_some(item)
            });
            if let Some(item) = worn {
                self.choose_starter(pet, item);
            }
        }
        self.keep_worn(true, pet, outfit)
    }

    pub fn keep_worn(&self, gacha: bool, pet: &str, mut outfit: Outfit) -> Outfit {
        if !gacha {
            return outfit;
        }
        for slot in Slot::ALL {
            let design = outfit.get(slot);
            if !self.unlocked(gacha, pet, slot, design) {
                outfit.set(slot, 0);
            }
        }
        outfit
    }

    pub fn can_pull(&self) -> bool {
        self.coins >= PULL_COST
    }

    pub fn pulls_ready(&self) -> u32 {
        self.coins / PULL_COST
    }

    pub fn open(&mut self, pet: &str, seed: u32) -> Option<Pull> {
        if !self.can_pull() {
            return None;
        }
        self.coins -= PULL_COST;
        self.chest = false;
        let pull = draw(self, pet, seed);
        for item in &pull.items {
            self.grant(pet, *item);
        }
        self.coins = self.coins.saturating_add(pull.refund);
        self.grant_next_toy(pet, seed);
        Some(pull)
    }

    pub fn toy_mask(&self, pet: &str) -> u16 {
        self.toys.iter().find(|(who, _)| who == pet).map(|(_, mask)| *mask).unwrap_or(1) | 1
    }

    pub fn owns_toy(&self, pet: &str, kind: u8) -> bool {
        kind == 1
            || (1..=crate::toys::COUNT as u8).contains(&kind) && self.toy_mask(pet) & (1 << (kind - 1)) != 0
    }

    pub fn grant_toy(&mut self, pet: &str, kind: u8) -> bool {
        if !(1..=crate::toys::COUNT as u8).contains(&kind) || self.owns_toy(pet, kind) {
            return false;
        }
        let bit = 1 << (kind - 1);
        if let Some((_, mask)) = self.toys.iter_mut().find(|(who, _)| who == pet) {
            *mask |= bit;
        } else {
            self.toys.push((pet.to_string(), 1 | bit));
        }
        true
    }

    fn grant_next_toy(&mut self, pet: &str, seed: u32) {
        let missing: Vec<u8> =
            (1..=crate::toys::COUNT as u8).filter(|kind| !self.owns_toy(pet, *kind)).collect();
        if missing.is_empty() {
            return;
        }
        let kind = missing[(seed as usize) % missing.len()];
        self.grant_toy(pet, kind);
    }

    pub fn take_bowl(&mut self) -> u32 {
        let n = self.bowl;
        self.bowl = 0;
        self.coins = self.coins.saturating_add(n);
        n
    }

    pub fn add(&mut self, n: u32) {
        self.coins = self.coins.saturating_add(n);
    }

    pub fn parse_owned(text: &str) -> Vec<Item> {
        let mut bag = Vec::new();
        for item in text.split([',', ';']).filter_map(Item::parse) {
            if !bag.contains(&item) {
                bag.push(item);
            }
        }
        bag
    }

    pub fn render_owned(&self, pet: &str) -> String {
        self.bag(pet).iter().map(|item| item.code()).collect::<Vec<_>>().join(",")
    }

    pub fn read_line(&mut self, key: &str, value: &str) -> bool {
        match key {
            "coins" => {
                if let Ok(n) = value.parse() {
                    self.coins = n;
                }
                true
            }
            "bowl" => {
                if let Ok(n) = value.parse() {
                    self.bowl = n;
                }
                true
            }
            "chest" => {
                self.chest = matches!(value, "true" | "yes" | "on" | "1");
                true
            }
            key if key.starts_with("owned.") => {
                let pet = key.trim_start_matches("owned.").to_string();
                let bag = Self::parse_owned(value);
                if bag.is_empty() && !value.trim().is_empty() {
                    return true;
                }
                if let Some(slot) = self.owned.iter_mut().find(|(who, _)| who == &pet) {
                    slot.1 = bag;
                } else {
                    self.owned.push((pet, bag));
                }
                true
            }
            key if key.starts_with("starter.") => {
                let pet = key.trim_start_matches("starter.").to_string();
                if let Some(item) = Item::parse(value).filter(|item| starter_ok(*item))
                    && self.starter(&pet).is_none()
                {
                    self.starter.push((pet.clone(), item));
                    self.grant(&pet, item);
                }
                true
            }
            key if key.starts_with("toys.") => {
                let pet = key.trim_start_matches("toys.").to_string();
                let mut mask = 1u16;
                for part in value.split([',', ';']) {
                    if let Ok(kind) = part.trim().parse::<u8>()
                        && (1..=crate::toys::COUNT as u8).contains(&kind)
                    {
                        mask |= 1 << (kind - 1);
                    }
                }
                if let Some((_, held)) = self.toys.iter_mut().find(|(who, _)| who == &pet) {
                    *held = mask;
                } else {
                    self.toys.push((pet, mask));
                }
                true
            }
            _ => false,
        }
    }

    pub fn write_lines(&self) -> String {
        let mut text = format!("coins = {}\nbowl = {}\nchest = {}\n", self.coins, self.bowl, self.chest);
        for (pet, item) in &self.starter {
            text.push_str(&format!("starter.{pet} = {}\n", item.code()));
        }
        for (pet, bag) in &self.owned {
            let list = bag.iter().map(|item| item.code()).collect::<Vec<_>>().join(",");
            text.push_str(&format!("owned.{pet} = {list}\n"));
        }
        for (pet, mask) in &self.toys {
            let list = (1..=crate::toys::COUNT as u8)
                .filter(|kind| mask & (1 << (kind - 1)) != 0)
                .map(|kind| kind.to_string())
                .collect::<Vec<_>>()
                .join(",");
            text.push_str(&format!("toys.{pet} = {list}\n"));
        }
        text
    }
}

pub fn draw(hoard: &Hoard, pet: &str, seed: u32) -> Pull {
    let mut dice = Dice(seed | 1);
    let mut left: Vec<Item> = catalog().into_iter().filter(|item| !hoard.owns(pet, *item)).collect();
    let want_new = if left.is_empty() {
        0
    } else if left.len() > 6 {
        3.min(left.len()).min(CHEST_ITEMS)
    } else {
        left.len().min(CHEST_ITEMS)
    };
    let mut items = Vec::new();
    let mut fresh = Vec::new();
    for _ in 0..want_new {
        if let Some(item) = pick(&mut dice, &left) {
            left.retain(|other| other != &item);
            items.push(item);
            fresh.push(true);
        }
    }
    let pool = catalog();
    while items.len() < CHEST_ITEMS {
        let item = pick(&mut dice, &pool).unwrap_or(pool[0]);
        let is_new = !hoard.owns(pet, item) && !items.contains(&item);
        items.push(item);
        fresh.push(is_new);
    }
    let dupes = fresh.iter().filter(|new| !**new).count();
    Pull { items, fresh, refund: refund_for(dupes) }
}

fn pick(dice: &mut Dice, pool: &[Item]) -> Option<Item> {
    if pool.is_empty() {
        return None;
    }
    let total: u32 = pool.iter().map(|item| item.rarity().weight()).sum();
    let mut ticket = dice.below(total.max(1));
    for item in pool {
        let w = item.rarity().weight();
        if ticket < w {
            return Some(*item);
        }
        ticket -= w;
    }
    pool.last().copied()
}

pub fn roll_find(seed: u32) -> Find {
    let mut dice = Dice(seed | 1);
    let roll = dice.unit();
    if roll < GEM_CHANCE {
        Find::Gem
    } else if roll < GEM_CHANCE + PILE_CHANCE {
        Find::Pile
    } else {
        Find::Coin
    }
}

pub fn spawn_wait(seed: u32) -> f32 {
    let mut dice = Dice(seed | 1);
    SPAWN_MIN + dice.unit() * (SPAWN_MAX - SPAWN_MIN)
}

pub fn random_outfit(hoard: &Hoard, gacha: bool, pet: &str, seed: u32) -> Outfit {
    random_outfit_after(hoard, gacha, pet, seed, Outfit::NONE)
}

pub fn random_outfit_after(hoard: &Hoard, gacha: bool, pet: &str, seed: u32, previous: Outfit) -> Outfit {
    let mut dice = Dice(seed | 1);
    let mut outfit = Outfit::NONE;
    for slot in Slot::ALL {
        let mut open: Vec<u8> =
            (1..=slot.most()).filter(|design| hoard.unlocked(gacha, pet, slot, *design)).collect();
        if open.len() > 1 {
            open.retain(|design| *design != previous.get(slot));
        }
        if open.is_empty() {
            continue;
        }
        let design = open[dice.below(open.len() as u32) as usize];
        outfit.set(slot, design);
    }
    outfit
}

#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub awake_hours: f32,
    pub asleep_hours: f32,
}

impl Pace {
    pub fn pulls_per_day(self) -> f32 {
        self.awake_hours * 2.0 + self.asleep_hours * 0.5
    }
}

pub fn simulate(pace: Pace, days: u32, seed: u32) -> Sim {
    let mut hoard = Hoard::default();
    let pet = "cat";
    let starter = catalog().into_iter().find(|item| starter_ok(*item)).unwrap();
    hoard.choose_starter(pet, starter);
    let mut dice = Dice(seed | 1);
    let mut day = 0;
    let mut pulls = 0;
    let mut done = None;
    let step = 60.0;
    let day_seconds = (pace.awake_hours + pace.asleep_hours) * 3600.0;
    let awake_seconds = pace.awake_hours * 3600.0;
    let limit = days as f32 * day_seconds;
    let mut t = 0.0;
    let mut wait = spawn_wait(dice.next());
    let mut sleep_bank = 0.0;
    while t < limit {
        let awake = t % day_seconds < awake_seconds;
        if awake {
            wait -= step;
            if wait <= 0.0 {
                hoard.add(roll_find(dice.next()).worth());
                wait = spawn_wait(dice.next());
            }
        } else {
            sleep_bank += sleep_rate() * step;
            let whole = sleep_bank.floor() as u32;
            if whole > 0 {
                hoard.bowl += whole;
                sleep_bank -= whole as f32;
            }
        }
        if hoard.bowl > 0 && awake {
            hoard.take_bowl();
        }
        while hoard.can_pull() {
            hoard.open(pet, dice.next());
            pulls += 1;
            if hoard.complete(pet) {
                done = Some(t / day_seconds);
                break;
            }
        }
        if done.is_some() {
            break;
        }
        t += step;
        day = (t / day_seconds) as u32;
    }
    Sim {
        days: done.unwrap_or(days as f32),
        finished: done.is_some(),
        pulls,
        leftover: hoard.coins,
        owned: hoard.bag(pet).len(),
        day,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sim {
    pub days: f32,
    pub finished: bool,
    pub pulls: u32,
    pub leftover: u32,
    pub owned: usize,
    pub day: u32,
}

pub fn typical() -> Pace {
    Pace { awake_hours: 8.0, asleep_hours: 4.0 }
}

pub fn heavy() -> Pace {
    Pace { awake_hours: 16.0, asleep_hours: 8.0 }
}

pub fn light() -> Pace {
    Pace { awake_hours: 4.0, asleep_hours: 4.0 }
}

struct Dice(u32);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }

    fn below(&mut self, most: u32) -> u32 {
        self.next() % most.max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wardrobe::Slot;

    #[test]
    fn the_first_ten_collars_keep_their_rarity() {
        let kept = [
            Rarity::Common,
            Rarity::Common,
            Rarity::Common,
            Rarity::Common,
            Rarity::Common,
            Rarity::Rare,
            Rarity::Rare,
            Rarity::Rare,
            Rarity::Epic,
            Rarity::Legendary,
        ];
        for (i, rarity) in kept.into_iter().enumerate() {
            assert_eq!(super::rarity(Slot::Collar, i as u8 + 1), rarity);
        }
        assert_eq!(super::rarity(Slot::Collar, 11), Rarity::Rare);
        assert_eq!(super::rarity(Slot::Collar, 12), Rarity::Common);
        assert_eq!(super::rarity(Slot::Collar, 14), Rarity::Epic);
        assert_eq!(super::rarity(Slot::Collar, 20), Rarity::Legendary);
        assert_eq!(Slot::Collar.most(), 21);
        assert_eq!(super::rarity(Slot::Collar, 21), Rarity::Legendary);
        assert_eq!(super::rarity(Slot::CharmLeft, 12), Rarity::Common);
        assert_eq!(super::rarity(Slot::CharmRight, 36), Rarity::Legendary);
        assert_eq!(super::rarity(Slot::Border, 15), Rarity::Legendary);
    }

    #[test]
    fn catalog_follows_the_wardrobe_slots() {
        let items = catalog();
        let expect: usize = Slot::ITEMS.into_iter().map(|slot| slot.most() as usize).sum();
        assert_eq!(items.len(), expect);
        assert!(items.iter().all(|item| item.design >= 1 && item.design <= item.slot.most()));
        assert!(Slot::ITEMS.into_iter().all(|slot| items.iter().any(|item| item.slot == slot)));
        assert_eq!(items.iter().filter(|item| item.slot == Slot::CharmLeft).count(), 36);
        assert!(!items.iter().any(|item| item.slot == Slot::CharmRight));
        assert_eq!(rarity(Slot::Clothes, 1), Rarity::Common);
        assert_eq!(rarity(Slot::Clothes, 11), Rarity::Rare);
        assert_eq!(rarity(Slot::Clothes, 17), Rarity::Epic);
        assert_eq!(rarity(Slot::Clothes, 19), Rarity::Legendary);
        assert_eq!(rarity(Slot::Clothes, 20), Rarity::Legendary);
        assert_eq!(rarity(Slot::Hat, 1), Rarity::Common);
        assert_eq!(rarity(Slot::Hat, 40), Rarity::Legendary);
        assert_eq!(Item::parse("outfit.70").map(|item| item.design), Some(70));
        assert!(Item::parse("outfit.71").is_none());
    }

    #[test]
    fn the_highest_rarity_cannot_be_a_starter() {
        for item in catalog() {
            assert_eq!(starter_ok(item), item.rarity() != Rarity::Legendary, "{}", item.code());
        }
        assert!(catalog().iter().any(|item| item.rarity() == Rarity::Legendary));
        assert!(catalog().iter().any(|item| starter_ok(*item)));
    }

    #[test]
    fn a_chest_holds_three_items_and_refunds_duplicates() {
        let mut hoard = Hoard { coins: PULL_COST, ..Hoard::default() };
        let starter = catalog().into_iter().find(|item| starter_ok(*item)).unwrap();
        hoard.choose_starter("cat", starter);
        let pull = hoard.open("cat", 7).unwrap();
        assert_eq!(pull.items.len(), CHEST_ITEMS);
        assert_eq!(CHEST_ITEMS, 3);
        let dupes = pull.fresh.iter().filter(|new| !**new).count();
        assert_eq!(pull.refund, refund_for(dupes));
        assert!(hoard.coins < PULL_COST + pull.refund + 1);
    }

    #[test]
    fn opening_charges_once_and_needs_the_full_price() {
        let mut hoard = Hoard { coins: PULL_COST - 1, ..Hoard::default() };
        assert!(hoard.open("cat", 1).is_none());
        assert_eq!(hoard.coins, PULL_COST - 1);
        hoard.coins = PULL_COST;
        hoard.chest = true;
        assert!(hoard.open("cat", 2).is_some());
        assert!(!hoard.chest);
        assert!(hoard.coins < PULL_COST);
        assert!(hoard.open("cat", 3).is_none());
        hoard.coins = PULL_COST * 3 + 10;
        assert_eq!(hoard.pulls_ready(), 3);
        hoard.coins = PULL_COST - 1;
        assert_eq!(hoard.pulls_ready(), 0);
    }

    #[test]
    fn pets_keep_separate_collections_and_share_coins() {
        let mut hoard = Hoard { coins: PULL_COST * 2, ..Hoard::default() };
        let items: Vec<_> = catalog().into_iter().filter(|item| starter_ok(*item)).take(2).collect();
        assert!(hoard.choose_starter("cat", items[0]));
        assert!(hoard.choose_starter("fox", items[1]));
        hoard.open("cat", 11);
        assert!(hoard.owns("cat", items[0]));
        assert!(!hoard.owns("fox", items[0]) || items[0] == items[1]);
        assert!(hoard.owns("fox", items[1]));
        assert!(!hoard.owns("cat", items[1]) || items[0] == items[1]);
        let fox_only = hoard.bag("fox").len();
        hoard.open("fox", 12);
        assert!(hoard.bag("fox").len() >= fox_only);
        assert_eq!(hoard.starter("cat"), Some(items[0]));
        assert_eq!(hoard.starter("fox"), Some(items[1]));
    }

    #[test]
    fn a_second_starter_is_refused_and_costs_nothing() {
        let mut hoard = Hoard { coins: 9, ..Hoard::default() };
        let first = catalog().into_iter().find(|item| starter_ok(*item)).unwrap();
        let second = catalog().into_iter().filter(|item| starter_ok(*item)).nth(3).unwrap();
        assert!(hoard.choose_starter("cat", first));
        assert!(!hoard.choose_starter("cat", second));
        assert_eq!(hoard.coins, 9);
        assert!(hoard.owns("cat", first));
        assert!(!hoard.owns("cat", second));
        let legendary = catalog().into_iter().find(|item| item.rarity() == Rarity::Legendary).unwrap();
        let mut other = Hoard::default();
        assert!(!other.choose_starter("cat", legendary));
        let mut owned = Hoard::default();
        assert!(owned.grant("cat", first));
        assert!(!owned.choose_starter("cat", first));
        assert!(owned.starter("cat").is_none());
        let mut outfit = Outfit::NONE;
        outfit.set(first.slot, first.design);
        let kept = owned.welcome("cat", outfit);
        assert_eq!(kept.get(first.slot), first.design);
        assert_ne!(owned.starter("cat"), Some(first));
    }

    #[test]
    fn upgrade_keeps_an_eligible_worn_item_and_drops_the_rest() {
        let mut hoard = Hoard::default();
        let mut outfit = Outfit::NONE;
        let gift = catalog().into_iter().find(|item| starter_ok(*item) && item.slot == Slot::Hat).unwrap();
        let locked = catalog()
            .into_iter()
            .find(|item| item.slot == Slot::Collar && item.rarity() != Rarity::Legendary)
            .unwrap();
        outfit.set(locked.slot, locked.design);
        outfit.set(gift.slot, gift.design);
        let kept = hoard.welcome("cat", outfit);
        assert_eq!(hoard.starter("cat"), Some(locked));
        assert_eq!(kept.get(locked.slot), locked.design);
        assert_eq!(kept.get(gift.slot), 0);
        let legendary = catalog().into_iter().find(|item| item.rarity() == Rarity::Legendary).unwrap();
        let mut shiny = Outfit::NONE;
        shiny.set(legendary.slot, legendary.design);
        let mut fresh = Hoard::default();
        let bare = fresh.welcome("fox", shiny);
        assert_eq!(fresh.starter("fox"), None);
        assert_eq!(bare.get(legendary.slot), 0);
    }

    #[test]
    fn turning_the_mode_off_unlocks_every_item_and_keeps_progress() {
        let mut hoard = Hoard { coins: 40, bowl: 3, ..Hoard::default() };
        let gift = catalog().into_iter().find(|item| starter_ok(*item)).unwrap();
        hoard.choose_starter("cat", gift);
        let locked = catalog().into_iter().find(|item| !hoard.owns("cat", *item)).unwrap();
        assert!(!hoard.unlocked(true, "cat", locked.slot, locked.design));
        assert!(hoard.unlocked(false, "cat", locked.slot, locked.design));
        let text = hoard.write_lines();
        let mut again = Hoard::default();
        for (key, value) in crate::link::pairs(&text) {
            again.read_line(key, value);
        }
        assert_eq!(again.coins, 40);
        assert_eq!(again.bowl, 3);
        assert!(again.owns("cat", gift));
        assert_eq!(again.starter("cat"), Some(gift));
    }

    #[test]
    fn random_outfits_stay_inside_the_unlocked_set() {
        let mut hoard = Hoard::default();
        let gift = catalog().into_iter().find(|item| starter_ok(*item)).unwrap();
        hoard.choose_starter("cat", gift);
        for seed in 1..40 {
            let outfit = random_outfit(&hoard, true, "cat", seed);
            for slot in Slot::ALL {
                let design = outfit.get(slot);
                assert!(hoard.unlocked(true, "cat", slot, design), "{slot:?} {design}");
            }
        }
        let free = random_outfit(&hoard, false, "cat", 3);
        assert!(Slot::ALL.into_iter().any(|slot| free.get(slot) > 0));
    }

    #[test]
    fn random_outfits_change_every_available_category_even_with_the_same_seed() {
        let hoard = Hoard::default();
        let mut previous = Outfit::NONE;
        for seed in [17, 17, 0, u32::MAX, 17, 17] {
            let outfit = random_outfit_after(&hoard, false, "cat", seed, previous);
            for slot in Slot::ALL {
                assert!((1..=slot.most()).contains(&outfit.get(slot)));
                assert_ne!(outfit.get(slot), previous.get(slot));
            }
            previous = outfit;
        }
    }

    #[test]
    fn random_outfits_only_change_categories_with_unlocked_alternatives() {
        let mut hoard = Hoard::default();
        for design in [1, 2, 3] {
            assert!(hoard.grant("cat", Item { slot: Slot::Collar, design }));
        }
        assert!(hoard.grant("cat", Item { slot: Slot::Hat, design: 2 }));
        let mut previous = Outfit::NONE;
        for seed in [1, 1, 2, 3, 1, 1] {
            let outfit = random_outfit_after(&hoard, true, "cat", seed, previous);
            assert!((1..=3).contains(&outfit.collar));
            assert_ne!(outfit.collar, previous.collar);
            assert_eq!(outfit.hat, 2);
            for slot in Slot::ALL {
                assert!(hoard.unlocked(true, "cat", slot, outfit.get(slot)));
                if !matches!(slot, Slot::Collar | Slot::Hat) {
                    assert_eq!(outfit.get(slot), 0);
                }
            }
            previous = outfit;
        }
    }

    #[test]
    fn sleep_pays_a_quarter_of_the_awake_rate() {
        assert!((sleep_rate() - awake_rate() * 0.25).abs() < 1e-6);
        let hour = awake_rate() * 3600.0;
        assert!(hour > 40.0 && hour < 160.0, "{hour}");
        let pulls_awake = hour / PULL_COST as f32;
        assert!((pulls_awake - 2.0).abs() < 0.7, "{pulls_awake}");
        let pulls_asleep = sleep_rate() * 3600.0 / PULL_COST as f32;
        assert!((pulls_asleep - 0.5).abs() < 0.25, "{pulls_asleep}");
    }

    #[test]
    fn typical_heavy_and_light_days_finish_in_about_one_to_four_days() {
        let typical: Vec<_> = (1..8).map(|seed| simulate(typical(), 8, seed * 17)).collect();
        let heavy: Vec<_> = (1..8).map(|seed| simulate(heavy(), 5, seed * 19)).collect();
        let light: Vec<_> = (1..8).map(|seed| simulate(light(), 10, seed * 23)).collect();
        assert!(typical.iter().all(|s| s.finished), "{typical:?}");
        assert!(heavy.iter().all(|s| s.finished), "{heavy:?}");
        assert!(light.iter().all(|s| s.finished), "{light:?}");
        let mean = |runs: &[Sim]| runs.iter().map(|s| s.days).sum::<f32>() / runs.len() as f32;
        let t = mean(&typical);
        let h = mean(&heavy);
        let l = mean(&light);
        assert!((2.0..6.0).contains(&t), "typical {t}");
        assert!((0.8..2.5).contains(&h), "heavy {h}");
        assert!(l < 9.5, "light {l}");
        assert_eq!(catalog().len(), typical[0].owned);
    }

    #[test]
    fn duplicate_protection_still_gives_new_items_near_the_end() {
        let mut hoard = Hoard { coins: PULL_COST, ..Hoard::default() };
        let items = catalog();
        for item in items.iter().take(items.len() - 4) {
            hoard.grant("cat", *item);
        }
        let pull = hoard.open("cat", 99).unwrap();
        assert!(pull.fresh.iter().any(|new| *new));
        assert!(hoard.bag("cat").len() > items.len() - 4);
    }

    #[test]
    fn chests_always_hold_three_items_and_never_lose_the_price() {
        assert_eq!(CHEST_ITEMS, 3);
        assert_eq!(PULL_COST, 50);
        for seed in 1..80 {
            let mut hoard = Hoard { coins: PULL_COST * 2 + 7, ..Hoard::default() };
            let before = hoard.coins;
            let pull = hoard.open("cat", seed).unwrap();
            assert_eq!(pull.items.len(), 3);
            assert_eq!(pull.fresh.len(), 3);
            assert!(pull.items.iter().all(|item| item.design >= 1 && item.design <= item.slot.most()));
            assert!(hoard.coins + PULL_COST >= before);
            assert!(hoard.coins <= before - PULL_COST + pull.refund);
            for item in &pull.items {
                assert!(hoard.owns("cat", *item));
            }
        }
        let mut broke = Hoard { coins: PULL_COST - 1, ..Hoard::default() };
        assert!(broke.open("cat", 3).is_none());
        assert_eq!(broke.coins, PULL_COST - 1);
    }

    #[test]
    fn spoiled_hoard_lines_never_panic_or_invent_items() {
        let mut dice = 0xC0FFEE_u32;
        let seeds = [
            "coins = 12\nbowl = 3\nowned.cat = hat.1,collar.2\nstarter.cat = hat.1\n",
            "coins = NaN\nbowl = -4\nowned.fox = outfit.70,outfit.71,hat.99\n",
            "owned.cat = hat.1,hat.1,collar.21\nstarter.cat = collar.10\n",
        ];
        for i in 0..400 {
            dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut text = seeds[i % seeds.len()].to_string();
            if dice.is_multiple_of(5) {
                text.push_str("coins = 999999999999999999\n");
            }
            if dice.is_multiple_of(7) {
                text = text.replace('1', "x");
            }
            let mut hoard = Hoard::default();
            for (key, value) in crate::link::pairs(&text) {
                let _ = hoard.read_line(key, value);
            }
            assert!(hoard.bag("cat").iter().all(|item| item.design <= item.slot.most()));
            let again = hoard.write_lines();
            let mut copy = Hoard::default();
            for (key, value) in crate::link::pairs(&again) {
                copy.read_line(key, value);
            }
            assert_eq!(copy.coins, hoard.coins);
            assert_eq!(copy.bowl, hoard.bowl);
        }
        let mut hoard = Hoard::default();
        hoard.read_line("owned.cat", "hat.1,hat.1,collar.2");
        assert_eq!(hoard.bag("cat").len(), 2);
        hoard.coins = 40;
        hoard.read_line("coins", "nope");
        assert_eq!(hoard.coins, 40);
    }

    #[test]
    fn catalog_indices_and_rarities_stay_stable_after_the_wardrobe_grew() {
        assert_eq!(Slot::Collar.most(), 21);
        assert_eq!(Slot::CharmLeft.most(), 36);
        assert_eq!(Slot::CharmRight.most(), 36);
        assert_eq!(Slot::Hat.most(), 41);
        assert_eq!(Slot::Clothes.most(), 70);
        assert_eq!(Slot::Extra.most(), 11);
        assert_eq!(Slot::Border.most(), 15);
        for item in catalog() {
            assert_eq!(Item::parse(&item.code()), Some(item));
            assert_eq!(item.name(), Outfit::names(item.slot)[item.design as usize - 1]);
            let _ = item.rarity();
        }
        assert!(Item::parse("hat.42").is_none());
        assert!(Item::parse("outfit.0").is_none());
        let outfit = Outfit::parse("21.11.25.41.70.11.15");
        assert_eq!(outfit.code(), "21.11.25.41.70.11.15");
        assert_eq!(Outfit::parse("99.99.99.99.99.99.99").collar, 21);
        assert_eq!(Item::parse("tag.3"), Some(Item { slot: Slot::CharmLeft, design: 14 }));
        assert_eq!(Item::parse("charm-right.4"), Some(Item { slot: Slot::CharmLeft, design: 4 }));
        assert!(Item::parse("tag.nope").is_none());
        assert!(Item::parse("charm.99").is_none());
        assert!(Hoard::parse_owned("tag.1,??? ,charm.2,tag.bad").len() == 2);
    }
}
