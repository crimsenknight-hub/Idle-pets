mod ask;
mod mouse;
mod relay;
mod tray;
mod wayland;
mod x11;

use crate::stage::{Failure, Stage};
use std::io::Write;
use std::process::{Command, Stdio};

pub use ask::ask;

pub fn prepare_console() {}

pub fn leaving() -> bool {
    false
}

pub fn save_now() -> bool {
    false
}

pub fn show_page(page: &str) -> std::io::Result<()> {
    browse(page)
}

pub fn release_unused() {}

pub fn browse(page: &str) -> std::io::Result<()> {
    if !page.starts_with("http://127.0.0.1:") {
        return Err(std::io::Error::other("the settings page is only opened on this computer"));
    }
    let mut child = Command::new("xdg-open")
        .arg(page)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub fn open() -> Result<Box<dyn Stage>, Failure> {
    let has = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    let forced = std::env::var("PITTERPAT_BACKEND").unwrap_or_default();
    if forced != "x11" && has("WAYLAND_DISPLAY") {
        match wayland::Wayland::open() {
            Ok(w) => return Ok(Box::new(w)),
            Err(e) if forced == "wayland" || !has("DISPLAY") => return Err(e),
            Err(e) => eprintln!("pitterpat: using XWayland because {e}"),
        }
    }
    Ok(Box::new(x11::X11::open()?))
}

fn play(wav: Vec<u8>) {
    std::thread::spawn(move || {
        for (tool, args) in [("pw-play", &["-"][..]), ("paplay", &[]), ("aplay", &["-q", "-"])] {
            let child = Command::new(tool)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            if let Ok(mut child) = child {
                let sent = child.stdin.take().map(|mut i| i.write_all(&wav));
                if child.wait().is_ok_and(|s| s.success()) && matches!(sent, Some(Ok(()))) {
                    return;
                }
            }
        }
    });
}
