use pitterpat_core::link::{Address, IDLE_MINUTES, MARK, PROTOCOL, Version, pairs, query};

pub const NAPS: [(&str, f32); 5] =
    [("10 sec", 10.0), ("25 sec", 25.0), ("1 min", 60.0), ("5 min", 300.0), ("1 hour", 3600.0)];
pub const FRAMES: [(&str, f32); 4] = [("30", 30.0), ("60", 60.0), ("120", 120.0), ("240", 240.0)];
pub const IDLE: f64 = IDLE_MINUTES as f64 * 60_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Trying,
    Direct,
    OneWay,
    Lost,
}

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub address: Address,
    told: Pairs,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pairs(Vec<(String, String)>);

impl Pairs {
    pub fn put(&mut self, key: &str, value: &str) {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(known) => known.1 = value.into(),
            None => self.0.push((key.into(), value.into())),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| &v[..])
    }

    pub fn take(&mut self) -> Pairs {
        std::mem::take(self)
    }

    pub fn render(&self) -> String {
        query(self.0.iter().map(|(k, v)| (&k[..], &v[..])))
    }
}

impl App {
    pub fn parse(hash: &str) -> Option<App> {
        let hash = hash.trim_start_matches('#');
        let address = pairs(hash).find(|(key, _)| *key == MARK)?.1;
        let mut app = App { address: Address::parse(address)?, told: Pairs::default() };
        app.hear(hash);
        Some(app)
    }

    pub fn render(&self) -> String {
        format!("{MARK}={}&{}", self.address, self.told.render())
    }

    pub fn hear(&mut self, state: &str) {
        pairs(state).filter(|(key, _)| *key != MARK).for_each(|(key, value)| {
            self.told.put(key, &pitterpat_core::link::plain(state, value));
        });
    }

    pub fn get(&self, key: &str) -> &str {
        self.told.get(key).unwrap_or_default()
    }

    pub fn knows(&self, key: &str) -> bool {
        self.told.get(key).is_some()
    }

    pub fn is_on(&self, key: &str) -> bool {
        self.get(key) == "true"
    }

    pub fn version(&self) -> Version {
        Version::parse(self.get("version")).unwrap_or_default()
    }

    pub fn is_busy(&self) -> bool {
        self.get("looked") == "looking" || self.get("update") == "working"
    }
}

pub fn status(reach: Reach) -> &'static str {
    match reach {
        Reach::Trying => {
            "Connecting to Pitterpat on this computer. If your browser asks about your local network or apps on this device, choose Allow."
        }
        Reach::Direct => "Connected. Every change shows on your desktop straight away.",
        Reach::OneWay => {
            "Your changes reach the desktop, but this browser won’t let the page hear back. If it asked about your local network, allow that and try again. If it says it can’t connect, go back and choose Settings… from the tray again."
        }
        Reach::Lost => {
            "Closed after 5 minutes of inactivity to save resources. Reopen settings from the tray icon."
        }
    }
}

pub fn news(app: &App, refused: bool, site: Version) -> String {
    let mine = app.version();
    let older = app.address.protocol < PROTOCOL || mine < site;
    if refused {
        return format!("Your Pitterpat {mine} doesn’t know that one yet.");
    }
    if older {
        return format!("This page is newer than your Pitterpat {mine}, so a few things may be missing.");
    }
    if app.address.protocol > PROTOCOL {
        return format!("Your Pitterpat {mine} is newer than this page. Reload the page to see everything.");
    }
    format!("You have Pitterpat {mine}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "#app=1.5123.00112233445566778899aabbccddeeff&version=0.2.0&speed=1.5&sound=true";
    const HERE: Version = Version([0, 2, 0]);

    fn app(more: &str) -> App {
        App::parse(&format!("{HASH}&{more}")).unwrap()
    }

    #[test]
    fn an_app_is_only_found_in_an_address_that_has_one() {
        for hash in ["", "#", "#cat.ginger", "#app=1.2.3", "#install", "#app="] {
            assert_eq!(App::parse(hash), None, "{hash}");
        }
        let app = app("");
        assert!(app.is_on("sound") && app.get("speed") == "1.5" && !app.is_on("paused"));
        assert_eq!(App::parse(&app.render()), Some(app));
        let named = App::parse("#app=1.5123.00112233445566778899aabbccddeeff&name=Tom %26 Jerry").unwrap();
        assert_eq!(named.get("name"), "Tom & Jerry");
    }

    #[test]
    fn nobody_can_send_the_page_to_another_app_later() {
        let mut app = app("");
        let before = app.address.clone();
        app.hear("app = 1.80.ffffffffffffffffffffffffffffffff\nspeed = 2\n");
        assert!(app.address == before && app.get("speed") == "2");
    }

    #[test]
    fn an_older_app_is_explained_and_never_offered_an_update() {
        let mut old = app("looked=not-yet&update=none");
        assert!(news(&old, false, HERE).contains("You have Pitterpat"));
        assert!(news(&old, false, Version([0, 3, 0])).contains("newer than your Pitterpat"));
        old.address.protocol = PROTOCOL - 1;
        let text = news(&old, false, HERE);
        assert!(text.contains("newer than your Pitterpat"));
    }

    #[test]
    fn a_look_the_app_does_not_know_is_explained() {
        let text = news(&app("looked=not-yet"), true, HERE);
        assert!(text.contains("doesn’t know"));
        let text = news(&app(""), false, HERE);
        assert!(text.contains("You have Pitterpat"));
    }
}
