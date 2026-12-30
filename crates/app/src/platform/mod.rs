#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{ask, browse, leaving, open, prepare_console, save_now};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{
    ask, autostart_enabled, browse, leaving, open, prepare_console, random, roaming, save_now, set_autostart,
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{ask, browse, leaving, open, prepare_console, save_now};

#[cfg(unix)]
pub fn random(secret: &mut [u8]) -> std::io::Result<()> {
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom")?, secret)
}
