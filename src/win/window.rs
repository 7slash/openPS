//! Main-thread Win32 bridge: one window, its input and the file dialog.
//! Signatures follow winuser.h, wingdi.h, shellapi.h and commdlg.h. All
//! state lives on this thread. No framework bindings are required.

use super::canvas::{Canvas, Surface};
use std::cell::{Cell, RefCell};
use std::ffi::{OsStr, OsString, c_void};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

pub enum Event<'a> {
    /// The canvas covers the client area for the duration of this call.
    Draw {
        canvas: &'a Canvas<'a>,
        width: f64,
        height: f64,
    },
    Down(f64, f64),
    Drag(f64, f64),
    Up(f64, f64),
    Key(u16, bool),
    Midi(PathBuf),
    #[allow(dead_code)] // WM_DROPFILES only reports the drop itself.
    HoverMidi(bool),
    Blur,
    Tick,
    Quit,
}

pub const MIDI_OFFLINE: &str = "MIDI offline";
pub const OPEN_MIDI: &str = "Open MIDI · Ctrl+O";

type Handler = Box<dyn FnMut(Event)>;
thread_local! {
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
    static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
    static CHOOSE: Cell<bool> = const { Cell::new(false) };
    static DIRTY: Cell<bool> = const { Cell::new(true) };
    static RESIZING: Cell<bool> = const { Cell::new(false) };
    static PRESSED: Cell<bool> = const { Cell::new(false) };
}

/// Request a frame from the main thread on the next tick.
pub fn redraw() {
    DIRTY.set(true);
}

fn dispatch(event: Event) {
    HANDLER.with(|slot| {
        // A nested window message must never alias our FnMut.
        if let Ok(mut slot) = slot.try_borrow_mut()
            && let Some(callback) = slot.as_mut()
        {
            callback(event);
        }
    });
}

type Handle = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct WindowClass {
    size: u32,
    style: u32,
    procedure: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu: *const u16,
    name: *const u16,
    small_icon: Handle,
}

#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    wide: usize,
    long: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
struct Paint {
    context: Handle,
    erase: i32,
    area: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct MinMax {
    reserved: Point,
    max_size: Point,
    max_position: Point,
    min_track: Point,
    max_track: Point,
}

#[repr(C)]
struct Monitor {
    size: u32,
    area: Rect,
    work: Rect,
    flags: u32,
}

#[repr(C)]
struct BitmapHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image_bytes: u32,
    x_density: i32,
    y_density: i32,
    used: u32,
    important: u32,
}

/// OPENFILENAMEW from commdlg.h.
#[repr(C)]
struct OpenFile {
    size: u32,
    owner: Handle,
    instance: Handle,
    filter: *const u16,
    custom_filter: *mut u16,
    custom_length: u32,
    filter_index: u32,
    file: *mut u16,
    file_length: u32,
    title: *mut u16,
    title_length: u32,
    initial_folder: *const u16,
    caption: *const u16,
    flags: u32,
    file_offset: u16,
    extension_offset: u16,
    extension: *const u16,
    data: isize,
    hook: *const c_void,
    template: *const u16,
    reserved: *mut c_void,
    reserved_number: u32,
    extended_flags: u32,
}

#[link(name = "user32", kind = "raw-dylib")]
unsafe extern "system" {
    fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetDpiForWindow(window: Handle) -> u32;
    fn AdjustWindowRectExForDpi(
        area: *mut Rect,
        style: u32,
        menu: i32,
        extended: u32,
        dpi: u32,
    ) -> i32;
    fn LoadCursorW(instance: Handle, name: usize) -> Handle;
    fn LoadIconW(instance: Handle, name: usize) -> Handle;
    fn RegisterClassExW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        extended: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        context: *const c_void,
    ) -> Handle;
    fn DefWindowProcW(window: Handle, message: u32, wide: usize, long: isize) -> isize;
    fn DestroyWindow(window: Handle) -> i32;
    fn PostQuitMessage(code: i32);
    fn GetMessageW(message: *mut Message, window: Handle, first: u32, last: u32) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn ShowWindow(window: Handle, command: i32) -> i32;
    fn SetForegroundWindow(window: Handle) -> i32;
    fn SetWindowPos(
        window: Handle,
        after: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn SetTimer(window: Handle, id: usize, ms: u32, callback: *const c_void) -> usize;
    fn KillTimer(window: Handle, id: usize) -> i32;
    fn InvalidateRect(window: Handle, area: *const Rect, erase: i32) -> i32;
    fn BeginPaint(window: Handle, paint: *mut Paint) -> Handle;
    fn EndPaint(window: Handle, paint: *const Paint) -> i32;
    fn GetClientRect(window: Handle, area: *mut Rect) -> i32;
    fn SetCapture(window: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    fn MonitorFromPoint(point: Point, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut Monitor) -> i32;
    fn MessageBoxW(owner: Handle, text: *const u16, title: *const u16, kind: u32) -> i32;
}

#[link(name = "gdi32", kind = "raw-dylib")]
unsafe extern "system" {
    fn SetDIBitsToDevice(
        context: Handle,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        source_x: i32,
        source_y: i32,
        first_row: u32,
        rows: u32,
        pixels: *const c_void,
        header: *const BitmapHeader,
        colors: u32,
    ) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn AttachConsole(process: u32) -> i32;
}

#[link(name = "shell32", kind = "raw-dylib")]
unsafe extern "system" {
    fn DragAcceptFiles(window: Handle, accept: i32);
    fn DragQueryFileW(drop: Handle, index: u32, name: *mut u16, length: u32) -> u32;
    fn DragFinish(drop: Handle);
}

#[link(name = "comdlg32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetOpenFileNameW(dialog: *mut OpenFile) -> i32;
}

#[link(name = "dwmapi", kind = "raw-dylib")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(window: Handle, id: u32, value: *const i32, bytes: u32) -> i32;
}

/// A terminated UTF-16 copy.
pub fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

/// Print to the terminal that started an offline command, if there is one.
pub fn attach_console() {
    const PARENT: u32 = u32::MAX;
    // SAFETY: No pointers. Fails harmlessly when started from the desktop.
    unsafe { AttachConsole(PARENT) };
}

pub fn alert(message: &str) {
    const ERROR_ICON: u32 = 0x10;
    // SAFETY: Both strings are terminated and outlive the modal call.
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(message).as_ptr(),
            wide("openPS").as_ptr(),
            ERROR_ICON,
        )
    };
}

/// Only called on a click on Takes or the last saved file.
pub fn reveal(path: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let path = path.canonicalize()?;
    // Explorer understands neither the verbatim prefix nor quoted switches.
    let name = path.to_string_lossy();
    let name = name.strip_prefix(r"\\?\").unwrap_or(&name);
    let select = if path.is_dir() { "" } else { "/select," };
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("{select}\"{name}\""))
        .spawn()?;
    Ok(())
}

// Scan code set 1 to the interface's key codes, both describing a physical
// position. Bit 8 marks the extended keys.
const KEYS: [(u16, u16); 50] = [
    (0x10, 12), // Q
    (0x11, 13),
    (0x12, 14),
    (0x13, 15),
    (0x14, 17),
    (0x15, 16), // Y on a US keyboard
    (0x16, 32),
    (0x17, 34),
    (0x18, 31),
    (0x19, 35),
    (0x1e, 0), // A
    (0x1f, 1),
    (0x20, 2),
    (0x21, 3),
    (0x22, 5),
    (0x23, 4),
    (0x24, 38),
    (0x25, 40),
    (0x26, 37),
    (0x27, 41),
    (0x28, 39),
    (0x2c, 6), // Z on a US keyboard
    (0x2d, 7),
    (0x2e, 8),
    (0x2f, 9),
    (0x30, 11),
    (0x31, 45),
    (0x32, 46),
    (0x33, 43),
    (0x34, 47),
    (0x35, 44), // slash on a US keyboard
    (0x39, 49), // space
    (0x01, 53), // escape
    (0x1c, 36), // return
    (0x11c, 76),
    (0x14b, 123),
    (0x14d, 124),
    (0x150, 125),
    (0x148, 126),
    (0x02, 18), // digits
    (0x03, 19),
    (0x04, 20),
    (0x05, 21),
    (0x06, 23),
    (0x07, 22),
    (0x08, 26),
    (0x09, 28),
    (0x0a, 25),
    (0x0b, 29),
    (0x0f, 48), // tab
];

fn key_code(scan: u16) -> Option<u16> {
    KEYS.iter()
        .find(|&&(from, _)| from == scan)
        .map(|&(_, to)| to)
}

/// Rewrite the US key names in a caption for the active keyboard layout.
/// The shortcuts are positions, so the printed letters differ.
pub fn legend(us: &str) -> String {
    const SCANS: &str = "QWERTYUIOP\0\0\0\0ASDFGHJKL;'\0\0\0ZXCVBNM,./";
    us.split(' ')
        .map(|word| {
            let mut letters = word.chars();
            let (Some(letter), None) = (letters.next(), letters.next()) else {
                return word.to_owned();
            };
            // A lone slash separates two keys in these captions.
            if letter == '/' {
                return word.to_owned();
            }
            SCANS
                .chars()
                .position(|c| c == letter)
                .and_then(|at| {
                    // SAFETY: Pure lookups in the thread's keyboard layout.
                    // From scan code to virtual key (1), then character (2).
                    // The top bit marks a dead key.
                    let code = unsafe { MapVirtualKeyW(MapVirtualKeyW(at as u32 + 0x10, 1), 2) };
                    char::from_u32(code & 0xffff)
                        .filter(|c| c.is_alphanumeric() || c.is_ascii_punctuation())
                })
                .map_or(word.to_owned(), |c| c.to_uppercase().collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn midi_file(path: PathBuf) -> Option<PathBuf> {
    let ext = path.extension()?;
    (ext.eq_ignore_ascii_case("mid") || ext.eq_ignore_ascii_case("midi")).then_some(path)
}

fn dropped_file(drop: Handle) -> Option<PathBuf> {
    // SAFETY: WM_DROPFILES transfers this handle. A null buffer asks for the
    // length without the terminator. Free the handle on every path.
    unsafe {
        let mut name = Vec::new();
        if DragQueryFileW(drop, u32::MAX, null_mut(), 0) == 1 {
            let length = DragQueryFileW(drop, 0, null_mut(), 0);
            name.resize(length as usize + 1, 0);
            DragQueryFileW(drop, 0, name.as_mut_ptr(), length + 1);
            name.pop();
        }
        DragFinish(drop);
        midi_file(PathBuf::from(OsString::from_wide(&name)))
    }
}

// Don't enter a nested message loop while dispatch holds the Rust UI borrow.
pub fn choose_midi() {
    CHOOSE.set(true);
}

fn open_midi(window: Handle) {
    let filter = wide("MIDI (*.mid, *.midi)\0*.mid;*.midi\0");
    let mut name = vec![0_u16; 32768];
    let mut dialog = OpenFile {
        size: size_of::<OpenFile>() as u32,
        owner: window,
        instance: null_mut(),
        filter: filter.as_ptr(),
        custom_filter: null_mut(),
        custom_length: 0,
        filter_index: 1,
        file: name.as_mut_ptr(),
        file_length: name.len() as u32,
        title: null_mut(),
        title_length: 0,
        initial_folder: null(),
        caption: null(),
        // Explorer style, existing files, no read-only box, keep our folder.
        flags: 0x0008_0000 | 0x1000 | 0x800 | 0x4 | 0x8,
        file_offset: 0,
        extension_offset: 0,
        extension: null(),
        data: 0,
        hook: null(),
        template: null(),
        reserved: null_mut(),
        reserved_number: 0,
        extended_flags: 0,
    };
    // SAFETY: All buffers outlive the modal call. The filter ends with two
    // terminators and the name buffer starts empty.
    if unsafe { GetOpenFileNameW(&mut dialog) } != 0 {
        let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        if let Some(path) = midi_file(PathBuf::from(OsString::from_wide(&name[..end]))) {
            dispatch(Event::Midi(path));
        }
    }
    redraw();
}

/// Draw the whole client area, reusing the buffer while the size holds.
fn render<T>(
    (width, height): (usize, usize),
    dpi: u32,
    finish: impl FnOnce(&Surface) -> T,
) -> Result<T, String> {
    SURFACE.with(|slot| {
        let mut slot = slot.try_borrow_mut().map_err(|e| e.to_string())?;
        if slot.as_ref().is_none_or(|s| s.size() != (width, height)) {
            *slot = Some(Surface::new(width, height)?);
        }
        let surface = slot.as_ref().ok_or("No drawing surface")?;
        let scale = f64::from(dpi) / 96.;
        surface.draw(RESIZING.get(), |canvas| {
            canvas.group([scale, 0., 0., scale, 0., 0.], || {
                dispatch(Event::Draw {
                    canvas,
                    width: width as f64 / scale,
                    height: height as f64 / scale,
                });
            });
        });
        Ok(finish(surface))
    })
}

fn paint(window: Handle) {
    let mut area = Rect::default();
    let mut paint = Paint {
        context: null_mut(),
        erase: 0,
        area,
        restore: 0,
        update: 0,
        reserved: [0; 32],
    };
    // SAFETY: Called for WM_PAINT with a live window. Begin and End are
    // balanced. The header matches the surface's top-down 32-bit rows.
    unsafe {
        let context = BeginPaint(window, &mut paint);
        GetClientRect(window, &mut area);
        let (width, height) = (area.right, area.bottom);
        if !context.is_null() && width > 0 && height > 0 {
            let result = render(
                (width as usize, height as usize),
                GetDpiForWindow(window),
                |surface| {
                    let header = BitmapHeader {
                        size: size_of::<BitmapHeader>() as u32,
                        width,
                        height: -height,
                        planes: 1,
                        bits: 32,
                        compression: 0,
                        image_bytes: 0,
                        x_density: 0,
                        y_density: 0,
                        used: 0,
                        important: 0,
                    };
                    SetDIBitsToDevice(
                        context,
                        0,
                        0,
                        width as u32,
                        height as u32,
                        0,
                        0,
                        0,
                        height as u32,
                        surface.pixels(),
                        &header,
                        0,
                    );
                },
            );
            if let Err(e) = result {
                eprintln!("{e}");
            }
        }
        EndPaint(window, &paint);
    }
}

fn mouse(window: Handle, long: isize, event: fn(f64, f64) -> Event<'static>) {
    // SAFETY: plain queries and an invalidation of our own live window.
    unsafe {
        let scale = f64::from(GetDpiForWindow(window)) / 96.;
        let x = f64::from(long as i16);
        let y = f64::from((long >> 16) as i16);
        dispatch(event(x / scale, y / scale));
        InvalidateRect(window, null(), 0);
    }
}

fn key(window: Handle, wide: usize, long: isize, down: bool) {
    const CONTROL: i32 = 0x11;
    // SAFETY: plain queries and an invalidation of our own live window.
    unsafe {
        let repeat = long & (1 << 30) != 0;
        if down && GetKeyState(CONTROL) < 0 {
            if wide == CONTROL as usize {
                dispatch(Event::Blur);
                redraw();
            } else if wide == usize::from(b'O') && !repeat {
                choose_midi();
            }
            return;
        }
        if down && repeat {
            return;
        }
        let mut scan = (long >> 16) as u16 & 0x1ff;
        if scan & 0xff == 0 {
            // Synthesized input can omit the scan code.
            scan = MapVirtualKeyW(wide as u32, 0) as u16;
        }
        if let Some(code) = key_code(scan) {
            dispatch(Event::Key(code, down));
            InvalidateRect(window, null(), 0);
        }
    }
}

const STYLE: u32 = 0x00cf_0000; // WS_OVERLAPPEDWINDOW

/// The outer size of a window with the given client size in points.
fn outer(width: f64, height: f64, dpi: u32) -> Point {
    let scale = f64::from(dpi) / 96.;
    let mut area = Rect {
        left: 0,
        top: 0,
        right: (width * scale).round() as i32,
        bottom: (height * scale).round() as i32,
    };
    // SAFETY: adjusts the rectangle in place.
    unsafe { AdjustWindowRectExForDpi(&mut area, STYLE, 0, 0, dpi) };
    Point {
        x: area.right - area.left,
        y: area.bottom - area.top,
    }
}

unsafe extern "system" fn procedure(
    window: Handle,
    message: u32,
    wide: usize,
    long: isize,
) -> isize {
    match message {
        // WM_DESTROY. Leaving the loop lets the host release audio and MIDI.
        // SAFETY: no pointers.
        0x0002 => unsafe { PostQuitMessage(0) },
        0x000f => paint(window),                      // WM_PAINT
        0x0014 => return 1,                           // WM_ERASEBKGND, the frame is opaque
        0x0016 if wide != 0 => dispatch(Event::Quit), // WM_ENDSESSION
        0x0008 => {
            // WM_KILLFOCUS
            dispatch(Event::Blur);
            redraw();
        }
        0x0024 => {
            // SAFETY: WM_GETMINMAXINFO lends a writable MINMAXINFO.
            unsafe {
                let dpi = GetDpiForWindow(window);
                if dpi != 0 {
                    (*(long as *mut MinMax)).min_track = outer(880., 540., dpi);
                }
            }
        }
        0x0201 | 0x0203 => {
            // WM_LBUTTONDOWN. Our class has no double clicks, but be safe.
            PRESSED.set(true);
            // SAFETY: our own live window.
            unsafe { SetCapture(window) };
            mouse(window, long, Event::Down);
        }
        0x0200 if PRESSED.get() => mouse(window, long, Event::Drag), // WM_MOUSEMOVE
        0x0202 if PRESSED.replace(false) => {
            // WM_LBUTTONUP
            mouse(window, long, Event::Up);
            // SAFETY: no pointers. PRESSED is already clear.
            unsafe { ReleaseCapture() };
        }
        0x0215 if PRESSED.replace(false) => {
            // WM_CAPTURECHANGED while the button is down
            dispatch(Event::Blur);
            redraw();
        }
        0x0100 => key(window, wide, long, true),
        0x0101 => key(window, wide, long, false),
        // A lone Alt would freeze the piano in the window menu's key loop.
        0x0112 if wide & 0xfff0 == 0xf100 && long == 0 => {}
        0x0113 => {
            // WM_TIMER. Also arrives while a dialog or resize loop runs.
            dispatch(Event::Tick);
            if CHOOSE.replace(false) {
                open_midi(window);
            }
            if DIRTY.replace(false) {
                // SAFETY: our own live window.
                unsafe { InvalidateRect(window, null(), 0) };
            }
        }
        0x0231 => RESIZING.set(true), // WM_ENTERSIZEMOVE
        0x0232 => {
            // WM_EXITSIZEMOVE. Rebuild the portrait at its final resolution.
            RESIZING.set(false);
            redraw();
        }
        // SAFETY: WM_SIZE for our own live window. Redraw all of it.
        0x0005 => unsafe {
            InvalidateRect(window, null(), 0);
        },
        0x0233 => {
            // WM_DROPFILES
            if let Some(path) = dropped_file(wide as Handle) {
                dispatch(Event::Midi(path));
            }
            redraw();
        }
        0x02e0 => {
            // SAFETY: WM_DPICHANGED lends the suggested window rectangle.
            unsafe {
                let area = *(long as *const Rect);
                const KEEP_ORDER: u32 = 0x4 | 0x10;
                SetWindowPos(
                    window,
                    null_mut(),
                    area.left,
                    area.top,
                    area.right - area.left,
                    area.bottom - area.top,
                    KEEP_ORDER,
                );
            }
        }
        // SAFETY: forwards the unmodified message.
        _ => return unsafe { DefWindowProcW(window, message, wide, long) },
    }
    0
}

const WIDTH: f64 = 1140.;
const HEIGHT: f64 = 745.;

fn show() -> Result<(), String> {
    let name = wide("openPS");
    // SAFETY: Registration copies the class. Structures and strings outlive
    // each call. The window and timer belong to this thread, whose loop ends
    // after WM_DESTROY.
    unsafe {
        let instance = GetModuleHandleW(null());
        let icon = LoadIconW(instance, 1);
        let class = WindowClass {
            size: size_of::<WindowClass>() as u32,
            style: 0,
            procedure,
            class_extra: 0,
            window_extra: 0,
            instance,
            icon,
            cursor: LoadCursorW(null_mut(), 32512), // IDC_ARROW
            background: null_mut(),
            menu: null(),
            name: name.as_ptr(),
            small_icon: null_mut(),
        };
        if RegisterClassExW(&class) == 0 {
            return Err("Could not register the piano window".into());
        }
        // Center on the primary monitor, within the space above the taskbar.
        let mut monitor = Monitor {
            size: size_of::<Monitor>() as u32,
            area: Rect::default(),
            work: Rect::default(),
            flags: 0,
        };
        GetMonitorInfoW(MonitorFromPoint(Point::default(), 1), &mut monitor);
        let work = monitor.work;
        let mut size = outer(WIDTH, HEIGHT, GetDpiForSystem());
        if work.right > work.left {
            size.x = size.x.min(work.right - work.left);
            size.y = size.y.min(work.bottom - work.top);
        }
        let window = CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            STYLE,
            work.left + ((work.right - work.left - size.x) / 2).max(0),
            work.top + ((work.bottom - work.top - size.y) / 2).max(0),
            size.x,
            size.y,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return Err("Could not create the piano window".into());
        }
        // A dark title bar, where the Windows version supports it.
        const DARK_MODE: u32 = 20;
        DwmSetWindowAttribute(window, DARK_MODE, &1, 4);
        DragAcceptFiles(window, 1);
        if SetTimer(window, 1, 30, null()) == 0 {
            DestroyWindow(window);
            return Err("Could not start the display timer".into());
        }
        ShowWindow(window, 1);
        SetForegroundWindow(window);
        let mut message = Message {
            window: null_mut(),
            message: 0,
            wide: 0,
            long: 0,
            time: 0,
            point: Point::default(),
            private: 0,
        };
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
        KillTimer(window, 1);
    }
    Ok(())
}

/// Run once, on the main thread. Background mode draws one PNG and returns.
pub fn run(handler: impl FnMut(Event) + 'static, background: bool) -> Result<(), String> {
    const PER_MONITOR_V2: isize = -4;
    // SAFETY: No pointers. Fails harmlessly if a manifest already set it.
    unsafe { SetProcessDpiAwarenessContext(PER_MONITOR_V2) };
    HANDLER.set(Some(Box::new(handler)));
    let result = if background {
        let path = std::env::var_os("OPENPS_PREVIEW")
            .map_or_else(|| PathBuf::from("openps-preview.png"), PathBuf::from);
        // Twice the density, like the display most previews are viewed on.
        render((WIDTH as usize * 2, HEIGHT as usize * 2), 192, |surface| {
            surface.save(&path)
        })
        .flatten()
    } else {
        show()
    };
    SURFACE.take();
    HANDLER.take();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shortcut_has_one_scan_code() {
        for (i, &(scan, code)) in KEYS.iter().enumerate() {
            assert_eq!(key_code(scan), Some(code));
            assert!(KEYS[..i].iter().all(|&(s, c)| s != scan && c != code));
        }
        assert_eq!(key_code(0x135), None); // the numeric pad's divide key
    }

    #[test]
    fn captions_keep_words_and_separators() {
        for text in ["Space", "Mouse", "MIDI playback", "↑ / ↓", "Esc"] {
            assert_eq!(legend(text), text);
        }
        assert_eq!(legend("A W S E D F …").split(' ').count(), 7);
    }

    #[test]
    fn native_layouts_match_the_64_bit_headers() {
        assert_eq!(size_of::<WindowClass>(), 80);
        assert_eq!(size_of::<Message>(), 48);
        assert_eq!(size_of::<Paint>(), 72);
        assert_eq!(size_of::<OpenFile>(), 152);
        assert_eq!(size_of::<BitmapHeader>(), 40);
        assert_eq!(size_of::<Monitor>(), 40);
        assert_eq!(size_of::<MinMax>(), 40);
    }

    #[test]
    fn only_midi_files_are_accepted() {
        for name in ["a.mid", "b.MIDI", "c.d.Mid"] {
            assert!(midi_file(name.into()).is_some());
        }
        for name in ["", "mid", "a.wav", "a.mid.txt"] {
            assert!(midi_file(name.into()).is_none());
        }
    }
}
