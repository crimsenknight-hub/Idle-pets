use std::io::Write;
use std::sync::{Arc, Mutex};

pub const NAME: &str = "io.github.rephlexzero.Pitterpat";
const GNOME_ID: &str = "pitterpat@rephlexzero.github.io";
const KWIN_SCRIPT: &str = include_str!("kwin.js");
const GNOME_SCRIPT: &str = include_str!("gnome.js");

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Report {
    pub x: f64,
    pub y: f64,
    pub pressed: bool,
    pub stage: Option<(f64, f64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub pointer: Option<Report>,
}

pub type Shared = Arc<Mutex<Heard>>;

struct Sink(Shared);

#[zbus::interface(name = "io.github.rephlexzero.Pitterpat")]
impl Sink {
    fn moved(&self, report: &str) {
        if let Some(r) = parse(report)
            && let Ok(mut slot) = self.0.lock()
        {
            slot.pointer = Some(r);
        }
    }
}

pub fn parse(text: &str) -> Option<Report> {
    let v: Vec<f64> = text.split(',').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
    if v.iter().any(|n| !n.is_finite()) {
        return None;
    }
    match v[..] {
        [x, y] => Some(Report { x, y, pressed: false, stage: None }),
        [x, y, pressed, w, h] if w > 0.0 && h > 0.0 => {
            Some(Report { x, y, pressed: pressed != 0.0, stage: Some((w, h)) })
        }
        _ => None,
    }
}

pub fn desktop(name: &str) -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().split(':').any(|d| d.eq_ignore_ascii_case(name))
}

pub fn listen() -> Option<Shared> {
    let kde = desktop("KDE");
    let gnome = desktop("GNOME");
    if !kde && !gnome {
        return None;
    }
    let shared = Shared::default();
    let sink = Sink(shared.clone());
    std::thread::spawn(move || {
        let served = zruntime::block_on(async move {
            let bus =
                zbus::connection::Builder::session().name(NAME).serve_at("/Pointer", sink).build().await?;
            if kde {
                load_kwin_script(&bus).await?;
            }
            std::future::pending::<()>().await;
            Ok::<(), zbus::Error>(())
        });
        if let Err(e) = served {
            eprintln!("pitterpat: cannot follow the pointer on this desktop: {e}");
        }
    });
    if gnome {
        match install_gnome_extension() {
            Ok(true) => eprintln!(
                "pitterpat: added a small GNOME extension so the pet can see your pointer.\n\
                 Log out and back in once to switch it on."
            ),
            Ok(false) => {
                let _ = std::process::Command::new("gnome-extensions")
                    .args(["enable", GNOME_ID])
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                    .map(|mut c| std::thread::spawn(move || c.wait()));
            }
            Err(e) => eprintln!("pitterpat: could not add the GNOME extension: {e}"),
        }
    }
    Some(shared)
}

async fn load_kwin_script(bus: &zbus::Connection) -> zbus::Result<()> {
    let path = crate::settings::folder().join("pointer.kwin.js");
    std::fs::write(&path, KWIN_SCRIPT).map_err(|e| zbus::Error::Failure(e.to_string()))?;
    let path = path.to_string_lossy().into_owned();
    let kwin = Some("org.kde.KWin");
    let scripting = Some("org.kde.kwin.Scripting");
    let _ = bus.call_method(kwin, "/Scripting", scripting, "unloadScript", &("pitterpat",)).await;
    bus.call_method(kwin, "/Scripting", scripting, "loadScript", &(path.as_str(), "pitterpat")).await?;
    bus.call_method(kwin, "/Scripting", scripting, "start", &()).await?;
    Ok(())
}

fn install_gnome_extension() -> std::io::Result<bool> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))
        .unwrap_or_default();
    let folder = data.join("gnome-shell/extensions").join(GNOME_ID);
    if std::fs::read_to_string(folder.join("extension.js")).is_ok_and(|t| t == GNOME_SCRIPT) {
        return Ok(false);
    }
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("extension.js"), GNOME_SCRIPT)?;
    let mut meta = std::fs::File::create(folder.join("metadata.json"))?;
    let versions: Vec<String> = (45..=60).map(|v| format!("\"{v}\"")).collect();
    writeln!(
        meta,
        "{{\"uuid\":\"{GNOME_ID}\",\"name\":\"Pitterpat pointer\",\"description\":\"Tells Pitterpat where the pointer is\",\"shell-version\":[{}],\"url\":\"https://github.com/RephlexZero/pitterpat\"}}",
        versions.join(",")
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_from_both_desktops_are_understood() {
        assert_eq!(parse("12,-5.5").map(|r| (r.x, r.y)), Some((12.0, -5.5)));
        let r = parse("10,20,1,1920,1080").unwrap();
        assert!(r.pressed);
        assert_eq!(r.stage, Some((1920.0, 1080.0)));
    }

    #[test]
    fn junk_reports_are_ignored() {
        for junk in ["", "1", "a,b", "NaN,1", "1,2,3", "1,2,0,0,0"] {
            assert_eq!(parse(junk), None, "{junk}");
        }
    }
}
