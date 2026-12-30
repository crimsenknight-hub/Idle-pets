#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{ask, browse, leaving, open, prepare_console, release_unused, save_now, show_page};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{
    ask, autostart_enabled, browse, leaving, open, prepare_console, random, release_unused, roaming,
    save_now, set_autostart, show_page,
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{ask, browse, leaving, open, prepare_console, release_unused, save_now, show_page};

#[cfg(unix)]
pub fn random(secret: &mut [u8]) -> std::io::Result<()> {
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom")?, secret)
}
