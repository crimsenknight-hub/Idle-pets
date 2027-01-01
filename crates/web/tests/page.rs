use pitterpat_core::link::{Address, pairs};
use pitterpat_core::look::Look;
use pitterpat_core::raster::Canvas;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const BROWSERS: [&str; 7] = [
    "google-chrome",
    "google-chrome-stable",
    "google-chrome-beta",
    "chromium",
    "chromium-browser",
    "chrome-headless-shell",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
];
const HELD_OPEN: &str = "/held-open";
const VISITOR: &str = "/visitor.js";
const COMING_BACK: &str = "
setTimeout(() => {
  document.getElementById('big').from_before = true;
  document.dispatchEvent(new Event('visibilitychange'));
}, 1000);
setInterval(() => {
  const big = document.getElementById('big');
  document.body.dataset.returned = !big.from_before;
  if (innerWidth >= 736 && !big.from_before && big.style.width && big.style.height) {
    const waiting = [...document.querySelectorAll('#lanes canvas')].find(c => !c.style.width || !c.style.height);
    if (waiting) waiting.parentElement.scrollIntoView({block: 'center', behavior: 'instant'});
  }
}, 1100);
";
const CHOOSING: &str = "
const go = (tab, which) => {
  document.querySelector('[data-page=' + tab + ']').click();
  document.querySelector(which).click();
};
const ready = setInterval(() => {
  const reach = document.getElementById('reach');
  if (!document.body.classList.contains('connected') ||
      !reach || !reach.textContent || reach.textContent.startsWith('Connecting')) return;
  clearInterval(ready);
  go('behavior', '#paces [data-value=\"1.5\"]');
  setTimeout(() => go('behavior', '#moods button'), 3000);
  setTimeout(() => go('pets', '#animals [data-id=fox]'), 6000);
}, 100);
setInterval(() => { document.body.dataset.at = location.href; }, 100);
";
const TABS: &str = "
setTimeout(() => {
  const byId = id => document.getElementById(id);
  const preview = byId('preview');
  const tabs = ['general', 'pets', 'behavior', 'unlocks'];
  const sections = ['general-appearance', 'pet-list', 'behavior-motion', 'unlocks-gacha'];
  const samePreview = () => byId('preview') === preview &&
    preview.getBoundingClientRect().width > 0 && preview.querySelector('#big');
  const switches = ['show_home', 'show_bowls'].map(key =>
    byId('pet-switches').querySelector('[data-key=' + key + ']'));
  const initial = !byId('settings-general').hidden &&
    switches.every(button => button.getAttribute('aria-checked') === 'false');
  const optIn = switches.every(button => {
    button.click();
    const enabled = button.getAttribute('aria-checked') === 'true';
    button.click();
    return enabled && button.getAttribute('aria-checked') === 'false';
  });
  const pages = tabs.every((tab, i) => {
    document.querySelector('[data-page=' + tab + ']').click();
    return tabs.every(name => byId('settings-' + name).hidden === (name !== tab)) &&
      byId('settings-' + tab).contains(byId(sections[i])) && !!samePreview();
  });
  const grouped = byId('settings-general').contains(byId('care')) &&
    byId('settings-general').contains(byId('name-colours-row')) &&
    byId('coat-row').parentElement === byId('general-appearance') &&
    byId('outline-row').nextElementSibling === byId('coat-row') &&
    byId('coat-row').nextElementSibling === byId('opacity-row') &&
    byId('coats').childElementCount > 0 &&
    !byId('settings-pets').contains(byId('coat-row')) &&
    byId('settings-behavior').contains(byId('ask')) &&
    byId('settings-behavior').contains(byId('home-ways')) &&
    byId('home-ways').textContent.includes('Trots after your mouse everywhere, then sits, grooms and naps when you stop.') &&
    byId('home-ways').textContent.includes('Hangs around its bed and bowls. Click anywhere and it runs over to watch your mouse for 30 seconds.') &&
    byId('home-ways').textContent.includes('Stays on its bed, rests and naps, and ignores clicks') &&
    byId('home-ways').textContent.includes('A thrown toy starts Playtime in Follow and Stay home. In Stay home, your pet also plays on its own with any toys that are out. Toys and Playtime stay off in Focus.') &&
    byId('settings-behavior').contains(byId('places')) &&
    !byId('settings-general').contains(byId('ask')) &&
    byId('unlocks-gacha').firstElementChild === byId('hoard') &&
    byId('hoard').firstElementChild === byId('chest-card') &&
    byId('settings-unlocks').contains(byId('wardrobe')) &&
    byId('bowl-look').closest('details') &&
    byId('settings-behavior').contains(byId('speed-row')) &&
    byId('settings-behavior').contains(byId('nap-row')) &&
    byId('settings-general').contains(byId('print-colour')) &&
    byId('settings-general').contains(byId('size-row')) &&
    byId('settings-general').contains(byId('outline-row')) &&
    byId('settings-general').contains(byId('opacity-row')) &&
    byId('settings-general').contains(byId('pet-switches')) &&
    byId('settings-pets').contains(byId('animals')) &&
    byId('settings-unlocks').contains(byId('chest-card')) &&
    byId('settings-general').contains(byId('care')) &&
    byId('settings-general').contains(byId('needs')) &&
    !byId('toys') &&
    !byId('toys-row') &&
    byId('settings-unlocks').contains(byId('toy-size')) &&
    byId('unlocks-toys').textContent.includes('Toy size') &&
    byId('toy-size').textContent.includes('Small') &&
    byId('toy-size').textContent.includes('Medium') &&
    byId('toy-size').textContent.includes('Large') &&
    byId('toy-cards').childElementCount === 9 &&
    byId('sizes').textContent.includes('Microscopic') &&
    byId('sizes').textContent.includes('Landlord, may lag') &&
    byId('sizes').textContent.includes('Eats The Taskbar, may lag') &&
    byId('size-note').textContent.includes('may lag on some PCs');
  const box = byId('preview').getBoundingClientRect();
  const plate = byId('preview-name').getBoundingClientRect();
  const marks = byId('preview-prints').getBoundingClientRect();
  const meta = byId('preview-meta').getBoundingClientRect();
  const share = box.width / innerWidth;
  const gap = marks.left - plate.right;
  const mid = (meta.left + meta.right) / 2;
  const clustered = plate.right <= mid + 8 && marks.left >= mid - 8 &&
    gap > 4 && gap < meta.width * 0.18 &&
    plate.left > meta.left + meta.width * 0.08 &&
    marks.right < meta.right - meta.width * 0.08;
  const scaled = share > 0.22 && share <= 0.32 &&
    byId('stage').getBoundingClientRect().width <= box.width + 1;
  document.body.dataset.tabs = initial && optIn && pages && !!grouped && clustered && scaled ? 'pass' : 'fail';
}, 1700);
";
const RANDOM_OUTFITS: &str = "
setTimeout(() => {
  const byId = id => document.getElementById(id);
  document.querySelector('[data-page=unlocks]').click();
  const current = () => [...byId('wardrobe').querySelectorAll('[data-slot][aria-pressed=true]')]
    .map(button => Number(button.dataset.design));
  const random = () => {
    byId('random-outfit').click();
    return current();
  };
  const allWorn = outfit => outfit.length === 7 && outfit.every(item => item > 0);
  const different = (a, b) => a.length === 7 && b.length === 7 &&
    a.every((item, i) => item !== b[i]);
  const first = random();
  const second = random();
  byId('remove-all').click();
  const clear = current();
  const third = random();
  const fourth = random();
  const passed = [first, second, third, fourth].every(allWorn) &&
    clear.length === 7 && clear.every(item => item === 0) &&
    different(first, second) && different(second, third) && different(third, fourth);
  document.body.dataset.randomOutfits = passed ? 'pass' : 'fail';
}, 1700);
";
const NAMEPLATES: &str = "
setTimeout(() => {
  const byId = id => document.getElementById(id);
  document.querySelector('[data-page=general]').click();
  const edit = (id, value) => {
    const input = byId(id);
    input.value = value;
    input.dispatchEvent(new Event('input', {bubbles: true}));
  };
  edit('pet-name', 'Teddy');
  document.querySelector('[data-page=unlocks]').click();
  const choices = [...byId('border').querySelectorAll('[data-slot=border]')];
  const all = choices.length === 16 && choices.every(b => !!b.querySelector('canvas') && !b.disabled);
  const bone = choices.find(b => b.dataset.design === '6');
  bone.click();
  const active = bone.getAttribute('aria-pressed') === 'true';
  edit('nameplate-back', '#27aacc');
  edit('nameplate-ink', '#000000');
  const sync = byId('name-back').value === '#27aacc' && byId('name-ink').value === '#000000';
  const view = byId('preview-name');
  const pixels = view.getContext('2d').getImageData(0, 0, view.width, view.height).data;
  const drawn = pixels.some((v, i) => i % 4 === 3 && v > 0);
  byId('nameplate-reset').click();
  const reset = byId('name-back').value === '#f5e9cf' && byId('nameplate-back').value === '#f5e9cf';
  document.body.dataset.nameplates = all && active && sync && drawn && reset ? 'pass' : 'fail';
}, 1700);
";
const SWIMMING: &str = "
setTimeout(() => document.querySelector('#animals [data-id=octopus]').click(), 1500);
setInterval(() => {
  const asked = performance.getEntriesByType('resource').some(r => r.name.includes('gaits/octopus'));
  const race = getComputedStyle(document.getElementById('race')).display;
  const chosen = document.querySelector('#animals [data-id=octopus]').getAttribute('aria-pressed');
  document.body.dataset.swimmer = `${chosen} ${race} ${asked}`;
}, 300);
";
const CLOSED: &str = "
setTimeout(() => {
  const card = document.getElementById('closed');
  const box = card.querySelector('.closed-card').getBoundingClientRect();
  const mid = Math.abs((box.left + box.right) / 2 - innerWidth / 2) < 12 &&
    Math.abs((box.top + box.bottom) / 2 - innerHeight / 2) < 12;
  const wide = box.width >= Math.min(innerWidth * 0.4, innerWidth * 0.92) - 2;
  const tall = box.height >= Math.min(innerHeight * 0.25, innerHeight * 0.88) - 2;
  const text = card.textContent;
  const shut = !card.hidden &&
    text.includes('Settings closed') &&
    text.includes('Closed after 5 minutes of inactivity to save resources. Reopen settings from the tray icon.') &&
    !!card.querySelector('#retry') &&
    document.querySelector('header').hasAttribute('inert') &&
    document.body.classList.contains('lost') &&
    getComputedStyle(card).position === 'fixed' &&
    mid && wide && tall;
  document.body.dataset.closed = shut ? 'pass' : 'fail';
}, 10000);
";
const CHOOSING_TAKES: u64 = 15;
const RETURNED: &str = "data-returned=\"true\"";
const PATIENCE: [u64; 3] = [2, 8, 25];

struct Screen {
    name: &'static str,
    size: &'static str,
    density: &'static str,
    race_in_view: bool,
}

const SCREENS: [Screen; 2] = [
    Screen { name: "phone", size: "412,915", density: "2.625", race_in_view: false },
    Screen { name: "desktop", size: "1440,5000", density: "1", race_in_view: true },
];

struct FakeApp {
    address: Address,
    answers: bool,
    heard: Arc<Mutex<Vec<String>>>,
    closes: bool,
}

struct Visit {
    page: String,
    log: String,
}

#[test]
fn the_built_page_draws_every_animal_in_its_true_shape() {
    let (site, browser) = match (built_site(), browser()) {
        (Ok(site), Ok(browser)) => (site, browser),
        (site, browser) => {
            let missing = [site.err(), browser.err()].into_iter().flatten().collect::<Vec<_>>().join(", ");
            assert!(std::env::var_os("CI").is_none(), "CI has to open the page, but {missing}");
            return println!("skipped: {missing}");
        }
    };
    std::thread::scope(|s| {
        for screen in &SCREENS {
            s.spawn(|| check(&site, &browser, screen));
        }
    });
}

#[test]
fn settings_tabs_keep_one_preview_and_group_controls() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let app = FakeApp::start(true);
    let visit = open(&site, &browser, &SCREENS[1], CHOOSING_TAKES, "", TABS, Some(&app));
    assert!(visit.page.contains("data-tabs=\"pass\""), "settings tabs did not stay in sync");
    assert!(!visit.log.lines().any(is_failure), "{}", visit.log);
}

#[test]
fn random_outfits_reroll_all_categories_after_repeated_clicks_and_remove_all() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let app = FakeApp::start(true);
    let visit = open(&site, &browser, &SCREENS[1], CHOOSING_TAKES, "", RANDOM_OUTFITS, Some(&app));
    assert!(visit.page.contains("data-random-outfits=\"pass\""), "outfits did not reroll");
    assert!(!visit.log.lines().any(is_failure), "{}", visit.log);
}

#[test]
fn name_plate_shapes_and_colours_stay_in_sync() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let app = FakeApp::start(true);
    let visit = open(&site, &browser, &SCREENS[1], CHOOSING_TAKES, "", NAMEPLATES, Some(&app));
    assert!(visit.page.contains("data-nameplates=\"pass\""), "nameplates did not stay in sync");
    assert!(!visit.log.lines().any(is_failure), "{}", visit.log);
}

#[test]
fn a_closed_settings_page_shows_the_modal() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let app = FakeApp::start_closing();
    let screen = Screen { name: "laptop", size: "1280,720", density: "1", race_in_view: false };
    let visit = open(&site, &browser, &screen, CHOOSING_TAKES, "", CLOSED, Some(&app));
    assert!(visit.page.contains("data-closed=\"pass\""), "the closed settings modal did not appear");
    assert!(!visit.log.lines().any(is_failure), "{}", visit.log);
}

#[test]
fn settings_reach_the_app_and_never_offer_an_update() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let fox = Look::parse("fox").unwrap().code();
    let app = FakeApp::start(true);
    let visit = open(&site, &browser, &SCREENS[1], CHOOSING_TAKES, "", CHOOSING, Some(&app));
    let broken: Vec<&str> = visit.log.lines().filter(|l| is_failure(l)).collect();
    assert!(broken.is_empty(), "the page failed:\n{}", broken.join("\n"));
    assert!(!tag_with(&visit.page, "id=\"panel\"").contains("hidden"), "the settings are not shown");
    assert!(!visit.page.contains(&app.token_text()), "the token is still in the page or its address");
    assert!(visit.page.contains("doesn’t know that one yet") && !visit.page.contains("Update Pitterpat"));
    assert!(visit.page.contains("Hide Me!"));
    app.expect(&["GET state ", "POST do perform="]);
    assert!(app.has_setting("POST", "speed", "1.5"));
    assert!(app.has_setting("POST", "look", &fox));
}

#[test]
fn settings_reach_the_app_even_when_the_browser_hides_its_answers() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let fox = Look::parse("fox").unwrap().code();
    let app = FakeApp::start_apart(false);
    let (mut command, profile) = visit(&site, &browser, &SCREENS[1], 0, &app.hash(), CHOOSING, None);
    let mut running =
        command.arg("--remote-debugging-port=0").stderr(Stdio::null()).spawn().expect("it starts");
    let begun = Instant::now();
    while !(app.has_setting("GET", "speed", "1.5")
        && app.has_setting("GET", "look", &fox)
        && app.has("GET do?perform="))
        && begun.elapsed() < Duration::from_secs(PATIENCE[2])
    {
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = running.kill();
    let _ = running.wait();
    let _ = std::fs::remove_dir_all(profile);
    app.expect(&["GET do?perform="]);
    assert!(app.has_setting("GET", "speed", "1.5"));
    assert!(app.has_setting("GET", "look", &fox));
}

impl FakeApp {
    const STATE: &str =
        "version = 0.0.1\nlook = cat.ginger\ncursor = off\ncursors = true\nspeed = 1\nname = Mochi\n";

    fn token_text(&self) -> String {
        self.address.token.clone()
    }

    fn hash(&self) -> String {
        self.hash_on(self.address.port)
    }

    fn hash_on(&self, port: u16) -> String {
        let mut address = self.address.clone();
        address.port = port;
        format!("#app={address}&{}", FakeApp::STATE.trim().replace('\n', "&"))
    }

    fn has(&self, request: &str) -> bool {
        self.heard.lock().unwrap().iter().any(|h| h.contains(request))
    }

    fn has_setting(&self, method: &str, key: &str, value: &str) -> bool {
        self.heard.lock().unwrap().iter().any(|request| {
            let mut parts = request.splitn(3, ' ');
            if parts.next() != Some(method) {
                return false;
            }
            let path = parts.next().unwrap_or_default();
            let body = parts.next().unwrap_or_default();
            let data = if method == "GET" {
                path.strip_prefix("set?").unwrap_or_default()
            } else if path == "set" {
                body
            } else {
                ""
            };
            pairs(data).any(|(k, v)| k == key && v == value)
        })
    }

    fn expect(&self, requests: &[&str]) {
        for request in requests {
            assert!(self.has(request), "never heard {request:?}, only {:#?}", self.heard.lock().unwrap());
        }
    }

    fn start(answers: bool) -> FakeApp {
        FakeApp {
            address: Address::new(1, [0x5A; 16]),
            answers,
            heard: Arc::new(Mutex::new(Vec::new())),
            closes: false,
        }
    }

    fn start_closing() -> FakeApp {
        FakeApp { closes: true, ..FakeApp::start(true) }
    }

    fn start_apart(answers: bool) -> FakeApp {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let address = Address::new(listener.local_addr().expect("an address").port(), [0x5A; 16]);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let app = FakeApp { address: address.clone(), answers, heard: heard.clone(), closes: false };
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (heard, start) = (heard.clone(), format!("/{}/", address.token));
                std::thread::spawn(move || FakeApp::answer(stream, &start, &heard, answers));
            }
        });
        app
    }

    fn answer(mut stream: TcpStream, start: &str, heard: &Mutex<Vec<String>>, answers: bool) -> Option<()> {
        let mut reader = BufReader::new(stream.try_clone().ok()?);
        let head: Vec<String> =
            reader.by_ref().lines().map_while(Result::ok).take_while(|l| !l.is_empty()).collect();
        let mut words = head.first()?.split(' ');
        let (method, what) = (words.next()?, words.next()?.strip_prefix(start)?);
        let length =
            head.iter().find_map(|l| l.to_lowercase().strip_prefix("content-length: ")?.parse().ok());
        let mut body = vec![0; length.unwrap_or(0)];
        reader.read_exact(&mut body).ok()?;
        let body = String::from_utf8(body).ok()?;
        heard.lock().ok()?.push(format!("{method} {what} {body}"));
        let leaves_it_there = method == "GET" && what != "state";
        let status = if leaves_it_there { "204 No Content" } else { "200 OK" };
        let welcome = if answers { "Access-Control-Allow-Origin: *\r\n" } else { "" };
        let speed = pairs(&body).find(|(key, _)| *key == "speed").map_or("1", |(_, value)| value);
        let state = format!("{}speed = {speed}\n", FakeApp::STATE);
        let state = if leaves_it_there { "" } else { &state };
        write!(stream, "HTTP/1.1 {status}\r\n{welcome}Connection: close\r\n\r\n{state}").ok()
    }
}

#[test]
fn the_page_runs_only_its_own_files_and_talks_only_to_this_computer() {
    let Ok(site) = built_site() else {
        return println!("skipped, see the other test");
    };
    let page = std::fs::read_to_string(site.join("index.html")).expect("the built page");
    let policy = tag_with(&page, "http-equiv=\"Content-Security-Policy\"");
    for rule in [
        "default-src 'none';",
        "script-src 'self' 'wasm-unsafe-eval';",
        "connect-src 'self';",
        "base-uri 'none';",
    ] {
        assert!(policy.contains(rule), "{rule} is missing from {policy}");
    }
    assert!(!policy.contains("'unsafe-inline'") && !policy.contains("'unsafe-eval'"), "{policy}");
    let scripts: Vec<&str> = page.split("<script").skip(1).collect();
    assert!(scripts.len() == 1 && scripts[0].contains("src=\"worker.js?"), "scripts: {scripts:?}");
}

#[test]
fn an_animal_that_swims_has_no_race() {
    let (Ok(site), Ok(browser)) = (built_site(), browser()) else {
        return println!("skipped, see the other test");
    };
    let mut page = String::new();
    for seconds in PATIENCE {
        page = open(&site, &browser, &SCREENS[1], seconds, "", SWIMMING, None).page;
        if page.contains("data-swimmer=\"true none false\"") {
            return;
        }
    }
    panic!("the race stays, or asks for training that does not exist: {}", tag_with(&page, "data-swimmer="));
}

#[test]
fn live_animals_never_get_a_black_box_on_phones() {
    let web = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |file: &str| std::fs::read_to_string(web.join(file)).expect("a source file");
    assert!(!read("src/view.rs").contains("bitmaprenderer"), "some phones show such a canvas as solid");
    let blended = "#pet, #big, .lanes canvas { opacity: var(--always-blended); }";
    assert!(read("style.css").contains(blended), "a canvas at full opacity can lose its transparency");
    let css = read("style.css");
    assert!(css.contains("grid-template-columns: minmax(0, 1fr) minmax(0, 30%);"));
    assert!(css.contains("justify-content: center; gap: 4%; width: 100%;"));
    assert!(!css.contains("justify-content: space-between; gap: .8rem; width: 100%;"));
    assert!(!css.contains("minmax(min(100%, 38.4rem), 30%)"));
}

fn check(site: &Path, browser: &Path, screen: &Screen) {
    let name = screen.name;
    let mut visit = None;
    for seconds in PATIENCE {
        let latest = visit.insert(open(site, browser, screen, seconds, "", COMING_BACK, None));
        let broken: Vec<&str> = latest.log.lines().filter(|l| is_failure(l)).collect();
        assert!(broken.is_empty(), "{name}: the page or a worker failed:\n{}", broken.join("\n"));
        let drawn = canvases(&latest.page, screen)
            .map(|found| found.iter().all(|(_, tag)| drawn_size(tag).is_some()))
            .unwrap_or(false);
        if drawn && latest.page.contains(RETURNED) {
            break;
        }
    }
    let visit = visit.expect("the page was opened");
    let ordinary = tag_with(&visit.page, "id=\"panel\"").contains("hidden");
    assert!(ordinary && !visit.page.contains("connected"), "{name}: a visitor without the app sees settings");
    assert!(visit.page.contains(RETURNED), "{name}: the animals never came back after leaving the page");
    let truth = picture_ratio();
    for (which, tag) in canvases(&visit.page, screen).expect("the race is on the page") {
        let (wide, tall) = drawn_size(&tag).unwrap_or_else(|| {
            panic!("{name}: {which} never took the size of a frame from its worker: {tag}\n{}", visit.log)
        });
        let ratio = wide / tall;
        assert!(
            (ratio / truth - 1.0).abs() < 0.01,
            "{name}: {which} is {wide} by {tall}, a ratio of {ratio:.3}, but its picture is {truth:.3}"
        );
    }
}

fn picture_ratio() -> f64 {
    let mut canvas = Canvas::default();
    canvas.fit(1000.0);
    canvas.width as f64 / canvas.height as f64
}

fn canvases(page: &str, screen: &Screen) -> Option<Vec<(String, String)>> {
    let mut found: Vec<(String, String)> =
        ["pet", "big"].map(|id| (format!("#{id}"), tag_with(page, &format!("id=\"{id}\"")))).into();
    if screen.race_in_view {
        let lanes = page.split_once("id=\"lanes\"").and_then(|(_, rest)| rest.split_once("</ol>"));
        let lanes = lanes.map_or("", |(inside, _)| inside);
        let runners = lanes.split("<canvas").skip(1).filter_map(|c| c.split_once('>'));
        let runners: Vec<_> = runners.map(|(tag, _)| ("a runner in #lanes".into(), tag.into())).collect();
        if runners.is_empty() {
            return None;
        }
        found.extend(runners);
    }
    Some(found)
}

fn tag_with(page: &str, mark: &str) -> String {
    let at = page.find(mark).unwrap_or_else(|| panic!("the page has an element with {mark}"));
    let from = page[..at].rfind('<').unwrap_or(0);
    page[from..].split_inclusive('>').next().unwrap_or_default().into()
}

fn drawn_size(tag: &str) -> Option<(f64, f64)> {
    let style = tag.split_once("style=\"")?.1.split_once('"')?.0;
    let read = |name: &str| {
        let value =
            style.split(';').filter_map(|rule| rule.split_once(':')).find(|(k, _)| k.trim() == name)?;
        value.1.trim().strip_suffix("px")?.parse::<f64>().ok()
    };
    Some((read("width")?, read("height")?)).filter(|(w, h)| *w > 0.0 && *h > 0.0)
}

fn is_failure(line: &str) -> bool {
    line.contains("CONSOLE")
        && ["Uncaught", "RuntimeError", "panicked", "Content Security Policy"]
            .iter()
            .any(|w| line.contains(w))
}

fn built_site() -> Result<PathBuf, String> {
    let web = Path::new(env!("CARGO_MANIFEST_DIR"));
    let site = web.join("dist");
    let built = site
        .join("index.html")
        .metadata()
        .and_then(|m| m.modified())
        .map_err(|_| "crates/web/dist is missing, run trunk build".to_string())?;
    let sources =
        ["src", "index.html", "Trunk.toml", "style.css", "worker.js", "../core/src", "../../assets/gaits"];
    match sources.iter().any(|s| newest(&web.join(s)) > built) {
        true => Err("crates/web/dist is older than its sources, run trunk build".into()),
        false => Ok(site),
    }
}

fn newest(path: &Path) -> SystemTime {
    let inside = std::fs::read_dir(path).into_iter().flatten().flatten().map(|e| newest(&e.path()));
    let own = path.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
    inside.fold(own, SystemTime::max)
}

fn browser() -> Result<PathBuf, String> {
    let folders: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    std::env::var_os("CHROME")
        .map(PathBuf::from)
        .into_iter()
        .chain(BROWSERS.iter().flat_map(|name| folders.iter().map(move |f| f.join(name))))
        .find(|p| p.is_file())
        .ok_or_else(|| "there is no Chrome or Chromium on PATH or in CHROME".into())
}

fn visit(
    site: &Path,
    browser: &Path,
    screen: &Screen,
    seconds: u64,
    hash: &str,
    script: &'static str,
    app: Option<&FakeApp>,
) -> (Command, PathBuf) {
    let server = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = server.local_addr().expect("an address");
    let site = site.to_path_buf();
    let hash = app.map_or_else(|| hash.to_string(), |app| app.hash_on(address.port()));
    let app = app.map(|app| (app.token_text(), app.answers, app.heard.clone(), app.closes));
    std::thread::spawn(move || {
        for stream in server.incoming().flatten() {
            let (site, app) = (site.clone(), app.clone());
            std::thread::spawn(move || serve(stream, &site, Duration::from_secs(seconds), script, app));
        }
    });
    let profile = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{}", screen.name, address.port()));
    let mut command = Command::new(browser);
    command
        .args(["--headless=new", "--no-sandbox", "--disable-gpu", "--no-first-run", "--mute-audio"])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--window-size={}", screen.size))
        .arg(format!("--force-device-scale-factor={}", screen.density))
        .arg(format!("http://{address}/{hash}"))
        .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
        .stdin(Stdio::null());
    (command, profile)
}

fn open(
    site: &Path,
    browser: &Path,
    screen: &Screen,
    seconds: u64,
    hash: &str,
    script: &'static str,
    app: Option<&FakeApp>,
) -> Visit {
    let (mut command, profile) = visit(site, browser, screen, seconds, hash, script, app);
    let out = command.args(["--enable-logging=stderr", "--dump-dom"]).output().expect("the browser starts");
    let _ = std::fs::remove_dir_all(profile);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let visit = Visit { page: text(&out.stdout), log: text(&out.stderr) };
    assert!(visit.page.contains("</html>"), "the browser returned no page:\n{}", visit.log);
    visit
}

type Heard = Arc<Mutex<Vec<String>>>;

fn serve(
    mut stream: TcpStream,
    site: &Path,
    hold: Duration,
    script: &str,
    app: Option<(String, bool, Heard, bool)>,
) -> Option<()> {
    if let Some((token, answers, heard, closes)) = &app {
        let start = format!("/{token}/");
        let mut peek = [0u8; 512];
        let n = stream.peek(&mut peek).ok()?;
        let first = String::from_utf8_lossy(&peek[..n]);
        if first.split(' ').nth(1).is_some_and(|path| path.starts_with(&start)) {
            if *closes && heard.lock().ok()?.len() >= 2 {
                return None;
            }
            return FakeApp::answer(stream, &start, heard, *answers);
        }
    }
    let mut lines = BufReader::new(stream.try_clone().ok()?).lines();
    let request = lines.next()?.ok()?;
    lines.map_while(Result::ok).find(String::is_empty);
    let path = request.split(' ').nth(1)?.split('?').next()?;
    if path == HELD_OPEN {
        std::thread::sleep(hold);
    }
    let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
    let body = match path {
        VISITOR => Some(script.into()),
        _ => std::fs::read(site.join(name)).ok().filter(|_| !name.contains("..")),
    };
    let (status, body) = body.map_or(("404 Not Found", Vec::new()), |b| ("200 OK", b));
    let body = match name {
        "index.html" => {
            let hold_load_open = format!(
                "<img src=\"{HELD_OPEN}\" alt=\"\" hidden><script src=\"{VISITOR}\"></script></body>"
            );
            String::from_utf8(body).ok()?.replacen("</body>", &hold_load_open, 1).into_bytes()
        }
        _ => body,
    };
    let kind = match name.rsplit('.').next()? {
        "html" => "text/html",
        "css" => "text/css",
        "js" => "text/javascript",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).ok()?;
    stream.write_all(&body).ok()
}
