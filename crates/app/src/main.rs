#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod autostart;
mod carry;
mod clock;
mod desk;
mod fetch;
mod link;
mod menu;
mod news;
mod platform;
mod play;
mod pointer;
mod run;
mod settings;
mod stage;

use pitterpat_core::animals::Species;
use pitterpat_core::look::Look;
use pitterpat_core::model::Model;
use pitterpat_core::wear::Accessory;
use settings::Settings;
use stage::Failure;
use std::process::ExitCode;

const HELP: &str = "\
Pitterpat, a tiny animal that follows your cursor

  pitterpat                     start (it lives in your tray)
  pitterpat settings            open the settings page in your browser
  pitterpat wear fox.arctic     change animal, coat, accessory, size and outline
  pitterpat list                show every animal, coat and accessory
  pitterpat pause | resume      hide or bring back
  pitterpat hide | show         the same as pause and resume
  pitterpat sound on | off
  pitterpat obs on | off        let OBS record it by itself (Windows)
  pitterpat autostart on | off  start with the computer
  pitterpat stl fox.stl [look]  save a 3D-printable model
  pitterpat quit
  pitterpat --version
";

fn main() -> ExitCode {
    platform::prepare_console();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match command(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pitterpat: {e}");
            ExitCode::FAILURE
        }
    }
}

fn command(words: &[&str]) -> Result<(), Failure> {
    let edit = |change: &dyn Fn(&mut Settings)| -> Result<(), Failure> {
        let mut s = Settings::load();
        change(&mut s);
        Ok(s.save()?)
    };
    match words {
        [] | ["run"] => start(),
        ["open-page", page] => Ok(platform::show_page(page)?),
        ["settings"] => ask_for_settings(),
        ["wear", code] => {
            let look = Look::parse(code)?;
            edit(&|s| s.look = look)?;
            println!("{}", look.code());
            Ok(())
        }
        ["list"] => {
            for s in Species::ALL {
                let coats: Vec<_> = s.blueprint().coats.iter().map(|c| c.name).collect();
                println!("{:9} {}", s.id(), coats.join(", "));
            }
            let wear: Vec<_> = Accessory::ALL.iter().map(|a| a.id()).collect();
            println!("\naccessories: {}", wear.join(", "));
            println!("example: pitterpat wear bunny.dutch.scarf.120");
            Ok(())
        }
        ["cursor", ..] => Err("this copy does not change the system cursor".into()),
        ["pause" | "hide"] => edit(&|s| s.paused = true),
        ["resume" | "show"] => edit(&|s| s.paused = false),
        ["sound", "on"] => edit(&|s| s.sound = true),
        ["sound", "off"] => edit(&|s| s.sound = false),
        ["obs", "on" | "off"] if !stage::FILMS => Err("OBS mode only works on Windows".into()),
        ["obs", "on"] => edit(&|s| s.obs = true),
        ["obs", "off"] => edit(&|s| s.obs = false),
        ["autostart", "on"] => Ok(autostart::set(true)?),
        ["autostart", "off"] => Ok(autostart::set(false)?),
        ["stl", file, rest @ ..] => {
            let look = match rest {
                [code] => Look::parse(code)?,
                _ => Settings::load().look,
            };
            let model = Model::build_at(look.species, look.coat, look.accessory, 0.012);
            std::fs::write(file, model.stl(60.0))?;
            println!("saved {file}, 60 mm tall");
            Ok(())
        }
        ["quit"] => {
            std::fs::create_dir_all(settings::folder())?;
            Ok(std::fs::write(run::quit_file(), "")?)
        }
        ["--version" | "-V" | "version"] => {
            println!("pitterpat {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["--help" | "-h" | "help"] => {
            print!("{HELP}");
            Ok(())
        }
        _ => Err(format!("I don't know {:?}\n\n{HELP}", words.join(" ")).into()),
    }
}

fn wait_for_lock() -> Result<Option<std::fs::File>, Failure> {
    let began = std::time::Instant::now();
    loop {
        if let Some(lock) = settings::claim()? {
            return Ok(Some(lock));
        }
        if began.elapsed() > std::time::Duration::from_secs(2) {
            return Ok(None);
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

fn start() -> Result<(), Failure> {
    let Some(lock) = wait_for_lock()? else {
        let mut s = Settings::load();
        if s.paused {
            s.paused = false;
            s.save()?;
            println!("welcome back");
        } else {
            println!("already running, look in your tray");
        }
        return Ok(());
    };
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = pointer::take_off();
        previous(info);
    }));
    let mut stage = platform::open()?;
    let ending = run::run(stage.as_mut())?;
    drop(stage);
    drop(lock);
    if ending == run::Ending::Restart {
        std::process::Command::new(std::env::current_exe()?).spawn()?;
    }
    Ok(())
}

fn ask_for_settings() -> Result<(), Failure> {
    if settings::claim()?.is_some() {
        return Err("Pitterpat isn't running, start it first".into());
    }
    Ok(std::fs::write(run::settings_file(), "")?)
}
