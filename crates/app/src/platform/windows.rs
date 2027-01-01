#![allow(unsafe_code)]

use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::news::Question;
use crate::stage::{Failure, Frame, Stage, YardView};
use std::cell::RefCell;
use std::ffi::c_void;
use std::io;
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::{dangling, null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows_sys::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CTRL_BREAK_EVENT, CTRL_C_EVENT, CTRL_CLOSE_EVENT,
    CTRL_LOGOFF_EVENT, CTRL_SHUTDOWN_EVENT, SetConsoleCtrlHandler,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows_sys::Win32::UI::Input::{
    GetRawInputBuffer, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RAWMOUSE, RIDEV_INPUTSINK, RIDEV_REMOVE,
    RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::Shell::FOLDERID_RoamingAppData;
use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::BOOL;

const TRAY: u32 = WM_APP + 1;
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP: &str = "Pitterpat";
const NAME: &str = "Desktop Freeloaders";
const ALL_BUT_RAW_INPUT: u32 = QS_ALLINPUT & !QS_RAWINPUT;

#[derive(Default)]
struct Desktop {
    menu: Vec<Item>,
    orders: Vec<Order>,
    icon: Option<HICON>,
    taskbar_created: u32,
    pet: HWND,
    yards: Vec<HWND>,
    owner: HWND,
}

thread_local! {
    static DESKTOP: RefCell<Desktop> = RefCell::default();
}

const STARTUP_TASK: &str = "IdlePetsStartup";
const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;
static LEAVING: AtomicBool = AtomicBool::new(false);
static SAVE_NOW: AtomicBool = AtomicBool::new(false);
static QUIT_NOW: AtomicBool = AtomicBool::new(false);

pub struct Windows {
    window: HWND,
    owner: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    first: HGDIOBJ,
    bits: *mut u32,
    size: (i32, i32),
    capacity: (i32, i32),
    page: Option<Area>,
    drawn: Option<Area>,
    filmed: bool,
    timer: HANDLE,
    shown: bool,
    frames: u32,
    held: bool,
    pressed: bool,
    released: bool,
    listening: bool,
    scroll: f32,
    sound: Vec<u8>,
    yards: Vec<YardPane>,
}

struct YardPane {
    window: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u32,
    size: (i32, i32),
    capacity: (i32, i32),
    shown: bool,
    at: (i32, i32),
    pixels: Vec<u32>,
}

impl YardPane {
    fn new(window: HWND) -> YardPane {
        YardPane {
            window,
            dc: unsafe { CreateCompatibleDC(null_mut()) },
            bitmap: null_mut(),
            bits: null_mut(),
            size: (0, 0),
            capacity: (0, 0),
            shown: false,
            at: (0, 0),
            pixels: Vec::new(),
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn failed(what: &str) -> Failure {
    format!("{what}: {}", io::Error::last_os_error()).into()
}

pub fn prepare_console() {
    if std::env::args().len() > 1 {
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    unsafe { SetConsoleCtrlHandler(Some(on_console), 1) };
}

pub fn leaving() -> bool {
    QUIT_NOW.swap(false, Ordering::SeqCst)
}

pub fn save_now() -> bool {
    SAVE_NOW.swap(false, Ordering::SeqCst)
}

unsafe extern "system" fn on_console(kind: u32) -> BOOL {
    if matches!(
        kind,
        CTRL_C_EVENT | CTRL_BREAK_EVENT | CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT
    ) {
        SAVE_NOW.store(true, Ordering::SeqCst);
        QUIT_NOW.store(true, Ordering::SeqCst);
        1
    } else {
        0
    }
}

pub fn open() -> Result<Box<dyn Stage>, Failure> {
    Ok(Box::new(Windows::open()?))
}

fn make_icon(pixels: &[u32], side: usize, hot: Option<(usize, usize)>) -> Option<HICON> {
    let (colour, bits) = picture((side as i32, side as i32)).ok()?;
    unsafe {
        let target = std::slice::from_raw_parts_mut(bits, side * side);
        for (to, from) in target.iter_mut().zip(pixels) {
            *to = bgra(straight(*from));
        }
        let blank = vec![0u8; side * side.div_ceil(16) * 2];
        let mask = CreateBitmap(side as i32, side as i32, 1, 1, blank.as_ptr().cast());
        let (x, y) = hot.unwrap_or_default();
        let parts = ICONINFO {
            fIcon: i32::from(hot.is_none()),
            xHotspot: x as u32,
            yHotspot: y as u32,
            hbmMask: mask,
            hbmColor: colour,
        };
        let made = CreateIconIndirect(&parts);
        DeleteObject(mask);
        DeleteObject(colour);
        (!made.is_null()).then_some(made)
    }
}

pub fn browse(page: &str) -> io::Result<()> {
    if !page.starts_with("http://127.0.0.1:") {
        return Err(io::Error::other("the settings page is only opened on this computer"));
    }
    let mut child = std::process::Command::new(std::env::current_exe()?)
        .arg("open-page")
        .arg(page)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub fn release_unused() {
    unsafe {
        let heap = windows_sys::Win32::System::Memory::GetProcessHeap();
        if !heap.is_null() {
            windows_sys::Win32::System::Memory::HeapCompact(heap, 0);
        }
    }
}

pub fn show_page(page: &str) -> io::Result<()> {
    if !page.starts_with("http://127.0.0.1:") {
        return Err(io::Error::other("the settings page is only opened on this computer"));
    }
    let (open, page) = (wide("open"), wide(page));
    let done =
        unsafe { ShellExecuteW(null_mut(), open.as_ptr(), page.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    if done as isize > 32 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

pub fn random(secret: &mut [u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
    let flags = BCRYPT_USE_SYSTEM_PREFERRED_RNG;
    match unsafe { BCryptGenRandom(null_mut(), secret.as_mut_ptr(), secret.len() as u32, flags) } {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code)),
    }
}

pub fn packaged() -> bool {
    let mut len = 0u32;
    unsafe { GetCurrentPackageFullName(&mut len, null_mut()) != APPMODEL_ERROR_NO_PACKAGE }
}

pub fn roaming() -> PathBuf {
    if packaged()
        && let Some(base) = known_roaming()
    {
        return base;
    }
    std::env::var_os("APPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn known_roaming() -> Option<PathBuf> {
    unsafe {
        let mut wide_path = null_mut();
        if SHGetKnownFolderPath(&FOLDERID_RoamingAppData, 0, null_mut(), &mut wide_path) != 0
            || wide_path.is_null()
        {
            return None;
        }
        let mut len = 0usize;
        while *wide_path.add(len) != 0 {
            len += 1;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(wide_path, len));
        CoTaskMemFree(wide_path.cast());
        Some(PathBuf::from(text))
    }
}

fn watch_exit() {
    static READY: AtomicBool = AtomicBool::new(false);
    if !READY.swap(true, Ordering::SeqCst) {
        unsafe { atexit(leave_now) };
    }
}

unsafe extern "C" {
    fn atexit(done: unsafe extern "C" fn()) -> i32;
}

unsafe extern "C" fn leave_now() {
    hide_every_window();
}

fn hide_every_window() {
    let (pet, yards, owner) = DESKTOP.with(|desk| {
        desk.try_borrow().map(|d| (d.pet, d.yards.clone(), d.owner)).unwrap_or((
            null_mut(),
            Vec::new(),
            null_mut(),
        ))
    });
    unsafe {
        for yard in yards {
            if !yard.is_null() {
                ShowWindow(yard, SW_HIDE);
            }
        }
        if !pet.is_null() {
            ShowWindow(pet, SW_HIDE);
        }
        if !owner.is_null() {
            Shell_NotifyIconW(NIM_DELETE, &notice(owner));
        }
    }
}

pub fn ask(question: &Question) -> Option<bool> {
    let style = MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND | MB_TOPMOST;
    match unsafe { MessageBoxW(null_mut(), wide(&question.text).as_ptr(), wide(NAME).as_ptr(), style) } {
        IDYES => Some(true),
        IDNO => Some(false),
        _ => None,
    }
}

pub fn autostart_enabled() -> bool {
    if packaged() { startup_enabled().unwrap_or(false) } else { registry_enabled() }
}

pub fn set_autostart(on: bool) -> io::Result<()> {
    if packaged() { startup_set(on) } else { registry_set(on) }
}

fn registry_enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(APP).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == ERROR_SUCCESS
    }
}

fn registry_set(on: bool) -> io::Result<()> {
    let (key, name) = (wide(RUN_KEY), wide(APP));
    let code = if on {
        let line = wide(&format!("\"{}\"", std::env::current_exe()?.display()));
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                line.as_ptr().cast(),
                (line.len() * 2) as u32,
            )
        }
    } else {
        match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) } {
            ERROR_FILE_NOT_FOUND => ERROR_SUCCESS,
            code => code,
        }
    };
    if code == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(code as i32)) }
}

fn startup_task() -> io::Result<windows::ApplicationModel::StartupTask> {
    let _ = unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) };
    windows::ApplicationModel::StartupTask::GetAsync(&windows::core::HSTRING::from(STARTUP_TASK))
        .and_then(|op| op.get())
        .map_err(|e| io::Error::other(e.to_string()))
}

fn startup_enabled() -> io::Result<bool> {
    use windows::ApplicationModel::StartupTaskState;
    let state = startup_task()?.State().map_err(|e| io::Error::other(e.to_string()))?;
    Ok(matches!(state, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy))
}

fn startup_set(on: bool) -> io::Result<()> {
    use windows::ApplicationModel::StartupTaskState;
    let task = startup_task()?;
    if on {
        let state =
            task.RequestEnableAsync().and_then(|op| op.get()).map_err(|e| io::Error::other(e.to_string()))?;
        if matches!(state, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy) {
            Ok(())
        } else {
            Err(io::Error::other("Windows did not allow Desktop Freeloaders to start with the computer"))
        }
    } else {
        task.Disable().map_err(|e| io::Error::other(e.to_string()))
    }
}

impl Windows {
    fn open() -> Result<Windows, Failure> {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let module = GetModuleHandleW(null());
            let class = wide(APP);
            let title = wide(NAME);
            let mut kind: WNDCLASSW = zeroed();
            kind.lpfnWndProc = Some(hear);
            kind.hInstance = module;
            kind.hIcon = LoadIconW(module, dangling());
            kind.lpszClassName = class.as_ptr();
            if RegisterClassW(&kind) == 0 {
                return Err(failed("could not register the window"));
            }
            let make = |style: u32| {
                CreateWindowExW(
                    style,
                    class.as_ptr(),
                    title.as_ptr(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    null_mut(),
                    null_mut(),
                    module,
                    null(),
                )
            };
            let window = make(manners(false) | WS_EX_TOPMOST);
            let owner = make(WS_EX_TOOLWINDOW);
            let yard = make(manners(false) | WS_EX_TOPMOST);
            if window.is_null() || owner.is_null() || yard.is_null() {
                return Err(failed("could not open the window"));
            }
            SetPropW(window, wide("NonRudeHWND").as_ptr(), 1 as HANDLE);
            SetPropW(yard, wide("NonRudeHWND").as_ptr(), 1 as HANDLE);
            DESKTOP.with_borrow_mut(|d| {
                d.taskbar_created = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
                d.pet = window;
                d.yards = vec![yard];
                d.owner = owner;
            });
            watch_exit();
            SetConsoleCtrlHandler(Some(on_console), 1);
            let mut timer = CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            );
            if timer.is_null() {
                timer = CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS);
            }
            Ok(Windows {
                window,
                owner,
                dc: CreateCompatibleDC(null_mut()),
                bitmap: null_mut(),
                first: null_mut(),
                bits: null_mut(),
                size: (0, 0),
                capacity: (0, 0),
                page: None,
                drawn: None,
                filmed: false,
                timer,
                shown: false,
                frames: 0,
                held: false,
                pressed: false,
                released: false,
                listening: false,
                scroll: 0.0,
                sound: Vec::new(),
                yards: vec![YardPane::new(yard)],
            })
        }
    }

    fn resize(&mut self, size: (i32, i32)) -> Result<(), Failure> {
        let capacity = if size.0 * 2 < self.capacity.0 || size.1 * 2 < self.capacity.1 {
            size
        } else {
            held_capacity(self.capacity, size)
        };
        if self.capacity == capacity && !self.bitmap.is_null() {
            self.size = size;
            return Ok(());
        }
        let (bitmap, bits) = picture(capacity)?;
        unsafe {
            let old = SelectObject(self.dc, bitmap);
            if self.bitmap.is_null() {
                self.first = old;
            } else {
                DeleteObject(self.bitmap);
            }
        }
        self.bitmap = bitmap;
        self.bits = bits;
        self.size = size;
        self.capacity = capacity;
        self.drawn = None;
        Ok(())
    }

    fn listen_to_wheel(&mut self, on: bool) {
        let (flags, target) = if on { (RIDEV_INPUTSINK, self.owner) } else { (RIDEV_REMOVE, null_mut()) };
        let mouse = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: flags, hwndTarget: target };
        let done = unsafe { RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) } != 0;
        self.read_wheel();
        self.listening = on && done;
        self.scroll = 0.0;
    }

    fn read_wheel(&mut self) {
        let mut records = [0u64; 512];
        while self.listening {
            let mut room = size_of_val(&records) as u32;
            let header = size_of::<RAWINPUTHEADER>() as u32;
            let count = unsafe { GetRawInputBuffer(records.as_mut_ptr().cast(), &mut room, header) };
            if count == 0 || count == u32::MAX {
                return;
            }
            self.scroll += turned(&records, count);
        }
    }

    fn pump(&mut self) {
        self.read_wheel();
        unsafe {
            let mut m: MSG = zeroed();
            while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE | (ALL_BUT_RAW_INPUT << 16)) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }

    fn stack(&mut self) {
        if self.frames == 0 || !self.shown {
            self.order_pet_over_yard();
        }
        self.frames = self.frames.wrapping_add(1);
    }

    fn order_pet_over_yard(&self) {
        let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe {
            if !self.filmed {
                for pane in &self.yards {
                    if pane.shown {
                        SetWindowPos(pane.window, HWND_TOPMOST, 0, 0, 0, 0, keep);
                    }
                }
                if self.shown {
                    SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, keep);
                }
            }
            if self.shown {
                for pane in &self.yards {
                    if pane.shown {
                        SetWindowPos(pane.window, self.window, 0, 0, 0, 0, keep);
                    }
                }
            }
        }
    }

    fn ensure_yards(&mut self, count: usize) -> Result<(), Failure> {
        while self.yards.len() < count {
            let yard = unsafe {
                CreateWindowExW(
                    manners(false) | WS_EX_TOPMOST,
                    wide(APP).as_ptr(),
                    wide(NAME).as_ptr(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    null_mut(),
                    null_mut(),
                    GetModuleHandleW(null()),
                    null(),
                )
            };
            if yard.is_null() {
                return Err(failed("could not open the yard"));
            }
            unsafe { SetPropW(yard, wide("NonRudeHWND").as_ptr(), 1 as HANDLE) };
            self.yards.push(YardPane::new(yard));
        }
        DESKTOP.with_borrow_mut(|d| d.yards = self.yards.iter().map(|pane| pane.window).collect());
        Ok(())
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        hide_every_window();
        unsafe {
            PlaySoundW(null(), null_mut(), 0);
            for pane in &self.yards {
                DestroyWindow(pane.window);
                if !pane.bitmap.is_null() {
                    DeleteObject(pane.bitmap);
                }
                DeleteDC(pane.dc);
            }
            DestroyWindow(self.window);
            DestroyWindow(self.owner);
            if !self.bitmap.is_null() {
                SelectObject(self.dc, self.first);
                DeleteObject(self.bitmap);
            }
            DeleteDC(self.dc);
        }
    }
}

fn turned(records: &[u64], count: u32) -> f32 {
    let mut at = 0;
    let mut sum = 0.0;
    for _ in 0..count {
        let Some(record) = records.get(at..).filter(|r| size_of_val(*r) >= size_of::<RAWINPUT>()) else {
            break;
        };
        let record = unsafe { &*record.as_ptr().cast::<RAWINPUT>() };
        if record.header.dwType == RIM_TYPEMOUSE {
            sum += notches(unsafe { &record.data.mouse });
        }
        at += (record.header.dwSize as usize).div_ceil(size_of::<u64>()).max(1);
    }
    sum
}

fn notches(mouse: &RAWMOUSE) -> f32 {
    let buttons = unsafe { mouse.Anonymous.Anonymous };
    if u32::from(buttons.usButtonFlags) & RI_MOUSE_WHEEL == 0 {
        return 0.0;
    }
    -f32::from(buttons.usButtonData as i16) / WHEEL_DELTA as f32
}

fn picture((w, h): (i32, i32)) -> Result<(HBITMAP, *mut u32), Failure> {
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            return Err(failed("could not make a picture"));
        }
        Ok((bitmap, bits.cast()))
    }
}

fn monitors() -> Vec<Screen> {
    let mut screens: Vec<Screen> = Vec::new();
    unsafe {
        EnumDisplayMonitors(null_mut(), null(), Some(collect), &raw mut screens as LPARAM);
    }
    screens
}

fn covers(area: Area, screen: &Screen) -> bool {
    area.left <= screen.x as i32
        && area.top <= screen.y as i32
        && area.right >= (screen.x + screen.w) as i32
        && area.bottom >= (screen.y + screen.h) as i32
}

fn overlaps(a: Area, b: Area) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

fn sheet(area: Area, screens: &[Screen]) -> Area {
    let mut cover: Option<Area> = None;
    for screen in screens {
        let monitor = Area::of(screen);
        if overlaps(area, monitor) {
            cover = Some(cover.map_or(monitor, |held| held.around(monitor)));
        }
    }
    cover.map_or(area, |held| area.clip(held))
}

fn page_for(pet: Area, _screen: &Screen, _filmed: bool, screens: &[Screen]) -> Area {
    let page = sheet(pet, screens);
    let page = if page.size().0 > 0 && page.size().1 > 0 { page } else { pet };
    shy(page, screens)
}

fn shy(mut area: Area, screens: &[Screen]) -> Area {
    for screen in screens {
        let monitor = Area::of(screen);
        if covers(area, screen) && area.right - area.left > 1 && area.bottom - area.top > 1 {
            if area.right > monitor.right || area.left < monitor.left {
                area.right = area.right.min(monitor.right) - 1;
            } else {
                area.bottom = monitor.bottom - 1;
            }
        }
    }
    area
}

fn held_capacity(capacity: (i32, i32), need: (i32, i32)) -> (i32, i32) {
    (capacity.0.max(need.0), capacity.1.max(need.1))
}

fn manners(filmed: bool) -> u32 {
    let role = if filmed { WS_EX_APPWINDOW } else { WS_EX_TOOLWINDOW };
    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | role
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Area {
    fn at(left: i32, top: i32, w: i32, h: i32) -> Area {
        Area { left, top, right: left + w, bottom: top + h }
    }

    fn of(s: &Screen) -> Area {
        Area::at(s.x as i32, s.y as i32, s.w as i32, s.h as i32)
    }

    fn size(self) -> (i32, i32) {
        (self.right - self.left, self.bottom - self.top)
    }

    fn seen_from(self, page: Area) -> Area {
        Area::at(self.left - page.left, self.top - page.top, self.size().0, self.size().1)
    }

    fn clipped(self, (w, h): (i32, i32)) -> Area {
        let (left, top) = (self.left.clamp(0, w), self.top.clamp(0, h));
        Area { left, top, right: self.right.clamp(left, w), bottom: self.bottom.clamp(top, h) }
    }

    fn clip(self, other: Area) -> Area {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        Area {
            left,
            top,
            right: self.right.min(other.right).max(left),
            bottom: self.bottom.min(other.bottom).max(top),
        }
    }

    fn around(self, other: Area) -> Area {
        Area {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

struct Page<'a> {
    pixels: &'a mut [u32],
    stride: i32,
    size: (i32, i32),
}

impl Page<'_> {
    fn row(&mut self, y: i32, area: Area) -> &mut [u32] {
        let start = (y * self.stride) as usize;
        &mut self.pixels[start + area.left as usize..start + area.right as usize]
    }

    fn redraw(&mut self, old: Option<Area>, spot: Area, picture: &[u32]) -> (Area, Area) {
        let new = spot.clipped(self.size);
        let dirty = old.map_or(new, |o| o.around(new));
        if let Some(old) = old.filter(|o| o.around(new) != new) {
            for y in old.top..old.bottom {
                self.row(y, old).fill(0);
            }
        }
        let across = spot.size().0.max(1) as usize;
        let skip = (new.left - spot.left) as usize;
        for (y, from) in (spot.top..).zip(picture.chunks_exact(across)) {
            if (new.top..new.bottom).contains(&y) {
                for (to, from) in self.row(y, new).iter_mut().zip(&from[skip..]) {
                    *to = bgra(*from);
                }
            }
        }
        (new, dirty)
    }
}

fn bgra(p: u32) -> u32 {
    (p & 0xFF00_FF00) | ((p & 0xFF) << 16) | ((p >> 16) & 0xFF)
}

fn straight(p: u32) -> u32 {
    let a = p >> 24;
    if a == 0 {
        return 0;
    }
    let part = |shift: u32| ((((p >> shift) & 255) * 255 / a).min(255)) << shift;
    part(0) | part(8) | part(16) | (a << 24)
}

fn notice(owner: HWND) -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = unsafe { zeroed() };
    n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = owner;
    n.uID = 1;
    n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    n.uCallbackMessage = TRAY;
    for (to, from) in n.szTip.iter_mut().zip(wide(NAME)) {
        *to = from;
    }
    n
}

fn put_icon(owner: HWND) {
    let Some(icon) = DESKTOP.with_borrow(|d| d.icon) else {
        return;
    };
    let mut n = notice(owner);
    n.hIcon = icon;
    unsafe {
        if Shell_NotifyIconW(NIM_MODIFY, &n) == 0 {
            Shell_NotifyIconW(NIM_ADD, &n);
        }
    }
}

fn fill(menu: HMENU, items: &[Item], orders: &mut Vec<Order>) {
    for item in items {
        unsafe {
            match item {
                Item::Line => {
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                }
                Item::Group(name, inside) => {
                    let sub = CreatePopupMenu();
                    fill(sub, inside, orders);
                    AppendMenuW(menu, MF_POPUP, sub as usize, wide(name).as_ptr());
                }
                Item::Pick(name, on, order) | Item::Tick(name, on, order) => {
                    orders.push(*order);
                    let mark = if *on { MF_CHECKED } else { MF_UNCHECKED };
                    AppendMenuW(menu, MF_STRING | mark, orders.len(), wide(name).as_ptr());
                }
                Item::Act(name, order) => {
                    orders.push(*order);
                    AppendMenuW(menu, MF_STRING, orders.len(), wide(name).as_ptr());
                }
            }
        }
    }
}

fn open_menu(owner: HWND) {
    let items = DESKTOP.with_borrow(|d| d.menu.clone());
    let mut orders = Vec::new();
    unsafe {
        let menu = CreatePopupMenu();
        fill(menu, &items, &mut orders);
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(owner);
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, at.x, at.y, 0, owner, null());
        PostMessageW(owner, WM_NULL, 0, 0);
        DestroyMenu(menu);
        if let Some(order) = (picked as usize).checked_sub(1).and_then(|i| orders.get(i)) {
            DESKTOP.with_borrow_mut(|d| d.orders.push(*order));
        }
    }
}

unsafe extern "system" fn hear(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let taskbar = DESKTOP.with(|d| d.try_borrow().map_or(0, |d| d.taskbar_created));
    match message {
        TRAY => {
            if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) {
                open_menu(window);
            }
            0
        }
        WM_QUERYENDSESSION => {
            SAVE_NOW.store(true, Ordering::SeqCst);
            1
        }
        WM_CLOSE | WM_ENDSESSION if message != WM_ENDSESSION || w != 0 => {
            hide_every_window();
            SAVE_NOW.store(true, Ordering::SeqCst);
            QUIT_NOW.store(true, Ordering::SeqCst);
            DESKTOP.with_borrow_mut(|d| d.orders.push(Order::Quit));
            1
        }
        WM_ENDSESSION => {
            LEAVING.store(false, Ordering::SeqCst);
            0
        }
        m if m == taskbar && m != 0 => {
            let owner = DESKTOP.with_borrow(|d| d.owner);
            put_icon(owner);
            0
        }
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
    unsafe {
        let screens = &mut *(list as *mut Vec<Screen>);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            let (mut dx, mut dy) = (96, 96);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let r = info.rcMonitor;
            let screen = Screen {
                x: r.left.into(),
                y: r.top.into(),
                w: (r.right - r.left).into(),
                h: (r.bottom - r.top).into(),
                scale: f64::from(dx) / 96.0,
                density: 1.0,
            };
            let first = if info.dwFlags & MONITORINFOF_PRIMARY != 0 { 0 } else { screens.len() };
            screens.insert(first, screen);
        }
        1
    }
}

impl Stage for Windows {
    fn desk(&mut self) -> Desk {
        Desk::new(monitors())
    }

    fn pointer(&mut self) -> Option<(f64, f64)> {
        unsafe {
            let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
            let state = GetAsyncKeyState(button.into()) as u16;
            let down = state & 0x8000 != 0;
            self.pressed |= (down || state & 1 != 0) && !self.held;
            self.released |= self.held && !down;
            self.held = down;
            let mut at = POINT { x: 0, y: 0 };
            (GetCursorPos(&mut at) != 0).then(|| (at.x.into(), at.y.into()))
        }
    }

    fn clicked(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
    }

    fn released(&mut self) -> bool {
        std::mem::take(&mut self.released)
    }

    fn held(&self) -> bool {
        self.held
    }

    fn scrolled(&mut self) -> f32 {
        std::mem::take(&mut self.scroll)
    }

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        let pet = Area::at(f.left, f.top, f.canvas.width as i32, f.canvas.height as i32);
        let screens = monitors();
        let page = page_for(pet, &f.screen, self.filmed, &screens);
        let (w, h) = page.size();
        self.resize((w, h))?;
        let stride = self.capacity.0;
        let pixels = unsafe {
            std::slice::from_raw_parts_mut(self.bits, (self.capacity.0 * self.capacity.1) as usize)
        };
        let (drawn, dirty) =
            Page { pixels, stride, size: (w, h) }.redraw(self.drawn, pet.seen_from(page), &f.canvas.pixels);
        self.drawn = Some(drawn);
        let whole = !self.shown || self.page != Some(page);
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (at, from, size) =
            (POINT { x: page.left, y: page.top }, POINT { x: 0, y: 0 }, SIZE { cx: w, cy: h });
        let dirty = RECT { left: dirty.left, top: dirty.top, right: dirty.right, bottom: dirty.bottom };
        let update = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            hdcDst: null_mut(),
            pptDst: &at,
            psize: &size,
            hdcSrc: self.dc,
            pptSrc: &from,
            crKey: 0,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: if whole { null() } else { &dirty },
        };
        let updated = unsafe { UpdateLayeredWindowIndirect(self.window, &update) } != 0;
        if !updated {
            eprintln!("pitterpat: UpdateLayeredWindow failed {}", unsafe { GetLastError() });
        }
        self.page = updated.then_some(page).or(self.page);
        if !self.shown {
            unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
            self.shown = true;
            self.frames = 0;
            self.listen_to_wheel(true);
        }
        self.stack();
        Ok(())
    }

    fn hide(&mut self) {
        unsafe { ShowWindow(self.window, SW_HIDE) };
        self.shown = false;
        self.listen_to_wheel(false);
    }

    fn film(&mut self, on: bool) {
        if self.filmed == on {
            return;
        }
        self.hide();
        self.filmed = on;
        unsafe { SetWindowLongPtrW(self.window, GWL_EXSTYLE, manners(on) as isize) };
        self.order_pet_over_yard();
    }

    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize) {
        let made = make_icon(&icon, side, None);
        let old = DESKTOP.with_borrow_mut(|d| {
            d.menu = items;
            std::mem::replace(&mut d.icon, made)
        });
        put_icon(self.owner);
        if let Some(old) = old {
            unsafe { DestroyIcon(old) };
        }
    }

    fn orders(&mut self) -> Vec<Order> {
        DESKTOP.with_borrow_mut(|d| std::mem::take(&mut d.orders))
    }

    fn wait(&mut self, time: Duration) -> Result<(), Failure> {
        let end = Instant::now() + time;
        self.pump();
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() || DESKTOP.with_borrow(|d| !d.orders.is_empty()) {
                return Ok(());
            }
            unsafe {
                let due = -((left.as_nanos() / 100).max(1) as i64);
                let armed =
                    !self.timer.is_null() && SetWaitableTimer(self.timer, &due, 0, None, null(), 0) != 0;
                let (count, spare) = if armed { (1, INFINITE) } else { (0, left.as_millis().max(1) as u32) };
                MsgWaitForMultipleObjectsEx(
                    count,
                    &self.timer,
                    spare,
                    ALL_BUT_RAW_INPUT,
                    MWMO_INPUTAVAILABLE,
                );
            }
            self.pump();
        }
    }

    fn sound(&mut self, wav: Vec<u8>) {
        unsafe {
            PlaySoundW(null(), null_mut(), 0);
            self.sound = wav;
            PlaySoundW(self.sound.as_ptr().cast(), null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
    }

    fn show_yards(&mut self, yards: &[YardView<'_>]) -> Result<(), Failure> {
        self.ensure_yards(yards.len().max(1))?;
        for (index, view) in yards.iter().enumerate() {
            show_yard_pane(&mut self.yards[index], view)?;
        }
        for pane in self.yards.iter_mut().skip(yards.len()) {
            free_yard_pane(pane);
        }
        self.order_pet_over_yard();
        Ok(())
    }

    fn catch_yard(&mut self, catch: bool) {
        unsafe {
            for pane in &self.yards {
                let style = GetWindowLongPtrW(pane.window, GWL_EXSTYLE) as u32;
                let next = if catch { style & !WS_EX_TRANSPARENT } else { style | WS_EX_TRANSPARENT };
                if next != style {
                    SetWindowLongPtrW(pane.window, GWL_EXSTYLE, next as isize);
                }
            }
            self.order_pet_over_yard();
        }
    }

    fn hide_yard(&mut self) {
        self.catch_yard(false);
        for pane in &mut self.yards {
            free_yard_pane(pane);
        }
    }
}

fn free_yard_pane(pane: &mut YardPane) {
    if pane.shown {
        unsafe { ShowWindow(pane.window, SW_HIDE) };
        pane.shown = false;
    }
    unsafe {
        if !pane.bitmap.is_null() {
            DeleteObject(pane.bitmap);
        }
    }
    pane.bitmap = null_mut();
    pane.bits = null_mut();
    pane.size = (0, 0);
    pane.capacity = (0, 0);
    pane.pixels.clear();
    pane.pixels.shrink_to_fit();
}

fn show_yard_pane(pane: &mut YardPane, view: &YardView<'_>) -> Result<(), Failure> {
    let pixels = view.pixels;
    let width = view.width;
    let height = view.height;
    let left = view.left;
    let top = view.top;
    let source = Area::at(left, top, width as i32, height as i32);
    let screens = monitors();
    let shown = shy(sheet(source, &screens), &screens);
    let size = shown.size();
    let skip_x = (shown.left - left).max(0) as usize;
    let skip_y = (shown.top - top).max(0) as usize;
    let left = shown.left;
    let top = shown.top;
    if pane.shown && pane.size == size && pane.at == (left, top) && pane.pixels == pixels {
        return Ok(());
    }
    let moved = pane.size != size || pane.at != (left, top) || !pane.shown;
    let capacity = if size.0 * 2 < pane.capacity.0 || size.1 * 2 < pane.capacity.1 {
        size
    } else {
        held_capacity(pane.capacity, size)
    };
    if pane.capacity != capacity || pane.bitmap.is_null() {
        let (bitmap, bits) = picture(capacity)?;
        unsafe {
            SelectObject(pane.dc, bitmap);
            if !pane.bitmap.is_null() {
                DeleteObject(pane.bitmap);
            }
        }
        pane.bitmap = bitmap;
        pane.bits = bits;
        pane.capacity = capacity;
    }
    pane.size = size;
    let stride = pane.capacity.0 as usize;
    let dest = unsafe { std::slice::from_raw_parts_mut(pane.bits, stride * pane.capacity.1 as usize) };
    let mut dirty = Area::at(0, 0, size.0, size.1);
    if !moved && pane.pixels.len() == pixels.len() {
        dirty = Area { left: size.0, top: size.1, right: 0, bottom: 0 };
        for y in 0..size.1 as usize {
            let row = (y + skip_y) * width + skip_x;
            for x in 0..size.0 as usize {
                if pixels[row + x] != pane.pixels[row + x] {
                    dirty.left = dirty.left.min(x as i32);
                    dirty.top = dirty.top.min(y as i32);
                    dirty.right = dirty.right.max(x as i32 + 1);
                    dirty.bottom = dirty.bottom.max(y as i32 + 1);
                }
            }
        }
        if dirty.right <= dirty.left || dirty.bottom <= dirty.top {
            pane.pixels.clear();
            pane.pixels.extend_from_slice(pixels);
            return Ok(());
        }
    }
    for y in dirty.top..dirty.bottom {
        let from = (y as usize + skip_y) * width + skip_x + dirty.left as usize;
        let to = y as usize * stride + dirty.left as usize;
        let wide = (dirty.right - dirty.left) as usize;
        for (to, from) in dest[to..to + wide].iter_mut().zip(&pixels[from..from + wide]) {
            *to = bgra(*from);
        }
    }
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let at = POINT { x: left, y: top };
    let from = POINT { x: 0, y: 0 };
    let extent = SIZE { cx: size.0, cy: size.1 };
    let dirty = RECT { left: dirty.left, top: dirty.top, right: dirty.right, bottom: dirty.bottom };
    let update = UPDATELAYEREDWINDOWINFO {
        cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
        hdcDst: null_mut(),
        pptDst: &at,
        psize: &extent,
        hdcSrc: pane.dc,
        pptSrc: &from,
        crKey: 0,
        pblend: &blend,
        dwFlags: ULW_ALPHA,
        prcDirty: if moved { null() } else { &dirty },
    };
    unsafe {
        if UpdateLayeredWindowIndirect(pane.window, &update) == 0 {
            eprintln!("pitterpat: yard UpdateLayeredWindow failed {}", GetLastError());
        }
        if !pane.shown {
            ShowWindow(pane.window, SW_SHOWNOACTIVATE);
            pane.shown = true;
        }
    }
    pane.at = (left, top);
    pane.pixels.clear();
    pane.pixels.extend_from_slice(pixels);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(flags: u32, data: i16) -> RAWINPUT {
        let mut record: RAWINPUT = unsafe { zeroed() };
        record.header.dwType = RIM_TYPEMOUSE;
        record.header.dwSize = size_of::<RAWINPUT>() as u32;
        record.data.mouse.Anonymous.Anonymous.usButtonFlags = flags as u16;
        record.data.mouse.Anonymous.Anonymous.usButtonData = data as u16;
        record
    }

    #[test]
    fn wheel_records_add_up_and_moves_and_sideways_wheels_do_not_count() {
        let sent = [
            record(RI_MOUSE_WHEEL, -120),
            record(0, 0),
            record(RI_MOUSE_HWHEEL, -120),
            record(RI_MOUSE_WHEEL, -60),
            record(RI_MOUSE_WHEEL, 240),
        ];
        let mut records = [0u64; 64];
        unsafe {
            std::ptr::copy_nonoverlapping(sent.as_ptr(), records.as_mut_ptr().cast(), sent.len());
        }
        assert_eq!(turned(&records, 1), 1.0);
        assert_eq!(turned(&records, 4), 1.5);
        assert_eq!(turned(&records, 5), -0.5);
        assert_eq!(turned(&records[..size_of::<RAWINPUT>() / 8], 5), 1.0);
    }

    #[test]
    fn a_moving_mouse_never_wakes_the_program() {
        assert_eq!(ALL_BUT_RAW_INPUT & QS_RAWINPUT, 0);
        assert_eq!(ALL_BUT_RAW_INPUT | QS_RAWINPUT, QS_ALLINPUT);
    }

    #[test]
    fn the_windows_build_does_not_replace_the_system_cursor() {
        let src = include_str!("windows.rs");
        assert!(!src.contains(concat!("SetSystem", "Cursor(")));
        assert!(!src.contains(concat!("SPI_SET", "CURSORS")));
    }

    #[test]
    fn opening_settings_does_not_load_the_browser_inside_this_process() {
        let src = include_str!("windows.rs");
        let browse =
            src.split("pub fn browse").nth(1).unwrap().split("pub fn release_unused").next().unwrap();
        assert!(browse.contains("open-page"), "{browse}");
        assert!(!browse.contains("ShellExecuteW"), "{browse}");
        let show = src.split("pub fn show_page").nth(1).unwrap().split("pub fn random").next().unwrap();
        assert!(show.contains("ShellExecuteW"), "{show}");
    }

    #[test]
    fn explorer_restart_puts_the_tray_icon_back_on_the_owner_window() {
        let src = include_str!("windows.rs");
        let hear = src.split("unsafe extern \"system\" fn hear").nth(1).unwrap();
        let taskbar = hear.split("m if m == taskbar").nth(1).unwrap().split("_ =>").next().unwrap();
        assert!(taskbar.contains("d.owner"), "{taskbar}");
        assert!(!taskbar.contains("put_icon(window)"), "{taskbar}");
    }

    #[test]
    fn shutdown_asks_the_loop_to_save_before_it_quits() {
        let src = include_str!("windows.rs");
        let hear = src.split("unsafe extern \"system\" fn hear").nth(1).unwrap();
        let query = hear.split("WM_QUERYENDSESSION =>").nth(1).unwrap().split("WM_CLOSE").next().unwrap();
        assert!(query.contains("SAVE_NOW"), "{query}");
        assert!(!query.contains("Order::Quit"), "{query}");
        let ending =
            hear.split("WM_CLOSE | WM_ENDSESSION").nth(1).unwrap().split("WM_ENDSESSION =>").next().unwrap();
        assert!(ending.contains("SAVE_NOW") && ending.contains("Order::Quit"), "{ending}");
        assert!(src.contains("SetConsoleCtrlHandler"));
        assert!(src.contains("CTRL_SHUTDOWN_EVENT") && src.contains("CTRL_LOGOFF_EVENT"));
    }

    #[test]
    fn the_yard_stays_above_other_windows_and_under_the_pet() {
        let src = include_str!("windows.rs");
        let order = src.split("fn order_pet_over_yard").nth(1).unwrap().split("impl Drop").next().unwrap();
        assert!(order.contains("HWND_TOPMOST") && order.contains("SWP_NOACTIVATE"), "{order}");
        assert!(order.contains("self.yards") && order.contains("self.window"), "{order}");
        assert!(order.contains("SetWindowPos(pane.window, self.window"), "{order}");
        let show = src.split("fn show_yards").nth(1).unwrap().split("fn hide_yard").next().unwrap();
        assert!(show.contains("order_pet_over_yard"), "{show}");
        let film = src.split("fn film").nth(1).unwrap().split("fn tray").next().unwrap();
        assert!(film.contains("order_pet_over_yard"), "{film}");
    }

    #[test]
    fn a_packaged_copy_uses_the_startup_task_and_not_the_run_key() {
        let src = include_str!("windows.rs");
        assert!(src.contains("IdlePetsStartup"));
        assert!(src.contains("GetCurrentPackageFullName"));
        assert!(src.contains("SHGetKnownFolderPath"));
        let packaged = src
            .split("pub fn autostart_enabled")
            .nth(1)
            .unwrap()
            .split("fn registry_enabled")
            .next()
            .unwrap();
        assert!(packaged.contains("startup_enabled"));
        assert!(packaged.contains("startup_set"));
        assert!(!packaged.contains("RegSetKeyValueW"));
    }

    #[test]
    fn colours_swap_red_and_blue_and_keep_alpha() {
        assert_eq!(bgra(0x80_11_22_33), 0x80_33_22_11);
    }

    #[test]
    fn a_filmed_window_is_an_app_window_because_windows_refuses_to_capture_others() {
        assert_eq!(manners(true) & (WS_EX_APPWINDOW | WS_EX_TOOLWINDOW), WS_EX_APPWINDOW);
        assert_eq!(manners(false) & (WS_EX_APPWINDOW | WS_EX_TOOLWINDOW), WS_EX_TOOLWINDOW);
        let quiet = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        assert!([true, false].iter().all(|on| manners(*on) & quiet == quiet));
    }

    #[test]
    fn a_window_never_covers_a_whole_monitor() {
        let screen = Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 };
        let full = shy(Area::at(0, 0, 1920, 1080), &[screen]);
        assert!(!covers(full, &screen));
        assert_eq!(full.size(), (1920, 1079));
        let bigger = shy(Area::at(-40, -20, 2100, 1200), &[screen]);
        assert!(!covers(bigger, &screen));
        let small = Area::at(100, 80, 240, 220);
        assert_eq!(shy(small, &[screen]), small);
    }

    #[test]
    fn a_canvas_bigger_than_the_screen_uses_the_screen_page() {
        let screen = Screen { x: 0.0, y: 0.0, w: 1280.0, h: 720.0, scale: 1.0, density: 1.0 };
        let wide = (680.0 * 2.5f32).ceil() as i32;
        let tall = (680.0 * 2.35f32).ceil() as i32 + (680.0 * 0.55f32).ceil() as i32;
        assert!(wide as f64 > screen.w && tall as f64 > screen.h);
        let pet = Area::at(-200, -400, wide, tall);
        let page = page_for(pet, &screen, false, &[screen]);
        assert!(!covers(page, &screen));
        assert!(page.size().0 <= 1280 && page.size().1 < 720, "{page:?}");
        let small = Area::at(40, 50, 240, 220);
        assert_eq!(page_for(small, &screen, false, &[screen]), small);
        let filmed = page_for(pet, &screen, true, &[screen]);
        assert_eq!(filmed, page_for(pet, &screen, false, &[screen]));
        assert!(filmed.size().0 <= 1280 && filmed.size().1 < 720, "{filmed:?}");
        assert!(filmed.size().0 <= wide && filmed.size().1 <= tall, "{filmed:?}");
        let tiny = Area::at(40, 50, 240, 226);
        let page = page_for(tiny, &screen, false, &[screen]);
        assert_eq!(page, tiny);
        assert_ne!(page.size(), (1920, 1079));
    }

    fn desk() -> [Screen; 3] {
        [
            Screen { x: -1920.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 },
            Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 },
            Screen { x: 1920.0, y: 0.0, w: 1080.0, h: 1920.0, scale: 1.0, density: 1.0 },
        ]
    }

    fn canvas_at(x: f64, y: f64, pet: f32) -> Area {
        let width = (pet * 2.5).ceil() as i32;
        let height = (pet * 2.35).ceil() as i32 + (pet * 0.55).ceil() as i32;
        let left = (x - f64::from(width) * 0.5).floor() as i32;
        let top = (y - f64::from(height) * 0.74).floor() as i32;
        Area::at(left, top, width, height)
    }

    #[test]
    fn a_large_pet_stays_on_its_page_across_the_three_monitors() {
        let screens = desk();
        for pet_px in [480.0, 680.0] {
            let path = (-80..80)
                .map(|x| (f64::from(x), 540.0))
                .chain((0..40).map(|y| (960.0, f64::from(y * 8))))
                .chain((1800..2000).map(|x| (f64::from(x), 540.0)))
                .chain((1860..2100).map(|x| (f64::from(x), 200.0)));
            for (x, y) in path {
                let screen = screens.iter().copied().find(|screen| screen.contains(x, y)).unwrap();
                let pet = canvas_at(x, y, pet_px);
                let page = page_for(pet, &screen, false, &screens);
                let (w, h) = page.size();
                assert!(w > 0 && h > 0, "{pet_px} at {x},{y} page {page:?}");
                assert!(
                    x >= f64::from(page.left)
                        && x < f64::from(page.right)
                        && y >= f64::from(page.top)
                        && y < f64::from(page.bottom),
                    "{pet_px} at {x},{y} left page {page:?}"
                );
                let spot = pet.seen_from(page);
                let src = (page.left - pet.left, page.top - pet.top);
                assert!(spot.left + pet.size().0 > 0 && spot.top + pet.size().1 > 0, "{src:?}");
                let mut pixels = vec![0; (w * h) as usize];
                let picture = vec![0xFF_20_40_80; (pet.size().0 * pet.size().1) as usize];
                let (_, _) =
                    Page { pixels: &mut pixels, stride: w, size: (w, h) }.redraw(None, spot, &picture);
                let cx = (x.floor() as i32 - page.left).clamp(0, w - 1);
                let cy = (y.floor() as i32 - page.top).clamp(0, h - 1);
                let painted = pixels[(cy * w + cx) as usize] != 0;
                assert!(painted, "{pet_px} at {x},{y} page {page:?} spot {spot:?} source {src:?}");
            }
        }
        let screen = screens[1];
        let pet = canvas_at(8.0, 540.0, 680.0);
        let page = page_for(pet, &screen, false, &screens);
        assert!(page.size().0 > 0 && page.size().1 > 0, "{page:?}");
        assert!(page.left < 0 && page.right > 0, "{page:?}");
        assert!(8.0 >= f64::from(page.left) && 8.0 < f64::from(page.right));
        assert_eq!(held_capacity((1920, 1080), (1800, 1000)), (1920, 1080));
        assert_eq!(held_capacity((1920, 1080), (800, 400)), (1920, 1080));
        assert_eq!(held_capacity((800, 400), (1920, 1080)), (1920, 1080));
    }

    #[test]
    fn a_big_page_holds_the_picture_once_and_only_what_changed_is_sent() {
        let (size, picture) = ((9, 7), [0xFF_00_00_01; 6]);
        let mut pixels = [0; 63];
        let mut old = None;
        for (left, top) in [(3, 3), (4, 3), (4, 3), (-1, -1), (7, 6), (20, 20), (2, 2)] {
            let before = pixels;
            let spot = Area::at(left, top, 3, 2);
            let (new, dirty) = Page { pixels: &mut pixels, stride: size.0, size }.redraw(old, spot, &picture);
            for (i, (now, before)) in pixels.iter().zip(before).enumerate() {
                let (x, y) = (i as i32 % size.0, i as i32 / size.0);
                let inside = |a: Area| x >= a.left && x < a.right && y >= a.top && y < a.bottom;
                assert_eq!(*now != 0, inside(spot), "{x},{y} with the pet at {left},{top}");
                assert!(*now == before || inside(dirty), "{x},{y} changed outside {dirty:?}");
            }
            old = Some(new);
        }
    }

    #[test]
    fn a_page_that_fits_the_picture_is_simply_filled() {
        let mut pixels = [9; 4];
        let spot = Area::at(0, 0, 2, 2);
        let (new, dirty) =
            Page { pixels: &mut pixels, stride: 2, size: (2, 2) }.redraw(None, spot, &[1, 2, 3, 4]);
        assert_eq!((new, dirty, pixels), (spot, spot, [1, 2, 3, 4].map(bgra)));
    }

    #[test]
    fn icons_lose_their_premultiplication() {
        assert_eq!(straight(0x80_40_20_00), 0x80_7F_3F_00);
        assert_eq!(straight(0), 0);
    }
}
