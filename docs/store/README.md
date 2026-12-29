# Desktop Freeloaders on the Microsoft Store

This folder is the Store kit for the Windows build. The packaged app is named **Desktop Freeloaders**. The program file is still `pitterpat.exe`.

## What the publisher must provide

The manifest already has the Partner Center identity:

1. **Identity Name** — `xDylin.DesktopFreeloaders`
2. **Publisher** — `CN=0E0D7373-BB64-4AF0-8FBD-03CDA7F7416F`
3. **PublisherDisplayName** — `xDylin`

Also needed:

- A Partner Center account and an app reservation named Desktop Freeloaders
- A code-signing certificate whose subject matches the Publisher string, or Store signing after upload
- The Windows 10/11 SDK, for `makeappx.exe`
- A privacy policy URL. The draft is `docs/store/privacy.md`. Host that text, then paste the URL into Partner Center

## Build the package on Windows

```powershell
cargo build --release --locked -p pitterpat
powershell -File packaging\msix\make.ps1
```

`make.ps1` copies `pitterpat.exe`, the logos, `LICENSE` and `NOTICE.md`, then runs `makeappx pack`. The unsigned file is `packaging\msix\DesktopFreeloaders.msix`. Sign it, or upload it to Partner Center and let the Store sign it.

The logos are Maine Coon portraits in `packaging/msix/Assets`.

## Why runFullTrust is required

Desktop Freeloaders is a Win32 desktop program, not a UWP app. It needs `runFullTrust` because it:

- draws layered click-through windows over the desktop
- lives in the notification tray
- reads the mouse position, the main mouse button and the wheel
- serves the settings page on `127.0.0.1` while that page is open
- writes settings under the user's AppData
- starts again from its own program file when Restart is chosen

A Store submission that asks for `runFullTrust` must say this in the restricted capability justification. Suggested text:

> Desktop Freeloaders is a packaged Win32 desktop pet. It needs runFullTrust to show a tray icon, draw transparent desktop windows, read the mouse, keep settings in AppData, open its local settings page on 127.0.0.1, and restart itself. It does not replace the system cursor, does not read the keyboard, and makes no internet connection.

## Start with the computer

The manifest declares `IdlePetsStartup`, off by default. When the app is packaged, the tray switch uses the Windows StartupTask API. The unpackaged exe still uses `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## What was not tried on a real Store PC

Installing the MSIX, the StartupTask prompt, AppData virtualization, Restart, the local settings page, and single-instance locking under a real package identity have not been run on Windows in this change. Those checks belong on a Windows machine after the Partner Center identity is filled in.
