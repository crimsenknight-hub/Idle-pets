#![allow(unsafe_code)]

use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::news::Question;
use crate::stage::{Failure, Frame, Stage};
use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::{Duration, Instant};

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
    let mut child = std::process::Command::new("open")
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

pub fn ask(question: &Question) -> Option<bool> {
    let script = format!(
        "display dialog \"{}\" with title \"Pitterpat\" buttons {{\"{}\", \"{}\"}} default button 2",
        question.text, question.no, question.yes
    );
    let answer = std::process::Command::new("osascript").args(["-e", &script]).output().ok()?;
    let answer = String::from_utf8_lossy(&answer.stdout).into_owned();
    let chose = |button: &str| answer.trim().ends_with(&format!("button returned:{button}"));
    (chose(question.yes) || chose(question.no)).then(|| chose(question.yes))
}

pub fn open() -> Result<Box<dyn Stage>, Failure> {
    let main = MainThreadMarker::new().ok_or("the pet must start on the main thread")?;
    Ok(Box::new(Mac::open(main)))
}

#[derive(Default)]
struct Choices {
    offered: RefCell<Vec<Order>>,
    picked: RefCell<Vec<Order>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PitterpatPicker"]
    #[ivars = Choices]
    struct Picker;

    unsafe impl NSObjectProtocol for Picker {}

    impl Picker {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            let order = self.ivars().offered.borrow().get(item.tag() as usize).copied();
            self.ivars().picked.borrow_mut().extend(order);
        }
    }
);

impl Picker {
    fn new(main: MainThreadMarker) -> Retained<Picker> {
        let this = Picker::alloc(main).set_ivars(Choices::default());
        unsafe { msg_send![super(this), init] }
    }
}

pub struct Mac {
    main: MainThreadMarker,
    app: Retained<NSApplication>,
    window: Retained<NSWindow>,
    view: Retained<NSImageView>,
    status: Retained<NSStatusItem>,
    picker: Retained<Picker>,
    sound: Option<Retained<NSSound>>,
    _awake: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    top: f64,
    shown: bool,
    held: bool,
    pressed: bool,
    released: bool,
    wheel: Option<Retained<AnyObject>>,
    scroll: Rc<Cell<f32>>,
}

impl Mac {
    fn open(main: MainThreadMarker) -> Mac {
        autoreleasepool(|_| {
            let app = NSApplication::sharedApplication(main);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            app.finishLaunching();
            let area = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
            let window = unsafe {
                NSWindow::initWithContentRect_styleMask_backing_defer(
                    NSWindow::alloc(main),
                    area,
                    NSWindowStyleMask::Borderless,
                    NSBackingStoreType::Buffered,
                    false,
                )
            };
            unsafe { window.setReleasedWhenClosed(false) };
            window.setOpaque(false);
            window.setBackgroundColor(Some(&NSColor::clearColor()));
            window.setHasShadow(false);
            window.setIgnoresMouseEvents(true);
            window.setLevel(NSStatusWindowLevel);
            window.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
            let view = NSImageView::initWithFrame(NSImageView::alloc(main), area);
            view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
            window.setContentView(Some(&view));
            let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
            let awake = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
                NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
                &NSString::from_str("the pet is walking"),
            );
            Mac {
                main,
                app,
                window,
                view,
                status,
                picker: Picker::new(main),
                sound: None,
                _awake: awake,
                top: 0.0,
                shown: false,
                held: false,
                pressed: false,
                released: false,
                wheel: None,
                scroll: Rc::default(),
            }
        })
    }

    fn listen_to_wheel(&mut self, on: bool) {
        if let Some(old) = self.wheel.take() {
            unsafe { NSEvent::removeMonitor(&old) };
        }
        self.scroll.set(0.0);
        if on {
            let scroll = self.scroll.clone();
            let turned = RcBlock::new(move |event: NonNull<NSEvent>| {
                let event = unsafe { event.as_ref() };
                let turn = notches(event.scrollingDeltaY(), event.hasPreciseScrollingDeltas());
                scroll.set(scroll.get() + turn);
            });
            self.wheel =
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &turned);
        }
    }

    fn menu(&self, items: &[Item], offered: &mut Vec<Order>) -> Retained<NSMenu> {
        let menu = NSMenu::new(self.main);
        menu.setAutoenablesItems(false);
        for item in items {
            let (name, ticked, order) = match item {
                Item::Line => {
                    menu.addItem(&NSMenuItem::separatorItem(self.main));
                    continue;
                }
                Item::Group(name, inside) => {
                    let entry = NSMenuItem::new(self.main);
                    entry.setTitle(&NSString::from_str(name));
                    entry.setSubmenu(Some(&self.menu(inside, offered)));
                    menu.addItem(&entry);
                    continue;
                }
                Item::Pick(name, on, order) | Item::Tick(name, on, order) => (name, *on, *order),
                Item::Act(name, order) => (name, false, *order),
            };
            let entry = NSMenuItem::new(self.main);
            entry.setTitle(&NSString::from_str(name));
            entry.setState(if ticked { NSControlStateValueOn } else { NSControlStateValueOff });
            entry.setTag(offered.len() as isize);
            offered.push(order);
            unsafe {
                entry.setTarget(Some(&self.picker));
                entry.setAction(Some(sel!(pick:)));
            }
            menu.addItem(&entry);
        }
        menu
    }
}

fn image(pixels: &[u32], width: usize, height: usize, size: NSSize) -> Option<Retained<NSImage>> {
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            width as isize,
            height as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            (width * 4) as isize,
            32,
        )
    }?;
    let data = rep.bitmapData();
    if data.is_null() {
        return None;
    }
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr().cast::<u8>(), data, width * height * 4) };
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    image.addRepresentation(&rep);
    Some(image)
}

fn notches(content_down: f64, precise: bool) -> f32 {
    const POINTS_PER_NOTCH: f64 = 40.0;
    if precise {
        (-content_down / POINTS_PER_NOTCH) as f32
    } else if content_down == 0.0 {
        0.0
    } else {
        -content_down.signum() as f32
    }
}

impl Stage for Mac {
    fn desk(&mut self) -> Desk {
        autoreleasepool(|_| {
            let screens = NSScreen::screens(self.main);
            self.top = screens.iter().next().map_or(0.0, |s| s.frame().size.height);
            Desk::new(
                screens
                    .iter()
                    .map(|s| {
                        let f = s.frame();
                        Screen {
                            x: f.origin.x,
                            y: self.top - f.origin.y - f.size.height,
                            w: f.size.width,
                            h: f.size.height,
                            scale: 1.0,
                            density: s.backingScaleFactor(),
                        }
                    })
                    .collect(),
            )
        })
    }

    fn pointer(&mut self) -> Option<(f64, f64)> {
        let down = NSEvent::pressedMouseButtons() & 1 != 0;
        self.pressed |= down && !self.held;
        self.released |= self.held && !down;
        self.held = down;
        let p = NSEvent::mouseLocation();
        Some((p.x, self.top - p.y))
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
        self.scroll.take()
    }

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        autoreleasepool(|_| {
            let (w, h) = (f.canvas.width, f.canvas.height);
            let size = NSSize::new(w as f64 / f.screen.density, h as f64 / f.screen.density);
            let picture = image(&f.canvas.pixels, w, h, size).ok_or("could not make a picture")?;
            self.view.setImage(Some(&picture));
            let origin = NSPoint::new(f64::from(f.left), self.top - f64::from(f.top) - size.height);
            self.window.setFrame_display(NSRect::new(origin, size), true);
            if !self.shown {
                self.window.orderFrontRegardless();
                self.shown = true;
                self.listen_to_wheel(true);
            }
            Ok(())
        })
    }

    fn hide(&mut self) {
        self.window.orderOut(None);
        self.shown = false;
        self.listen_to_wheel(false);
    }

    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize) {
        autoreleasepool(|_| {
            let mut offered = Vec::new();
            let menu = self.menu(&items, &mut offered);
            *self.picker.ivars().offered.borrow_mut() = offered;
            self.status.setMenu(Some(&menu));
            if let Some(button) = self.status.button(self.main) {
                button.setImage(image(&icon, side, side, NSSize::new(20.0, 20.0)).as_deref());
            }
        });
    }

    fn orders(&mut self) -> Vec<Order> {
        self.picker.ivars().picked.take()
    }

    fn wait(&mut self, time: Duration) -> Result<(), Failure> {
        let end = Instant::now() + time;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let heard = autoreleasepool(|_| {
                let until = NSDate::dateWithTimeIntervalSinceNow(left.as_secs_f64());
                let event = self.app.nextEventMatchingMask_untilDate_inMode_dequeue(
                    NSEventMask::Any,
                    Some(&until),
                    unsafe { NSDefaultRunLoopMode },
                    true,
                );
                if let Some(e) = &event {
                    self.app.sendEvent(e);
                }
                event.is_some()
            });
            if !heard && Instant::now() >= end {
                return Ok(());
            }
        }
    }

    fn sound(&mut self, wav: Vec<u8>) {
        autoreleasepool(|_| {
            self.sound = NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(&wav));
            if let Some(s) = &self.sound {
                s.play();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_of_the_wheel_is_one_notch_however_fast_and_touchpads_scroll_in_parts() {
        assert_eq!([0.1, -0.1, -12.0, 0.0].map(|d| notches(d, false)), [-1.0, 1.0, 1.0, 0.0]);
        assert_eq!([-20.0, 40.0, 0.0].map(|d| notches(d, true)), [0.5, -1.0, 0.0]);
    }
}
