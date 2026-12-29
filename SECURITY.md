# Security

## Report a problem

Please report a problem on [GitHub issues for this fork](https://github.com/crimsenknight-hub/Idle-pets/issues). Say what you did, what happened and which system you use. Do not send reports about this fork to the original Pitterpat author.

## What it does

**Online.** This program makes no internet connection. It does not check for updates or download anything. An old `settings.conf` that still names updates or an offered version is ignored, and the next save leaves those keys out.

**Settings page.** Choose Settings… in the tray, or run `pitterpat settings`. The program then listens only on `127.0.0.1`, on a port the system picks. It opens a browser at that local address. The page, script, type, pictures and walking files are inside the program. The browser talks only to that local address. Each opening gets a new secret in the path. A request is refused unless the Host header is exactly `127.0.0.1` and that port, and unless the Origin header is missing or exactly that local page. The server answers only settings requests and the bundled page files. It stops when the page has been quiet for 30 minutes, and it is not running at any other time. There is no remote site and no way to point the page at another address.

**Mouse.** It reads where the pointer is, whether the main button is down, and how far the wheel turns. It does not read, hook, or log the keyboard.

On Windows it asks for the pointer position, the left or right mouse button, and the wheel. `GetAsyncKeyState` is used only for that mouse button.

On X11 it asks where the pointer is and whether the first button is down. The reply also contains keyboard modifier bits; the program uses only the button bit.

On Wayland, pointer position comes from the compositor, from a cursor-position session that keeps only enter, leave and position, or from the GNOME or KDE helper. The GNOME helper receives a button-and-modifier mask and keeps only the button bit. On other Linux desktops, mouse devices in `/dev/input` are opened only when the kernel agrees to deliver the left button and the wheel and nothing else. If that filter cannot be set, the device is left closed.

On macOS it asks for the mouse location and which mouse buttons are down.

**Screens.** It reads monitor positions and sizes so the animal and the home spot can sit on the right screen, including a screen at a negative position. It does not inspect other windows, window titles, window contents, or full-screen state.

**Hiding.** Choose Hide Me! in the tray or on the settings page. The animal plays its hiding trick and stays hidden, together with the bed, bowls, name tag, charms, emotes, cursor toy, coins, chest and coin counter, until you choose Hide Me! again. `pitterpat pause` and `pitterpat resume` still do the same thing.

**Rights.** It runs as you and never asks for administrator rights.

**Starting with the computer.** It asks once, and does it only if you say yes. You can change it in the tray.

**Restart.** Restart in the tray saves the settings, releases the single-instance lock, and starts the same program again.

**Cursor.** This copy does not change the system cursor.

## What it doesn't do

It never reads the keyboard, the clipboard, your documents, your browser, window titles, or window contents. It takes no pictures of the screen. It makes no internet connection.

## What it writes

| System | Where | What |
|---|---|---|
| Windows | `%APPDATA%\pitterpat` | Settings, including idle-coin progress, and a lock while it runs. A Store package uses the same folder name under the package AppData |
| | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | Only the unpackaged program, and only if it starts with the computer |
| | Startup apps | Only the Store package, and only if Start with computer is turned on |
| Mac | `~/Library/Application Support/pitterpat` | Settings, including idle-coin progress |
| | `~/Library/LaunchAgents` | One file, only if it starts with the computer |
| Linux | `~/.config/pitterpat` | Settings, including idle-coin progress, and on KDE the script that finds the pointer |
| | `~/.local/share/applications`, `~/.local/share/icons` | Its menu entry and icon, and a cursor theme if you choose one |
| | `~/.local/share/gnome-shell/extensions` | On GNOME, the extension that finds the pointer |
| | `~/.config/autostart` | One file, only if it starts with the computer |
| | `~/.config/environment.d` | On COSMIC, one file if you choose a cursor |

It also saves a 3D model where you tell it to, when you use `pitterpat stl`.

## What it connects to

While the settings page is open, the program listens on `127.0.0.1` only, and the browser on this computer loads the page from that address. Nothing else is contacted. At every other time the running program opens no listening socket.
