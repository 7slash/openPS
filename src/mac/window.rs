//! Main-thread AppKit bridge. Rust's standard library doesn't expose NSView
//! subclassing or window events. All Objective-C objects stay on this thread.
//! Signatures follow <objc/message.h>, <objc/runtime.h> and the 64-bit SDK's
//! AppKit and Foundation headers. No copied framework bindings are required.

use super::canvas::Canvas;
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::PathBuf;
use std::ptr::null_mut;

pub enum Event<'a> {
    /// AppKit lends this flipped CGContext only for the duration of this call.
    Draw {
        canvas: &'a Canvas,
        width: f64,
        height: f64,
    },
    Down(f64, f64),
    Drag(f64, f64),
    Up(f64, f64),
    Key(u16, bool),
    Midi(PathBuf),
    HoverMidi(bool),
    Blur,
    Tick,
    Quit,
}

pub const MIDI_OFFLINE: &str = "CoreMIDI offline";
pub const OPEN_MIDI: &str = "Open MIDI · ⌘O";

/// The interface names keys as printed on a US keyboard.
pub fn legend(us: &str) -> String {
    us.into()
}

type Handler = Box<dyn FnMut(Event)>;
thread_local! {
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
    static CHOOSE: Cell<bool> = const { Cell::new(false) };
    static DIRTY: Cell<bool> = const { Cell::new(true) };
}

/// Request a frame from the main thread on the next tick.
pub fn redraw() {
    DIRTY.set(true);
}

fn dispatch(event: Event) {
    HANDLER.with(|slot| {
        // A nested AppKit update must never alias our FnMut.
        if let Ok(mut slot) = slot.try_borrow_mut()
            && let Some(callback) = slot.as_mut()
        {
            callback(event);
        }
    });
}

type Id = *mut c_void;
const NIL: Id = null_mut();

// Apple encodes BOOL differently for the two macOS ABIs (objc/objc.h).
#[cfg(target_arch = "aarch64")]
type Bool = bool;
#[cfg(target_arch = "x86_64")]
type Bool = i8;
const YES: Bool = true as Bool;
const NO: Bool = false as Bool;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Size {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    origin: Point,
    size: Size,
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    static NSAppearanceNameDarkAqua: Id;
    static NSPasteboardTypeFileURL: Id;
}
#[link(name = "UniformTypeIdentifiers", kind = "framework")]
unsafe extern "C" {
    static UTTypeMIDI: Id;
}

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn objc_allocateClassPair(parent: Id, name: *const c_char, extra: usize) -> Id;
    fn objc_registerClassPair(class: Id);
    fn objc_disposeClassPair(class: Id);
    fn class_addMethod(class: Id, sel: Id, imp: *const c_void, encoding: *const c_char) -> Bool;
    fn sel_registerName(name: *const c_char) -> Id;
    fn objc_msgSend();
    #[cfg(target_arch = "x86_64")]
    fn objc_msgSend_stret();
}

fn class(name: &CStr) -> Id {
    // SAFETY: The runtime only reads the NUL-terminated name.
    unsafe { objc_getClass(name.as_ptr()) }
}

fn selector(name: &CStr) -> Id {
    // SAFETY: The runtime interns the supplied NUL-terminated string.
    unsafe { sel_registerName(name.as_ptr()) }
}

// objc_msgSend must be cast to the *fixed* ABI of each method, particularly
// for arm64 floating-point and structure arguments. Requires an unsafe block
// at the call site, with types matching that selector on a live receiver.
macro_rules! send {
    ($receiver:expr, $name:expr, $ret:ty $(, $arg:ty => $value:expr)* $(,)?) => {{
        let call = std::mem::transmute::<
            unsafe extern "C" fn(),
            unsafe extern "C" fn(Id, Id $(, $arg)*) -> $ret,
        >(objc_msgSend);
        call($receiver, selector($name) $(, $value)*)
    }};
}

fn string(value: &CStr) -> Id {
    // SAFETY: NSString copies the input and returns an autoreleased object.
    unsafe {
        send!(class(c"NSString"), c"stringWithUTF8String:", Id, *const c_char => value.as_ptr())
    }
}

/// Only called on a click on Takes or the last saved file.
pub fn reveal(path: &std::path::Path) -> std::io::Result<()> {
    let folder = path.is_dir();
    let path = CString::new(path.as_os_str().as_encoded_bytes())?;
    // SAFETY: The caller is on AppKit's main thread. NSURL copies the
    // terminated file system representation. The URL and NSArray live
    // until the event's autorelease pool drains.
    unsafe {
        let workspace = send!(class(c"NSWorkspace"), c"sharedWorkspace", Id);
        let url = send!(class(c"NSURL"), c"fileURLWithFileSystemRepresentation:isDirectory:relativeToURL:", Id,
            *const c_char => path.as_ptr(), Bool => folder as Bool, Id => NIL);
        if url.is_null() || (folder && send!(workspace, c"openURL:", Bool, Id => url) == NO) {
            return Err(std::io::Error::other("Could not open the recording folder"));
        }
        if !folder {
            let files = send!(class(c"NSArray"), c"arrayWithObject:", Id, Id => url);
            send!(workspace, c"activateFileViewerSelectingURLs:", (), Id => files);
        }
    }
    Ok(())
}

fn midi_path(url: Id) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: Called with a borrowed NSURL from NSOpenPanel or the pasteboard.
    // Copy the representation before the current autorelease pool drains.
    unsafe {
        if send!(url, c"isFileURL", Bool) == NO {
            return None;
        }
        let bytes = send!(url, c"fileSystemRepresentation", *const c_char);
        if bytes.is_null() {
            return None;
        }
        let path = PathBuf::from(std::ffi::OsStr::from_bytes(
            CStr::from_ptr(bytes).to_bytes(),
        ));
        let ext = path.extension()?;
        (ext.eq_ignore_ascii_case("mid") || ext.eq_ignore_ascii_case("midi")).then_some(path)
    }
}

fn dragged_file(sender: Id) -> Option<PathBuf> {
    // SAFETY: AppKit provides NSDraggingInfo for the duration of each
    // callback. Request NSURL objects and accept exactly one local file.
    unsafe {
        let board = send!(sender, c"draggingPasteboard", Id);
        let classes = send!(class(c"NSArray"), c"arrayWithObject:", Id, Id => class(c"NSURL"));
        let urls = send!(board, c"readObjectsForClasses:options:", Id, Id => classes, Id => NIL);
        if send!(urls, c"count", usize) != 1 {
            return None;
        }
        midi_path(send!(urls, c"firstObject", Id))
    }
}
unsafe extern "C" fn entered(view: Id, _: Id, sender: Id) -> usize {
    // SAFETY: NSDraggingInfo supplies an NSUInteger mask. Copy is bit 0.
    let copy = unsafe { send!(sender, c"draggingSourceOperationMask", usize) } & 1;
    let accept = copy != 0 && dragged_file(sender).is_some();
    dispatch(Event::HoverMidi(accept));
    // SAFETY: AppKit owns the destination view throughout the drag.
    unsafe {
        send!(view, c"setNeedsDisplay:", (), Bool => YES);
    }
    usize::from(accept)
}
extern "C" fn exited(_: Id, _: Id, _: Id) {
    dispatch(Event::HoverMidi(false));
    redraw();
}
extern "C" fn prepare(_: Id, _: Id, sender: Id) -> Bool {
    if dragged_file(sender).is_some() {
        YES
    } else {
        NO
    }
}
extern "C" fn dropped(_: Id, _: Id, sender: Id) -> Bool {
    dispatch(Event::HoverMidi(false));
    redraw();
    let Some(path) = dragged_file(sender) else {
        return NO;
    };
    dispatch(Event::Midi(path));
    YES
}

// Don't enter a nested run loop while dispatch holds the Rust UI borrow.
pub fn choose_midi() {
    CHOOSE.set(true);
}
extern "C" fn open_midi(_: Id, _: Id, _: Id) {
    // SAFETY: Main thread. Both objects are autoreleased. NSModalResponseOK
    // is NSInteger 1. The panel's default selection is one file.
    unsafe {
        let panel = send!(class(c"NSOpenPanel"), c"openPanel", Id);
        let types = send!(class(c"NSArray"), c"arrayWithObject:", Id, Id => UTTypeMIDI);
        send!(panel, c"setAllowedContentTypes:", (), Id => types);
        if send!(panel, c"runModal", isize) == 1
            && let Some(path) = midi_path(send!(panel, c"URL", Id))
        {
            dispatch(Event::Midi(path));
            redraw();
        }
    }
}

extern "C" fn yes(_: Id, _: Id) -> Bool {
    YES
}

unsafe extern "C" fn draw(view: Id, _: Id, _: Rect) {
    // SAFETY: NSView calls drawRect: while the view and current graphics
    // context are live. Fetch the entire bounds, not just the damaged area.
    unsafe {
        #[cfg(target_arch = "aarch64")]
        let bounds = send!(view, c"bounds", Rect);
        #[cfg(target_arch = "x86_64")]
        let bounds = {
            // A 32-byte NSRect uses the indirect return ABI on Intel.
            let get = std::mem::transmute::<
                unsafe extern "C" fn(),
                unsafe extern "C" fn(Id, Id) -> Rect,
            >(objc_msgSend_stret);
            get(view, selector(c"bounds"))
        };
        let graphics = send!(class(c"NSGraphicsContext"), c"currentContext", Id);
        let context = send!(graphics, c"CGContext", Id);
        if !context.is_null() {
            let resizing = send!(view, c"inLiveResize", Bool) == YES;
            if resizing {
                // Rebuild the portrait at final resolution on the next tick.
                redraw();
            }
            Canvas::with(context, resizing, |canvas| {
                dispatch(Event::Draw {
                    canvas,
                    width: bounds.size.width,
                    height: bounds.size.height,
                });
            });
        }
    }
}

unsafe extern "C" fn mouse(view: Id, action: Id, event: Id) {
    // SAFETY: Each NSResponder mouse selector supplies a live NSEvent.
    // A nil source view denotes the window coordinate system.
    unsafe {
        let location = send!(event, c"locationInWindow", Point);
        let Point { x, y } =
            send!(view, c"convertPoint:fromView:", Point, Point => location, Id => NIL);
        dispatch(if action == selector(c"mouseDown:") {
            Event::Down(x, y)
        } else if action == selector(c"mouseDragged:") {
            Event::Drag(x, y)
        } else {
            Event::Up(x, y)
        });
        send!(view, c"setNeedsDisplay:", (), Bool => YES);
    }
}

unsafe extern "C" fn key(view: Id, action: Id, event: Id) {
    // SAFETY: The selector identifies the event type supplied by AppKit.
    // Query repeat state only on key-down and use physical key codes.
    unsafe {
        let down = action == selector(c"keyDown:");
        let modifiers = send!(event, c"modifierFlags", usize);
        let shortcut = modifiers & ((1 << 20) | (1 << 18)) != 0; // Command or Control
        if action == selector(c"flagsChanged:") {
            // The system may consume key-up events during a shortcut.
            if shortcut {
                dispatch(Event::Blur);
                redraw();
            }
            return;
        }
        if down && (shortcut || send!(event, c"isARepeat", Bool) == YES) {
            return;
        }
        dispatch(Event::Key(send!(event, c"keyCode", u16), down));
        send!(view, c"setNeedsDisplay:", (), Bool => YES);
    }
}

extern "C" fn blur(_: Id, _: Id, _: Id) {
    dispatch(Event::Blur);
    redraw();
}

extern "C" fn close(_: Id, _: Id, _: Id) {
    // SAFETY: windowWillClose: arrives on the application's main run loop.
    // Returning from run lets the Rust host release audio and MIDI resources.
    unsafe {
        let app = send!(class(c"NSApplication"), c"sharedApplication", Id);
        send!(app, c"stop:", (), Id => NIL);
    }
}

extern "C" fn terminate(_: Id, _: Id, _: Id) {
    // Dock/system quit can terminate the process without returning from
    // the run loop. Finalize the current take while the host is still alive.
    dispatch(Event::Quit);
}

unsafe extern "C" fn tick(view: Id, _: Id, _: Id) {
    dispatch(Event::Tick);
    if CHOOSE.replace(false) {
        open_midi(view, NIL, NIL);
    }
    if DIRTY.replace(false) {
        // SAFETY: NSTimer strongly retains this NSView until invalidation.
        unsafe { send!(view, c"setNeedsDisplay:", (), Bool => YES) };
    }
}

fn view_class() -> Result<Id, String> {
    // SAFETY: Install only static C-ABI methods. The method encodings include
    // self and _cmd, matching their corresponding Objective-C declarations.
    unsafe {
        let view = objc_allocateClassPair(class(c"NSView"), c"OpenPSView".as_ptr(), 0);
        if view.is_null() {
            return Err("Could not allocate the piano view class".into());
        }
        let boolean = if cfg!(target_arch = "aarch64") {
            c"B@:"
        } else {
            c"c@:"
        };
        let action = c"v@:@";
        let drag_result = if cfg!(target_arch = "aarch64") {
            c"B@:@"
        } else {
            c"c@:@"
        };
        for (name, method, encoding) in [
            (c"isFlipped", yes as *const c_void, boolean),
            (c"acceptsFirstResponder", yes as _, boolean),
            (
                c"drawRect:",
                draw as _,
                c"v@:{CGRect={CGPoint=dd}{CGSize=dd}}",
            ),
            (c"draggingEntered:", entered as _, c"Q@:@"),
            (c"draggingExited:", exited as _, action),
            (c"prepareForDragOperation:", prepare as _, drag_result),
            (c"performDragOperation:", dropped as _, drag_result),
            (c"openMidi:", open_midi as _, action),
            (c"mouseDown:", mouse as _, action),
            (c"mouseDragged:", mouse as _, action),
            (c"mouseUp:", mouse as _, action),
            (c"mouseCancelled:", mouse as _, action),
            (c"keyDown:", key as _, action),
            (c"keyUp:", key as _, action),
            (c"flagsChanged:", key as _, action),
            (c"windowDidResignKey:", blur as _, action),
            (c"windowWillClose:", close as _, action),
            (c"applicationWillTerminate:", terminate as _, action),
            (c"openPSTick:", tick as _, action),
        ] {
            if class_addMethod(view, selector(name), method, encoding.as_ptr()) == NO {
                objc_disposeClassPair(view);
                return Err(format!("Could not install {name:?} on piano view"));
            }
        }
        objc_registerClassPair(view);
        Ok(view)
    }
}

unsafe fn menu(app: Id, window: Id, view: Id) {
    // SAFETY: The application retains the menu, and each menu retains its
    // items. Standard responder-chain actions let AppKit handle shortcuts.
    unsafe {
        let bar = send!(class(c"NSMenu"), c"new", Id);
        let item = send!(class(c"NSMenuItem"), c"new", Id);
        let menu = send!(class(c"NSMenu"), c"new", Id);
        send!(bar, c"addItem:", (), Id => item);
        send!(item, c"setSubmenu:", (), Id => menu);
        for (title, target, action, key) in [
            (c"Open MIDI…", view, c"openMidi:", c"o"),
            (c"Hide openPS", app, c"hide:", c"h"),
            (c"Minimize", window, c"performMiniaturize:", c"m"),
            (c"Close Window", window, c"performClose:", c"w"),
            (c"Quit openPS", window, c"performClose:", c"q"),
        ] {
            let command = send!(menu, c"addItemWithTitle:action:keyEquivalent:", Id,
                Id => string(title), Id => selector(action), Id => string(key));
            send!(command, c"setTarget:", (), Id => target);
        }
        send!(app, c"setMainMenu:", (), Id => bar);
        for object in [menu, item, bar] {
            send!(object, c"release", ());
        }
    }
}

unsafe fn preview(view: Id, frame: Rect) -> Result<(), String> {
    let path = std::env::var("OPENPS_PREVIEW").unwrap_or_else(|_| "openps-preview.png".into());
    let file = CString::new(path.as_str()).map_err(|e| e.to_string())?;
    // SAFETY: The view is retained by run(). The bitmap and encoded NSData
    // live in the same autorelease pool. No window is shown or activated.
    unsafe {
        let bitmap = send!(view, c"bitmapImageRepForCachingDisplayInRect:", Id, Rect => frame);
        if bitmap.is_null() {
            return Err("Could not create preview bitmap".into());
        }
        send!(view, c"cacheDisplayInRect:toBitmapImageRep:", (), Rect => frame, Id => bitmap);
        let properties = send!(class(c"NSDictionary"), c"dictionary", Id);
        let png =
            send!(bitmap, c"representationUsingType:properties:", Id, usize => 4, Id => properties);
        if send!(png, c"writeToFile:atomically:", Bool, Id => string(&file), Bool => YES) == NO {
            return Err(format!("Could not write preview to {path}"));
        }
    }
    Ok(())
}

unsafe fn show(app: Id, view: Id, frame: Rect) -> Result<(), String> {
    // SAFETY: Called on the main thread with retained NSApplication and
    // NSView instances. Keep both window and view alive across the run loop.
    unsafe {
        if send!(app, c"activationPolicy", isize) != 0
            && send!(app, c"setActivationPolicy:", Bool, isize => 0) == NO
        {
            return Err("AppKit could not activate openPS".into());
        }
        let window = send!(class(c"NSWindow"), c"alloc", Id);
        // Titled, closable, miniaturizable, resizable, buffered.
        let window = send!(window, c"initWithContentRect:styleMask:backing:defer:", Id,
            Rect => frame, usize => 15, usize => 2, Bool => NO);
        if window.is_null() {
            return Err("Could not create piano window".into());
        }
        menu(app, window, view);
        send!(window, c"setReleasedWhenClosed:", (), Bool => NO);
        send!(window, c"setTitle:", (), Id => string(c"openPS"));
        let appearance =
            send!(class(c"NSAppearance"), c"appearanceNamed:", Id, Id => NSAppearanceNameDarkAqua);
        send!(window, c"setAppearance:", (), Id => appearance);
        send!(window, c"setContentMinSize:", (), Size => Size { width: 880., height: 540. });
        send!(window, c"setContentView:", (), Id => view);
        send!(app, c"setDelegate:", (), Id => view);
        send!(window, c"setDelegate:", (), Id => view);
        send!(window, c"makeFirstResponder:", Bool, Id => view);
        send!(window, c"center", ());
        let timer = send!(class(c"NSTimer"), c"scheduledTimerWithTimeInterval:target:selector:userInfo:repeats:", Id,
            f64 => 1. / 30., Id => view, Id => selector(c"openPSTick:"), Id => NIL, Bool => YES);
        send!(window, c"makeKeyAndOrderFront:", (), Id => NIL);
        if send!(app, c"respondsToSelector:", Bool, Id => selector(c"activate")) == YES {
            send!(app, c"activate", ());
        } else {
            send!(app, c"activateIgnoringOtherApps:", (), Bool => YES);
        }
        send!(app, c"run", ());
        send!(timer, c"invalidate", ());
        send!(app, c"setDelegate:", (), Id => NIL);
        send!(window, c"setDelegate:", (), Id => NIL);
        send!(window, c"release", ());
    }
    Ok(())
}

/// Run once, on the main thread. Background mode draws one PNG and returns.
pub fn run(handler: impl FnMut(Event) + 'static, background: bool) -> Result<(), String> {
    // SAFETY: Check thread affinity before entering AppKit. Balance every
    // allocation and keep the callback installed only while the view is live.
    unsafe {
        if send!(class(c"NSThread"), c"isMainThread", Bool) == NO {
            return Err("AppKit requires the main thread".into());
        }
        let pool = send!(class(c"NSAutoreleasePool"), c"new", Id);
        let app = send!(class(c"NSApplication"), c"sharedApplication", Id);
        let frame = Rect {
            origin: Point { x: 0., y: 0. },
            size: Size {
                width: 1140.,
                height: 745.,
            },
        };
        let result = view_class().and_then(|view_type| {
            let alloc = send!(view_type, c"alloc", Id);
            let view = send!(alloc, c"initWithFrame:", Id, Rect => frame);
            if view.is_null() {
                return Err("Could not initialize piano view".into());
            }
            let types =
                send!(class(c"NSArray"), c"arrayWithObject:", Id, Id => NSPasteboardTypeFileURL);
            send!(view, c"registerForDraggedTypes:", (), Id => types);
            HANDLER.set(Some(Box::new(handler)));
            let result = if background {
                preview(view, frame)
            } else {
                show(app, view, frame)
            };
            HANDLER.take();
            send!(view, c"release", ());
            result
        });
        send!(pool, c"drain", ());
        result
    }
}
