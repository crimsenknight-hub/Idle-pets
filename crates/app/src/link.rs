use crate::menu::Order;
use crate::platform;
use crate::settings::Settings;
use crate::stage::FILMS;
use pitterpat_core::link::{Address, CHANGEABLE, HIDE, MARK, PROTOCOL, Version, pairs, query, slug};
use pitterpat_core::moves::Mood;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

include!(concat!(env!("OUT_DIR"), "/page_files.rs"));

const IDLE: Duration = Duration::from_secs(5 * 60);
const PATIENCE: Duration = Duration::from_secs(2);
const SEND: Duration = Duration::from_secs(10);
const MOST_VISITORS: usize = 8;
const MOST_HEAD: usize = 16 * 1024;
const MOST_HEADERS: usize = 64;
const MOST_BODY: usize = 2048;
const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; style-src 'self'; font-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'";

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Change(String),
    Do(Order),
}

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub settings: Settings,
    pub starts: bool,
    pub cursors: bool,
}

impl Status {
    fn render(&self) -> String {
        let settings = self.settings.render();
        let mut out: String = allowed(&settings).into_iter().map(|(k, v)| format!("{k} = {v}\n")).collect();
        for (key, value) in [
            ("protocol", PROTOCOL.to_string()),
            ("version", Version::running().to_string()),
            ("system", std::env::consts::OS.into()),
            ("cursors", self.cursors.to_string()),
            ("starts", self.starts.to_string()),
        ] {
            out += &format!("{key} = {value}\n");
        }
        let pet = self.settings.look.species.id();
        out += &format!("gacha = {}\n", self.settings.gacha);
        out += &format!("coins = {}\n", self.settings.hoard.coins);
        out += &format!("bowl = {}\n", self.settings.hoard.bowl);
        out += &format!("owned = {}\n", self.settings.hoard.render_owned(pet));
        out += &format!("toys = {}\n", self.settings.hoard.toy_mask(pet));
        out += &format!(
            "starter = {}\n",
            self.settings.hoard.starter(pet).map(|item| item.code()).unwrap_or_default()
        );
        out += &format!("complete = {}\n", self.settings.hoard.complete(pet));
        out += &format!("pull = {}\n", self.settings.hoard.can_pull());
        out += &format!("hunger = {:.3}\n", self.settings.needs.hunger);
        out += &format!("thirst = {:.3}\n", self.settings.needs.thirst);
        out += &format!("energy = {:.3}\n", self.settings.needs.energy);
        out
    }
}

fn allowed(text: &str) -> Vec<(String, String)> {
    pairs(text)
        .filter(|(key, _)| CHANGEABLE.contains(key) && (FILMS || *key != "obs"))
        .map(|(key, value)| (key.to_string(), pitterpat_core::link::plain(text, value).into_owned()))
        .collect()
}

struct Room {
    address: Address,
    origin: String,
    status: Mutex<Status>,
    used: Mutex<Instant>,
    closed: AtomicBool,
    visitors: AtomicUsize,
    wishes: Sender<Wish>,
}

pub struct Link {
    room: Arc<Room>,
    heard: Receiver<Wish>,
    server: Option<std::thread::JoinHandle<()>>,
}

impl Link {
    pub fn open(status: Status) -> io::Result<Link> {
        let mut secret = [0; 16];
        platform::random(&mut secret)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let address = Address::new(listener.local_addr()?.port(), secret);
        Ok(Link::listen(listener, address, status))
    }

    fn listen(listener: TcpListener, address: Address, status: Status) -> Link {
        let (wishes, heard) = channel();
        let origin = format!("http://{}", address.host());
        let room = Arc::new(Room {
            address,
            origin,
            status: Mutex::new(status),
            used: Mutex::new(Instant::now()),
            closed: AtomicBool::new(false),
            visitors: AtomicUsize::new(0),
            wishes,
        });
        let shared = room.clone();
        let server = std::thread::spawn(move || receive(&listener, &shared));
        Link { room, heard, server: Some(server) }
    }

    pub fn page(&self) -> String {
        let state = lock(&self.room.status).render();
        format!(
            "http://{}/{}/#{MARK}={}&{}",
            self.room.address.host(),
            self.room.address.token,
            self.room.address,
            query(pairs(&state))
        )
    }

    pub fn wishes(&self) -> impl Iterator<Item = Wish> + '_ {
        self.heard.try_iter()
    }

    pub fn tell(&self, status: Status) {
        *lock(&self.room.status) = status;
    }

    pub fn idle(&self) -> bool {
        lock(&self.room.used).elapsed() > IDLE
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.room.closed.store(true, Ordering::SeqCst);
        let here = SocketAddr::from((Ipv4Addr::LOCALHOST, self.room.address.port));
        let _ = TcpStream::connect_timeout(&here, PATIENCE);
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
        let began = Instant::now();
        while self.room.visitors.load(Ordering::SeqCst) > 0 && began.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn receive(listener: &TcpListener, room: &Arc<Room>) {
    while let Ok((stream, from)) = listener.accept() {
        if room.closed.load(Ordering::SeqCst) {
            return;
        }
        if !from.ip().is_loopback() {
            continue;
        }
        if room.visitors.fetch_add(1, Ordering::SeqCst) >= MOST_VISITORS {
            room.visitors.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let room = room.clone();
        std::thread::spawn(move || {
            let _ = serve(stream, &room);
            room.visitors.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

fn serve(mut stream: TcpStream, room: &Room) -> io::Result<()> {
    stream.set_write_timeout(Some(SEND))?;
    let Some(request) = Request::read(&mut stream) else {
        return stream.shutdown(Shutdown::Both);
    };
    let reply = room.answer(&request);
    stream.write_all(&reply.render(&room.origin))?;
    stream.shutdown(Shutdown::Write)
}

struct Request {
    method: String,
    path: String,
    query: String,
    hosts: Vec<String>,
    origins: Vec<String>,
    body: String,
}

impl Request {
    fn read(stream: &mut TcpStream) -> Option<Request> {
        let until = Instant::now() + PATIENCE;
        let mut seen = Vec::new();
        let head_end = loop {
            if let Some(at) = seen.windows(4).position(|w| w == b"\r\n\r\n") {
                break at;
            }
            if seen.len() > MOST_HEAD {
                return None;
            }
            more(stream, &mut seen, until)?;
        };
        let head = std::str::from_utf8(&seen[..head_end]).ok().filter(|h| h.len() <= MOST_HEAD)?;
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, target, version) = (first.next()?, first.next()?, first.next()?);
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let headers: Vec<(&str, &str)> =
            lines.map(|l| l.split_once(':').map(|(k, v)| (k, v.trim()))).collect::<Option<_>>()?;
        let named = |name: &str| -> Vec<String> {
            let same = headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name));
            same.map(|(_, v)| v.to_string()).collect()
        };
        let sound = version.starts_with("HTTP/1.")
            && first.next().is_none()
            && headers.len() <= MOST_HEADERS
            && named("transfer-encoding").is_empty();
        let length = match named("content-length").as_slice() {
            [] => 0,
            [one] => one.parse().ok()?,
            _ => return None,
        };
        if !sound || length > MOST_BODY {
            return None;
        }
        let mut request = Request {
            method: method.into(),
            path: path.into(),
            query: query.into(),
            hosts: named("host"),
            origins: named("origin"),
            body: String::new(),
        };
        let body_at = head_end + 4;
        while seen.len() < body_at + length {
            more(stream, &mut seen, until)?;
        }
        request.body = String::from_utf8(seen[body_at..body_at + length].to_vec()).ok()?;
        Some(request)
    }
}

fn more(stream: &mut TcpStream, seen: &mut Vec<u8>, until: Instant) -> Option<()> {
    let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
    stream.set_read_timeout(Some(left)).ok()?;
    let mut part = [0; 2048];
    let count = stream.read(&mut part).ok().filter(|n| *n > 0)?;
    seen.extend_from_slice(&part[..count]);
    Some(())
}

struct Reply {
    status: &'static str,
    kind: &'static str,
    body: Vec<u8>,
    welcome: bool,
    page: bool,
}

const FORBIDDEN: Reply = Reply {
    status: "403 Forbidden",
    kind: "text/plain; charset=utf-8",
    body: Vec::new(),
    welcome: false,
    page: false,
};
const NOTHING_HERE: Reply = Reply {
    status: "404 Not Found",
    kind: "text/plain; charset=utf-8",
    body: Vec::new(),
    welcome: false,
    page: false,
};
const STAY_ON_THE_PAGE: Reply = Reply {
    status: "204 No Content",
    kind: "text/plain; charset=utf-8",
    body: Vec::new(),
    welcome: true,
    page: false,
};

impl Reply {
    fn text(status: &'static str, body: String) -> Reply {
        Reply {
            status,
            kind: "text/plain; charset=utf-8",
            body: body.into_bytes(),
            welcome: true,
            page: false,
        }
    }

    fn render(&self, origin: &str) -> Vec<u8> {
        let mut head =
            format!("HTTP/1.1 {}\r\nConnection: close\r\nCache-Control: no-store\r\n", self.status);
        if self.welcome {
            head += &format!(
                "Access-Control-Allow-Origin: {origin}\r\n\
                 Access-Control-Allow-Methods: GET, POST\r\n\
                 Access-Control-Allow-Headers: Content-Type\r\n\
                 Vary: Origin\r\n"
            );
        }
        if self.page {
            head += &format!("Content-Security-Policy: {POLICY}\r\n");
        }
        if !self.status.starts_with("204") {
            head += &format!(
                "Content-Type: {}\r\n\
                 X-Content-Type-Options: nosniff\r\n\
                 Content-Length: {}\r\n",
                self.kind,
                self.body.len()
            );
        }
        let mut out = format!("{head}\r\n").into_bytes();
        out.extend_from_slice(&self.body);
        out
    }
}

impl Room {
    fn answer(&self, r: &Request) -> Reply {
        let right_place = matches!(&r.hosts[..], [host] if *host == self.address.host());
        let right_site = match &r.origins[..] {
            [] => r.method != "POST",
            [origin] => origin == &self.origin,
            _ => false,
        };
        if !right_place || !right_site {
            return FORBIDDEN;
        }
        let Some(rest) = r.path.strip_prefix('/').and_then(|path| path.strip_prefix(&self.address.token))
        else {
            return NOTHING_HERE;
        };
        if !same_secret(
            r.path.trim_start_matches('/').split('/').next().unwrap_or_default(),
            &self.address.token,
        ) {
            return NOTHING_HERE;
        }
        let file = rest.strip_prefix('/').unwrap_or(rest);
        if file.is_empty() || file == "index.html" || !matches!(file, "state" | "set" | "do") {
            return self.asset(r, file);
        }
        if file != "state" {
            *lock(&self.used) = Instant::now();
        }
        let state = || Reply::text("200 OK", lock(&self.status).render());
        match (r.method.as_str(), file) {
            ("OPTIONS", _) if !r.origins.is_empty() => STAY_ON_THE_PAGE,
            ("GET", "state") => state(),
            ("POST", "set") => {
                self.change(&r.body);
                state()
            }
            ("GET", "set") => {
                self.change(&r.query);
                STAY_ON_THE_PAGE
            }
            ("POST", "do") => {
                self.act(&r.body);
                STAY_ON_THE_PAGE
            }
            ("GET", "do") => {
                self.act(&r.query);
                STAY_ON_THE_PAGE
            }
            _ => NOTHING_HERE,
        }
    }

    fn asset(&self, r: &Request, file: &str) -> Reply {
        if r.method != "GET" && r.method != "OPTIONS" {
            return NOTHING_HERE;
        }
        let name = if file.is_empty() { "index.html" } else { file };
        if name.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
            return NOTHING_HERE;
        }
        let Some((kind, bytes)) = page_file(name) else {
            return NOTHING_HERE;
        };
        if name == "index.html" {
            *lock(&self.used) = Instant::now();
        }
        if r.method == "OPTIONS" {
            return if r.origins.is_empty() { NOTHING_HERE } else { STAY_ON_THE_PAGE };
        }
        Reply {
            status: "200 OK",
            kind,
            body: bytes.to_vec(),
            welcome: !r.origins.is_empty(),
            page: name.ends_with(".html"),
        }
    }

    fn change(&self, text: &str) {
        let allowed = allowed(text);
        let change = query(allowed.iter().map(|(key, value)| (key.as_str(), value.as_str())));
        if !change.is_empty() {
            let mut status = lock(&self.status);
            status.settings = status.settings.with(&change);
            let _ = self.wishes.send(Wish::Change(change));
        }
    }

    fn act(&self, text: &str) {
        if pairs(text).any(|(key, _)| key == "close") {
            if let Some(ago) = Instant::now().checked_sub(IDLE + Duration::from_secs(1)) {
                *lock(&self.used) = ago;
            }
            return;
        }
        if pairs(text).any(|(key, _)| key == "active") {
            *lock(&self.used) = Instant::now();
            return;
        }
        let species = lock(&self.status).settings.look.species;
        let trick = |name: &str| match name {
            HIDE => Some(Mood::Hide),
            _ => species.habits().moves.iter().find(|m| slug(m.label) == name).map(|m| m.mood),
        };
        let order = pairs(text).find_map(|(key, raw)| {
            let value = pitterpat_core::link::plain(text, raw);
            match (key, value.as_ref()) {
                ("perform", name) => trick(name).map(Order::Perform),
                ("starts", "true") => Some(Order::StartWithComputer(true)),
                ("starts", "false") => Some(Order::StartWithComputer(false)),
                ("pull", _) => Some(Order::Pull),
                ("starter", "ask") => Some(Order::Starter),
                ("bath", _) => Some(Order::Bathe),
                _ => None,
            }
        });
        if let Some(order) = order {
            let _ = self.wishes.send(Wish::Do(order));
        }
    }
}

fn same_secret(given: &str, ours: &str) -> bool {
    let differing =
        given.bytes().zip(ours.bytes()).fold(0, |all, (a, b)| std::hint::black_box(all | (a ^ b)));
    given.len() == ours.len() && differing == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::animals::Species;
    use pitterpat_core::look::Look;

    fn link() -> Link {
        Link::open(Status::default()).unwrap()
    }

    fn send(link: &Link, raw: &str) -> Vec<u8> {
        let mut stream = TcpStream::connect(link.room.address.host()).unwrap();
        stream.set_read_timeout(Some(PATIENCE * 3)).unwrap();
        let _ = stream.write_all(raw.as_bytes());
        let mut reply = Vec::new();
        let _ = stream.read_to_end(&mut reply);
        reply
    }

    fn text(reply: &[u8]) -> String {
        String::from_utf8_lossy(reply).into_owned()
    }

    fn ask(link: &Link, method: &str, to: &str, headers: &str, body: &str) -> String {
        let (host, token) = (link.room.address.host(), &link.room.address.token);
        let length = body.len();
        text(&send(
            link,
            &format!(
                "{method} /{token}/{to} HTTP/1.1\r\nHost: {host}\r\n{headers}Content-Length: {length}\r\n\r\n{body}"
            ),
        ))
    }

    fn from_ours(link: &Link) -> String {
        format!("Origin: {}\r\n", link.room.origin)
    }

    fn is_refused(reply: &str, status: &str) -> bool {
        reply.starts_with(&format!("HTTP/1.1 {status} "))
            && reply.ends_with("\r\n\r\n")
            && !reply.contains("Access-Control")
    }

    #[test]
    fn our_page_reads_the_state_and_changes_it() {
        let link = link();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(state.starts_with("HTTP/1.1 200 "), "{state}");
        assert!(state.contains(&format!("Access-Control-Allow-Origin: {}\r\n", link.room.origin)));
        for line in ["speed = 1\n", "protocol = 1\n", "starts = false\n"] {
            assert!(state.contains(line), "{line} is missing from {state}");
        }
        assert!(!state.contains("update") && !state.contains("looked") && !state.contains("offered"));
        let changed = ask(&link, "POST", "set", &from_ours(&link), "speed = 1.5\nlook = fox.arctic");
        assert!(changed.contains("speed = 1.5\n") && changed.contains("look = fox.arctic."), "{changed}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("speed=1.5&look=fox.arctic".into())]);
        let dressed = ask(&link, "POST", "set", &from_ours(&link), "outfit = 1.2.3.20.5");
        assert!(dressed.contains("outfit = 1.2.3.20.5.0.0\n"), "{dressed}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("outfit=1.2.3.20.5".into())]);
        let named = ask(&link, "POST", "set", &from_ours(&link), "name = Tom & Jerry\n");
        assert!(named.contains("name = Tom & Jerry\n"), "{named}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("name=Tom %26 Jerry".into())]);
        let queried = ask(&link, "GET", "set?name=Tom%20%26%20Jerry", "", "");
        assert!(queried.starts_with("HTTP/1.1 204 "), "{queried}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("name=Tom %26 Jerry".into())]);
        let mut kept = Settings {
            home: Some((12.0, 34.0)),
            food: Some((10.0, 40.0)),
            water: Some((20.0, 40.0)),
            ..Settings::default()
        };
        kept.remember_name("mainecoon", "Mochi");
        kept.outfits.push(("wolf".into(), pitterpat_core::wardrobe::Outfit::parse("1.0.0.0.0.0")));
        link.tell(Status { settings: kept.clone(), ..Status::default() });
        let after =
            ask(&link, "POST", "set", &from_ours(&link), "outfit = 2.0.0.0.0.0\nname = Pip\nroam = true");
        assert!(after.contains("outfit = 2.0.0.0.0.0.0\n") && after.contains("name = Pip\n"), "{after}");
        assert!(after.contains("roam = follow\n"), "{after}");
        let status = lock(&link.room.status).settings.clone();
        assert_eq!(status.home, kept.home);
        assert_eq!(status.food, kept.food);
        assert_eq!(status.water, kept.water);
        assert_eq!(status.name, "Pip");
        assert_eq!(
            status.outfits.iter().find(|(id, _)| id == "wolf").map(|(_, o)| o.code()),
            Some("1.0.0.0.0.0.0".into())
        );
    }

    #[test]
    fn exactly_fifty_coins_marks_a_chest_ready() {
        let mut status = Status::default();
        status.settings.hoard.coins = 50;
        let link = Link::open(status).unwrap();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(state.contains("coins = 50\n"), "{state}");
        assert!(state.contains("pull = true\n"), "{state}");
        let mut status = Status::default();
        status.settings.hoard.coins = 49;
        let link = Link::open(status).unwrap();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(state.contains("coins = 49\n"), "{state}");
        assert!(state.contains("pull = false\n"), "{state}");
    }

    #[test]
    fn values_are_kept_within_bounds_and_unknown_keys_go_nowhere() {
        let link = link();
        let odd =
            "speed = 900\nmax_fps = -4\nlook = ../../secrets\noffered = 9.9.9\nrun = rm\nupdates = true\n";
        let state = ask(&link, "POST", "set", &from_ours(&link), odd);
        assert!(state.contains("speed = 2\n") && state.contains("max_fps = 10\n"), "{state}");
        assert!(state.contains(&format!("look = {}\n", Look::default().code())));
        let heard: Vec<_> = link.wishes().collect();
        assert_eq!(heard, [Wish::Change("speed=900&max_fps=-4&look=../../secrets".into())]);
        ask(&link, "POST", "set", &from_ours(&link), "offered = 9.9.9\nupdates = true");
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn obs_mode_reaches_the_page_only_where_it_works() {
        let link = link();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert_eq!(state.contains("obs = false\n"), FILMS, "{state}");
        ask(&link, "POST", "set", &from_ours(&link), "obs = true");
        let wanted = FILMS.then(|| Wish::Change("obs=true".into()));
        assert_eq!(link.wishes().collect::<Vec<_>>(), Vec::from_iter(wanted));
    }

    #[test]
    fn care_tools_and_bath_reach_the_app() {
        let link = link();
        let state = ask(&link, "POST", "set", &from_ours(&link), "tool = brush");
        assert!(state.contains("tool = brush\n"), "{state}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("tool=brush".into())]);
        ask(&link, "POST", "do", &from_ours(&link), "bath = now");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Do(Order::Bathe)]);
    }

    #[test]
    fn a_plain_link_works_and_leaves_the_page_where_it_is() {
        let link = link();
        let reply = ask(&link, "GET", "set?speed=0.5&sound=true", "", "");
        assert!(reply.starts_with("HTTP/1.1 204 "), "{reply}");
        let reply = ask(&link, "GET", "do?starts=true", "", "");
        assert!(reply.starts_with("HTTP/1.1 204 "), "{reply}");
        let heard: Vec<_> = link.wishes().collect();
        let starts = Wish::Do(Order::StartWithComputer(true));
        assert_eq!(heard, [Wish::Change("speed=0.5&sound=true".into()), starts]);
    }

    #[test]
    fn it_performs_every_trick_of_its_animal_and_no_others() {
        let link = link();
        for species in Species::ALL {
            let look = Look { species, coat: 0, ..Look::default() };
            link.tell(Status { settings: Settings { look, ..Settings::default() }, ..Status::default() });
            for m in species.habits().moves {
                ask(&link, "POST", "do", &from_ours(&link), &format!("perform = {}", slug(m.label)));
                assert_eq!(link.wishes().last(), Some(Wish::Do(Order::Perform(m.mood))), "{}", m.label);
            }
        }
        for junk in [
            "perform = explode",
            "perform",
            "update = later",
            "look_for_update = now",
            "quit = now",
            "starts = maybe",
            "",
        ] {
            ask(&link, "POST", "do", &from_ours(&link), junk);
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn browsers_may_ask_first_but_only_for_our_page() {
        let link = link();
        let asking = "Access-Control-Request-Method: POST\r\n";
        let reply = ask(&link, "OPTIONS", "set", &(from_ours(&link) + asking), "");
        assert!(reply.starts_with("HTTP/1.1 204 "), "{reply}");
        let reply = ask(&link, "OPTIONS", "set", &format!("Origin: https://evil.example\r\n{asking}"), "");
        assert!(is_refused(&reply, "403"), "{reply}");
        assert!(is_refused(&ask(&link, "OPTIONS", "set", asking, ""), "404"));
    }

    #[test]
    fn other_websites_are_turned_away_even_with_the_token() {
        let link = link();
        let twice = format!("Origin: {}\r\nOrigin: {}\r\n", link.room.origin, link.room.origin);
        for headers in [
            "Origin: https://evil.example\r\n".to_string(),
            "Origin: null\r\n".into(),
            "Origin: http://pets.example\r\n".into(),
            "Origin: https://rephlexzero.github.io\r\n".into(),
            "Origin:\r\n".into(),
            twice,
        ] {
            for (method, to) in [("GET", "state"), ("POST", "set"), ("GET", "set?speed=2"), ("POST", "do")] {
                let reply = ask(&link, method, to, &headers, "speed = 2");
                assert!(is_refused(&reply, "403"), "{headers} {method} {to}: {reply}");
            }
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn another_name_for_this_computer_is_turned_away() {
        let link = link();
        let Address { port, token, .. } = &link.room.address;
        let right = format!("Host: 127.0.0.1:{port}\r\n");
        for hosts in [
            String::new(),
            format!("Host: localhost:{port}\r\n"),
            format!("Host: evil.example:{port}\r\n"),
            "Host: 127.0.0.1\r\n".into(),
            format!("{right}Host: evil.example\r\n"),
        ] {
            let reply = text(&send(&link, &format!("GET /{token}/state HTTP/1.1\r\n{hosts}\r\n")));
            assert!(is_refused(&reply, "403"), "{hosts}: {reply}");
        }
        let reply = text(&send(&link, &format!("GET /{token}/state HTTP/1.1\r\n{right}\r\n")));
        assert!(reply.starts_with("HTTP/1.1 200 "));
    }

    #[test]
    fn nothing_happens_without_the_token() {
        let link = link();
        let (host, token) = (link.room.address.host(), link.room.address.token.clone());
        let mut close = token.clone().into_bytes();
        close[31] ^= 1;
        let close = String::from_utf8(close).unwrap();
        for path in [
            "/".into(),
            "/state".into(),
            "//state".into(),
            format!("/{close}/state"),
            format!("/{}/state", &token[..31]),
            format!("/{token}0/state"),
            format!("/{token}/settings.conf"),
            format!("/{token}/../state"),
            format!("/{token}/state/"),
            format!("x/{token}/state"),
        ] {
            let reply = text(&send(&link, &format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n")));
            assert!(is_refused(&reply, "404"), "{path}: {reply}");
        }
        for (method, to) in [("PUT", "set"), ("DELETE", "state"), ("POST", "state"), ("get", "state")] {
            assert!(is_refused(&ask(&link, method, to, &from_ours(&link), ""), "404"), "{method} {to}");
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn oversized_and_muddled_requests_are_dropped() {
        let link = link();
        let (host, token) = (link.room.address.host(), link.room.address.token.clone());
        let start = format!("POST /{token}/set HTTP/1.1\r\nHost: {host}\r\n");
        for raw in [
            format!("{start}X: {}\r\n\r\n", "x".repeat(MOST_HEAD)),
            format!("{start}{}\r\n", "X: y\r\n".repeat(MOST_HEADERS)),
            format!("{start}Content-Length: {}\r\n\r\nspeed = 2", MOST_BODY + 1),
            format!("{start}Content-Length: 9\r\nContent-Length: 9\r\n\r\nspeed = 2"),
            format!("{start}Content-Length: -9\r\n\r\nspeed = 2"),
            format!("{start}Transfer-Encoding: chunked\r\n\r\n9\r\nspeed = 2\r\n0\r\n\r\n"),
            format!("{start}no colon here\r\n\r\n"),
            "GET\r\n\r\n".into(),
            "\r\n\r\n".into(),
        ] {
            assert_eq!(send(&link, &raw), Vec::<u8>::new(), "{}", raw.chars().take(200).collect::<String>());
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn a_silent_or_dripping_client_holds_nobody_up_and_is_let_go() {
        let link = link();
        let host = link.room.address.host();
        let silent = TcpStream::connect(&host).unwrap();
        let mut dripping = TcpStream::connect(&host).unwrap();
        let began = Instant::now();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(state.starts_with("HTTP/1.1 200 ") && began.elapsed() < PATIENCE / 2);
        while began.elapsed() < PATIENCE * 2 && dripping.write_all(b"x").is_ok() {
            std::thread::sleep(PATIENCE / 20);
        }
        assert!(began.elapsed() < PATIENCE * 2, "a client that never finishes is still connected");
        silent.set_read_timeout(Some(PATIENCE)).unwrap();
        assert!(matches!((&silent).read(&mut [0; 8]), Ok(0) | Err(_)));
        assert!(began.elapsed() < PATIENCE * 2);
    }

    #[test]
    fn a_crowd_of_silent_clients_is_kept_small() {
        let link = link();
        let host = link.room.address.host();
        let crowd: Vec<_> = (0..MOST_VISITORS * 3).map(|_| TcpStream::connect(&host).unwrap()).collect();
        let begun = Instant::now();
        while link.room.visitors.load(Ordering::SeqCst) < MOST_VISITORS && begun.elapsed() < PATIENCE {
            std::thread::yield_now();
        }
        assert_eq!(link.room.visitors.load(Ordering::SeqCst), MOST_VISITORS);
        drop(crowd);
        while !ask(&link, "GET", "state", "", "").starts_with("HTTP/1.1 200 ") {
            assert!(begun.elapsed() < PATIENCE * 3, "nobody gets in after a crowd");
        }
    }

    #[test]
    fn only_our_page_keeps_it_open_and_closing_it_frees_the_port() {
        let link = link();
        let long_ago = Instant::now().checked_sub(IDLE * 2).unwrap();
        *lock(&link.room.used) = long_ago;
        let host = link.room.address.host();
        send(&link, &format!("GET /state HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        ask(&link, "GET", "state", "Origin: https://evil.example\r\n", "");
        assert!(link.idle());
        ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(link.idle());
        ask(&link, "POST", "do", &from_ours(&link), "active=1");
        assert!(!link.idle());
        *lock(&link.room.used) = Instant::now().checked_sub(IDLE + Duration::from_secs(1)).unwrap();
        ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(link.idle());
        ask(&link, "POST", "do", &from_ours(&link), "active=1");
        assert!(!link.idle());
        ask(&link, "POST", "do", &from_ours(&link), "close=1");
        assert!(link.idle());
        drop(link);
        let begun = Instant::now();
        while TcpStream::connect(&host).is_ok() {
            assert!(begun.elapsed() < PATIENCE, "still listening after it was closed");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn the_page_is_served_from_this_computer_with_the_secret_in_the_path() {
        let link = link();
        let page = link.page();
        assert!(page.starts_with(&format!(
            "http://{}/{}/#",
            link.room.address.host(),
            link.room.address.token
        )));
        assert!(!page.contains("rephlexzero") && !page.contains("github.io"));
        let (host, token) = (link.room.address.host(), &link.room.address.token);
        let reply = text(&send(&link, &format!("GET /{token}/ HTTP/1.1\r\nHost: {host}\r\n\r\n")));
        assert!(reply.starts_with("HTTP/1.1 200 "), "{reply}");
        assert!(reply.contains("Content-Type: text/html"));
        assert!(reply.contains("Pitterpat"));
        assert!(!reply.contains("https://rephlexzero.github.io"));
        let wasm = page_names()
            .iter()
            .copied()
            .find(|name| name.ends_with(".wasm"))
            .expect("the page ships its program");
        let reply = send(&link, &format!("GET /{token}/{wasm} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        let reply_text = text(&reply);
        assert!(reply_text.starts_with("HTTP/1.1 200 "), "{reply_text}");
        assert!(reply_text.contains("Content-Type: application/wasm"));
        assert!(page_file("gaits/mainecoon.gait").is_some());
        assert!(page_file("gaits/kitten.gait").is_some());
        assert!(page_file("fonts/grandstander.woff2").is_some());
    }

    #[test]
    fn every_link_has_its_own_secret() {
        let [a, b] = [link(), link()].map(|l| l.room.address.token.clone());
        assert_ne!(a, b);
        assert!(same_secret(&a, &a) && !same_secret(&a, &b) && !same_secret("", &a) && !same_secret(&a, ""));
    }

    #[test]
    fn a_post_without_the_page_origin_is_turned_away() {
        let link = link();
        let reply = ask(&link, "POST", "set", "", "speed = 2");
        assert!(is_refused(&reply, "403"), "{reply}");
        assert_eq!(link.wishes().count(), 0);
    }
}
