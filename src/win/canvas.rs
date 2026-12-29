//! Minimal immediate-mode drawing over GDI+. Only this layer and window.rs
//! talk to the native graphics APIs. Coordinates are logical points.
//!
//! The canvas transforms every point itself, so GDI+ always works in device
//! pixels. It draws into a buffer we own, which leaves the photograph and
//! the lacquer reflections to safe code.
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};

type Ptr = *mut c_void;
pub type Point = (f64, f64);

#[repr(C)]
#[derive(Clone, Copy)]
struct PointF(f32, f32);

#[repr(C)]
struct RectF(f32, f32, f32, f32);

#[repr(C)]
struct Startup {
    version: u32,
    debug: *const c_void,
    no_thread: i32,
    no_codecs: i32,
}

#[repr(C)]
struct BitmapData {
    width: u32,
    height: u32,
    stride: i32,
    format: i32,
    pixels: *mut u8,
    reserved: usize,
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const RGB: i32 = 0x0002_2009; // PixelFormat32bppRGB
const PARGB: i32 = 0x000e_200b; // PixelFormat32bppPARGB
const PIXELS: i32 = 2; // UnitPixel
const WINDING: i32 = 1;
const ROUND: i32 = 2; // both LineCapRound and LineJoinRound

// Signatures from gdiplusflat.h. GpStatus is an int, zero on success.
#[link(name = "gdiplus", kind = "raw-dylib")]
unsafe extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const Startup, output: Ptr) -> i32;
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        pixels: *mut u8,
        bitmap: *mut Ptr,
    ) -> i32;
    fn GdipCreateBitmapFromStream(stream: Ptr, bitmap: *mut Ptr) -> i32;
    fn GdipGetImageWidth(image: Ptr, width: *mut u32) -> i32;
    fn GdipGetImageHeight(image: Ptr, height: *mut u32) -> i32;
    fn GdipBitmapLockBits(
        bitmap: Ptr,
        rect: *const [i32; 4],
        flags: u32,
        format: i32,
        data: *mut BitmapData,
    ) -> i32;
    fn GdipBitmapUnlockBits(bitmap: Ptr, data: *mut BitmapData) -> i32;
    fn GdipSaveImageToFile(
        image: Ptr,
        path: *const u16,
        encoder: *const Guid,
        parameters: *const c_void,
    ) -> i32;
    fn GdipDisposeImage(image: Ptr) -> i32;
    fn GdipGetImageGraphicsContext(image: Ptr, graphics: *mut Ptr) -> i32;
    fn GdipDeleteGraphics(graphics: Ptr) -> i32;
    fn GdipSetSmoothingMode(graphics: Ptr, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(graphics: Ptr, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: Ptr, hint: i32) -> i32;
    fn GdipFlush(graphics: Ptr, intention: i32) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut Ptr) -> i32;
    fn GdipDeleteBrush(brush: Ptr) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut Ptr) -> i32;
    fn GdipSetPenLineCap197819(pen: Ptr, start: i32, end: i32, dash: i32) -> i32;
    fn GdipSetPenLineJoin(pen: Ptr, join: i32) -> i32;
    fn GdipDeletePen(pen: Ptr) -> i32;
    fn GdipFillRectangle(g: Ptr, brush: Ptr, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillEllipse(g: Ptr, brush: Ptr, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillPolygon(g: Ptr, brush: Ptr, p: *const PointF, count: i32, mode: i32) -> i32;
    fn GdipDrawLines(g: Ptr, pen: Ptr, p: *const PointF, count: i32) -> i32;
    fn GdipCreatePath(mode: i32, path: *mut Ptr) -> i32;
    fn GdipDeletePath(path: Ptr) -> i32;
    fn GdipAddPathArc(path: Ptr, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipAddPathPolygon(path: Ptr, p: *const PointF, count: i32) -> i32;
    fn GdipClosePathFigure(path: Ptr) -> i32;
    fn GdipFillPath(g: Ptr, brush: Ptr, path: Ptr) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, fonts: Ptr, family: *mut Ptr) -> i32;
    fn GdipGetGenericFontFamilySansSerif(family: *mut Ptr) -> i32;
    fn GdipGetEmHeight(family: Ptr, style: i32, height: *mut u16) -> i32;
    fn GdipGetCellAscent(family: Ptr, style: i32, ascent: *mut u16) -> i32;
    fn GdipCreateFont(family: Ptr, size: f32, style: i32, unit: i32, font: *mut Ptr) -> i32;
    fn GdipDeleteFont(font: Ptr) -> i32;
    fn GdipStringFormatGetGenericTypographic(format: *mut Ptr) -> i32;
    fn GdipCloneStringFormat(format: Ptr, copy: *mut Ptr) -> i32;
    fn GdipSetStringFormatFlags(format: Ptr, flags: i32) -> i32;
    fn GdipMeasureString(
        g: Ptr,
        text: *const u16,
        length: i32,
        font: Ptr,
        layout: *const RectF,
        format: Ptr,
        bounds: *mut RectF,
        characters: *mut i32,
        lines: *mut i32,
    ) -> i32;
    fn GdipDrawString(
        g: Ptr,
        text: *const u16,
        length: i32,
        font: Ptr,
        layout: *const RectF,
        format: Ptr,
        brush: Ptr,
    ) -> i32;
}

#[link(name = "shlwapi", kind = "raw-dylib")]
unsafe extern "system" {
    fn SHCreateMemStream(data: *const u8, bytes: u32) -> Ptr;
}

// Keep one display-sized bitmap per pose. Replaying a note or moving the
// meter shouldn't resample a 22-megapixel image on every draw.
pub struct Image {
    png: &'static [u8],
    cache: RefCell<Option<Bitmap>>,
    pending: RefCell<Option<Pending>>,
}

/// A decoder at work on its own thread, for the given size in pixels.
type Pending = ((usize, usize), std::thread::JoinHandle<Option<Bitmap>>);

impl Image {
    pub fn png(png: &'static [u8]) -> Self {
        Self {
            png,
            cache: RefCell::new(None),
            pending: RefCell::new(None),
        }
    }

    /// Give back the memory of an image that is no longer shown.
    pub fn forget(&self) {
        self.cache.take();
        self.pending.take();
    }
}

/// Premultiplied 0xAARRGGBB pixels, top row first.
struct Bitmap {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

/// Drop everything but the pixels. The images are sRGB already, and GDI+
/// would otherwise apply the redundant gamma chunk on top.
fn plain_png(png: &[u8]) -> Option<Vec<u8>> {
    let (signature, mut rest) = png.split_at_checked(8)?;
    let mut out = Vec::with_capacity(png.len());
    out.extend_from_slice(signature);
    while let Some((size, _)) = rest.split_first_chunk::<4>() {
        let (chunk, tail) = rest.split_at_checked(u32::from_be_bytes(*size) as usize + 12)?;
        if matches!(&chunk[4..8], b"IHDR" | b"IDAT" | b"IEND") {
            out.extend_from_slice(chunk);
        }
        rest = tail;
    }
    Some(out)
}

impl Bitmap {
    /// Decode and average down to the display size, never up.
    fn decode(png: &[u8], width: usize, height: usize) -> Option<Self> {
        let png = plain_png(png)?;
        // SAFETY: SHCreateMemStream copies the bytes. GDI+ holds its own
        // reference to the stream, so release ours at once. The locked rows
        // stay valid until UnlockBits, after the last read.
        unsafe {
            let stream = SHCreateMemStream(png.as_ptr(), u32::try_from(png.len()).ok()?);
            if stream.is_null() {
                return None;
            }
            let mut image = null_mut();
            let status = GdipCreateBitmapFromStream(stream, &mut image);
            let release = *(*stream.cast::<*const *const c_void>()).add(2);
            std::mem::transmute::<*const c_void, unsafe extern "system" fn(Ptr) -> u32>(release)(
                stream,
            );
            if status != 0 {
                return None;
            }
            let (mut w, mut h) = (0, 0);
            GdipGetImageWidth(image, &mut w);
            GdipGetImageHeight(image, &mut h);
            let mut data = BitmapData {
                width: 0,
                height: 0,
                stride: 0,
                format: 0,
                pixels: null_mut(),
                reserved: 0,
            };
            const READ: u32 = 1;
            let area = [0, 0, w as i32, h as i32];
            let locked = GdipBitmapLockBits(image, &area, READ, PARGB, &mut data) == 0;
            let bitmap = locked.then(|| {
                let row = |y: usize| {
                    let start = data.pixels.offset(y as isize * data.stride as isize);
                    std::slice::from_raw_parts(start.cast::<[u8; 4]>(), w as usize)
                };
                shrink((w as usize, h as usize), (width, height), row)
            });
            if locked {
                GdipBitmapUnlockBits(image, &mut data);
            }
            GdipDisposeImage(image);
            bitmap
        }
    }
}

impl Bitmap {
    /// Bilinear interpolation between pixel centres, clamped at the edges.
    fn sample(&self, x: f64, y: f64) -> u32 {
        let (x, y) = (
            x.clamp(0., self.width as f64 - 1.),
            y.clamp(0., self.height as f64 - 1.),
        );
        let (left, top) = (x as usize, y as usize);
        let (right, bottom) = (
            (left + 1).min(self.width - 1),
            (top + 1).min(self.height - 1),
        );
        let (s, t) = (x.fract(), y.fract());
        let mut sum = [0.5; 4];
        for (column, row, weight) in [
            (left, top, (1. - s) * (1. - t)),
            (right, top, s * (1. - t)),
            (left, bottom, (1. - s) * t),
            (right, bottom, s * t),
        ] {
            let pixel = self.pixels[row * self.width + column].to_le_bytes();
            for (sum, c) in sum.iter_mut().zip(pixel) {
                *sum += weight * f64::from(c);
            }
        }
        u32::from_le_bytes(sum.map(|c| c as u8))
    }
}

/// For each output cell, the first source cell and the weights from there on.
fn coverage(from: usize, to: usize) -> Vec<(usize, Vec<f32>)> {
    let scale = from as f64 / to as f64;
    (0..to)
        .map(|i| {
            let (start, end) = (i as f64 * scale, (i + 1) as f64 * scale);
            let first = start as usize;
            let weights = (first..(end.ceil() as usize).min(from))
                .map(|j| ((end.min(j as f64 + 1.) - start.max(j as f64)) / scale) as f32)
                .collect();
            (first, weights)
        })
        .collect()
}

/// Exact area average of premultiplied pixels.
fn shrink<'a>(
    (w, h): (usize, usize),
    (width, height): (usize, usize),
    row: impl Fn(usize) -> &'a [[u8; 4]],
) -> Bitmap {
    let (width, height) = (width.min(w), height.min(h));
    let columns = coverage(w, width);
    let mut pixels = Vec::with_capacity(width * height);
    let mut sum = vec![[0_f32; 4]; width];
    for (first, weights) in coverage(h, height) {
        sum.fill([0.; 4]);
        for (y, weight) in weights.into_iter().enumerate() {
            let source = row(first + y);
            for (sum, (first, weights)) in sum.iter_mut().zip(&columns) {
                let mut cell = [0_f32; 4];
                for (pixel, k) in source[*first..].iter().zip(weights) {
                    for (c, &v) in cell.iter_mut().zip(pixel) {
                        *c += k * f32::from(v);
                    }
                }
                for (s, c) in sum.iter_mut().zip(cell) {
                    *s += weight * c;
                }
            }
        }
        pixels.extend(
            sum.iter()
                .map(|p| u32::from_le_bytes(p.map(|c| (c + 0.5) as u8))),
        );
    }
    Bitmap {
        width,
        height,
        pixels,
    }
}

type Matrix = [f64; 6];

fn apply([a, b, c, d, u, v]: Matrix, (x, y): Point) -> Point {
    (a * x + c * y + u, b * x + d * y + v)
}

fn invert([a, b, c, d, u, v]: Matrix) -> Matrix {
    let k = 1. / (a * d - b * c);
    [
        d * k,
        -b * k,
        -c * k,
        a * k,
        (c * v - d * u) * k,
        (b * u - a * v) * k,
    ]
}

/// Premultiplied source over an opaque destination.
fn over(source: u32, below: u32) -> u32 {
    match source >> 24 {
        255 => source,
        0 => below,
        alpha => {
            let keep = 255 - alpha;
            let part = |s: u32| {
                let under = ((below >> s) & 255) * keep;
                (((source >> s) & 255) + (under + 127) / 255).min(255) << s
            };
            part(0) | part(8) | part(16)
        }
    }
}

pub fn mix(from: u32, to: u32, amount: f64) -> u32 {
    let part = |s: u32| {
        let a = ((from >> s) & 255) as f64;
        let b = ((to >> s) & 255) as f64;
        ((a + amount.clamp(0., 1.) * (b - a)).round() as u32) << s
    };
    part(0) | part(8) | part(16)
}

pub enum Font {
    Normal,
    Bold,
}
pub enum Align {
    Fit(f64),
    Left,
    Center,
    Right,
}

/// Shared by all surfaces for the life of the process.
#[derive(Clone, Copy)]
struct Type {
    family: Ptr,
    format: Ptr,
}

fn typeface() -> Result<Type, String> {
    thread_local! {
        static TYPE: Cell<Option<Type>> = const { Cell::new(None) };
    }
    if let Some(found) = TYPE.get() {
        return Ok(found);
    }
    let input = Startup {
        version: 1,
        debug: null(),
        no_thread: 0,
        no_codecs: 0,
    };
    let name: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
    let (mut token, mut family, mut shared, mut format) = (0, null_mut(), null_mut(), null_mut());
    // SAFETY: Out-parameters are live for each call. The family and format
    // are process-wide and intentionally never freed.
    unsafe {
        if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
            return Err("GDI+ is not available".into());
        }
        if GdipCreateFontFamilyFromName(name.as_ptr(), null_mut(), &mut family) != 0
            && GdipGetGenericFontFamilySansSerif(&mut family) != 0
        {
            return Err("No interface font is available".into());
        }
        // Typographic metrics without side bearings, one line, no clipping,
        // and trailing spaces included in the measured width.
        if GdipStringFormatGetGenericTypographic(&mut shared) != 0
            || GdipCloneStringFormat(shared, &mut format) != 0
            || GdipSetStringFormatFlags(format, 0x4 | 0x800 | 0x1000 | 0x4000) != 0
        {
            return Err("Could not set up text layout".into());
        }
    }
    let found = Type { family, format };
    TYPE.set(Some(found));
    Ok(found)
}

/// An opaque frame buffer the size of the window.
pub struct Surface {
    // Boxed cells, since GDI+ keeps a pointer and writes between our reads.
    pixels: Box<[Cell<u32>]>,
    width: usize,
    height: usize,
    bitmap: Ptr,
    graphics: Ptr,
    kind: Type,
}

impl Surface {
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        let kind = typeface()?;
        let mut surface = Self {
            pixels: vec![0; width * height].into_iter().map(Cell::new).collect(),
            width,
            height,
            bitmap: null_mut(),
            graphics: null_mut(),
            kind,
        };
        // SAFETY: The buffer holds height rows of width 32-bit pixels and is
        // freed after both GDI+ objects. Cells allow the outside writes.
        unsafe {
            let status = GdipCreateBitmapFromScan0(
                width as i32,
                height as i32,
                width as i32 * 4,
                RGB,
                surface.pixels.as_ptr().cast_mut().cast(),
                &mut surface.bitmap,
            );
            if status != 0
                || GdipGetImageGraphicsContext(surface.bitmap, &mut surface.graphics) != 0
            {
                return Err("Could not create a drawing surface".into());
            }
            let g = surface.graphics;
            GdipSetSmoothingMode(g, 4); // SmoothingModeAntiAlias
            GdipSetPixelOffsetMode(g, 4); // integers are pixel edges
            GdipSetTextRenderingHint(g, 0); // the user's font smoothing
        }
        Ok(surface)
    }

    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    pub fn draw(&self, resizing: bool, draw: impl FnOnce(&Canvas)) {
        let canvas = Canvas {
            surface: self,
            matrix: Cell::new([1., 0., 0., 1., 0., 0.]),
            resizing,
        };
        draw(&canvas);
        self.settle();
    }

    /// Wait until GDI+ has written every pending pixel.
    fn settle(&self) {
        // SAFETY: live graphics. FlushIntentionSync is 1.
        unsafe { GdipFlush(self.graphics, 1) };
    }

    /// Top-down 0x00RRGGBB rows, for the duration of the borrow.
    pub fn pixels(&self) -> *const c_void {
        self.pixels.as_ptr().cast()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        const PNG: Guid = Guid(
            0x557cf406,
            0x1a04,
            0x11d3,
            [0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e],
        );
        let name = super::window::wide(path);
        // SAFETY: a live bitmap, a terminated path and a static encoder ID.
        match unsafe { GdipSaveImageToFile(self.bitmap, name.as_ptr(), &PNG, null()) } {
            0 => Ok(()),
            e => Err(format!(
                "Could not write {} (GDI+ status {e})",
                path.display()
            )),
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: Sole owner. Both handles are null or live, and GDI+
        // rejects null. The pixel buffer is freed afterwards.
        unsafe {
            GdipDeleteGraphics(self.graphics);
            GdipDisposeImage(self.bitmap);
        }
    }
}

pub struct Canvas<'a> {
    surface: &'a Surface,
    matrix: Cell<[f64; 6]>,
    resizing: bool,
}

impl Canvas<'_> {
    pub fn group(&self, [a, b, c, d, x, y]: [f64; 6], draw: impl FnOnce()) {
        let outer = self.matrix.get();
        let [p, q, r, s, u, v] = outer;
        self.matrix.set([
            a * p + b * r,
            a * q + b * s,
            c * p + d * r,
            c * q + d * s,
            x * p + y * r + u,
            x * q + y * s + v,
        ]);
        draw();
        self.matrix.set(outer);
    }
    fn place(&self, (x, y): Point) -> Point {
        let [a, b, c, d, u, v] = self.matrix.get();
        (a * x + c * y + u, b * x + d * y + v)
    }
    fn scale(&self) -> f64 {
        let [a, b, c, d, ..] = self.matrix.get();
        (a * d - b * c).abs().sqrt()
    }
    fn points(&self, points: &[Point]) -> Vec<PointF> {
        points
            .iter()
            .map(|&p| {
                let (x, y) = self.place(p);
                PointF(x as f32, y as f32)
            })
            .collect()
    }
    // No group uses rotation or shear, so rectangles stay rectangles.
    fn bounds(&self, x: f64, y: f64, w: f64, h: f64) -> [f32; 4] {
        let (left, top) = self.place((x, y));
        let (right, bottom) = self.place((x + w, y + h));
        [left, top, right - left, bottom - top].map(|v| v as f32)
    }
    fn fill(&self, color: u32, alpha: f64, draw: impl FnOnce(Ptr, Ptr)) {
        let mut brush = null_mut();
        let alpha = (alpha * 255.).round() as u32;
        // SAFETY: The brush lives for the closure and is deleted once.
        unsafe {
            if GdipCreateSolidFill((alpha << 24) | color, &mut brush) == 0 {
                draw(self.surface.graphics, brush);
                GdipDeleteBrush(brush);
            }
        }
    }
    /// Decode an image in the background for the frame it will be drawn in.
    /// Returns whether it can be drawn without a wait.
    pub fn preload(&self, image: &Image, [x, y, w, h]: [f64; 4]) -> bool {
        let (left, top) = self.place((x, y));
        let (right, bottom) = self.place((x + w, y + h));
        let (most, tallest) = source_size(image.png);
        let size = (
            ((right - left).round() as usize).min(most),
            ((bottom - top).round() as usize).min(tallest),
        );
        if size.0 == 0 || size.1 == 0 {
            return true;
        }
        let cached = image.cache.borrow();
        if (cached.as_ref()).is_some_and(|b| self.resizing || (b.width, b.height) == size) {
            return true;
        }
        let mut pending = image.pending.borrow_mut();
        if let Some((_, thread)) = pending.as_ref().filter(|p| p.0 == size) {
            return thread.is_finished();
        }
        let png = image.png;
        *pending = std::thread::Builder::new()
            .spawn(move || Bitmap::decode(png, size.0, size.1))
            .ok()
            .map(|thread| (size, thread));
        // Without a thread, image() decodes in place.
        pending.is_none()
    }
    /// Finish a preload, so that `patch` can use the image. False if it
    /// cannot be decoded.
    pub fn load(&self, image: &Image, frame: [f64; 4]) -> bool {
        let started = image.pending.take();
        if let Some((_, thread)) = started
            && let Ok(Some(bitmap)) = thread.join()
        {
            image.cache.replace(Some(bitmap));
        }
        image.cache.borrow().is_some() || {
            self.preload(image, frame);
            let started = image.pending.take();
            let bitmap = started.and_then(|(_, thread)| thread.join().ok().flatten());
            image.cache.replace(bitmap);
            image.cache.borrow().is_some()
        }
    }
    /// Draw once per device pixel, returning the same pixel-aligned bounds
    /// for the wire and key overlays.
    pub fn image(&self, image: &Image, [x, y, w, h]: [f64; 4]) -> Option<[f64; 4]> {
        let (left, top) = self.place((x, y));
        let (right, bottom) = self.place((x + w, y + h));
        let (width, height) = (
            (right - left).round() as usize,
            (bottom - top).round() as usize,
        );
        if width == 0 || height == 0 {
            return None;
        }
        let mut cache = image.cache.borrow_mut();
        // During a live resize, stretch the last good bitmap until the
        // window settles. Do not decode all the pixels at every mouse move.
        let (most, tallest) = source_size(image.png);
        let wanted = (width.min(most), height.min(tallest));
        if cache
            .as_ref()
            .is_none_or(|b| !self.resizing && (b.width, b.height) != wanted)
        {
            let started = image.pending.take();
            *cache = Some(match started {
                Some((size, thread)) if size == wanted => thread.join().ok()??,
                _ => Bitmap::decode(image.png, width, height)?,
            });
        }
        let bitmap = cache.as_ref()?;
        let (left, top) = (left.round(), top.round());
        self.surface.settle();
        let (across, down) = (self.surface.width as f64, self.surface.height as f64);
        let columns =
            left.clamp(0., across) as usize..(left + width as f64).clamp(0., across) as usize;
        for row in top.clamp(0., down) as usize..(top + height as f64).clamp(0., down) as usize {
            let from = (row as f64 - top) as usize * bitmap.height / height;
            let source = &bitmap.pixels[from * bitmap.width..][..bitmap.width];
            let line = &self.surface.pixels[row * self.surface.width..][columns.clone()];
            let skip = (columns.start as f64 - left) as usize;
            if bitmap.width == width {
                for (pixel, &color) in line.iter().zip(&source[skip..]) {
                    pixel.set(over(color, pixel.get()));
                }
            } else {
                for (i, pixel) in line.iter().enumerate() {
                    let color = source[(skip + i) * bitmap.width / width];
                    pixel.set(over(color, pixel.get()));
                }
            }
        }
        // Convert the whole pixels back to the caller's coordinates.
        let [a, _, _, d, u, v] = self.matrix.get();
        Some([
            (left - u) / a,
            (top - v) / d,
            width as f64 / a,
            height as f64 / d,
        ])
    }
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        let [x, y, w, h] = self.bounds(x, y, w, h);
        // SAFETY: live graphics and brush.
        self.fill(color, 1., |g, brush| unsafe {
            GdipFillRectangle(g, brush, x, y, w, h);
        });
    }
    pub fn circle(&self, x: f64, y: f64, r: f64, color: u32) {
        let [x, y, w, h] = self.bounds(x - r, y - r, 2. * r, 2. * r);
        // SAFETY: live graphics and brush.
        self.fill(color, 1., |g, brush| unsafe {
            GdipFillEllipse(g, brush, x, y, w, h);
        });
    }
    /// Fill the union of the figures that `build` adds to an empty path.
    fn path(&self, color: u32, alpha: f64, build: impl FnOnce(Ptr)) {
        let mut path = null_mut();
        // SAFETY: The path lives for both closures and is deleted once.
        self.fill(color, alpha, |g, brush| unsafe {
            if GdipCreatePath(WINDING, &mut path) == 0 {
                build(path);
                GdipFillPath(g, brush, path);
                GdipDeletePath(path);
            }
        });
    }
    pub fn round(&self, x: f64, y: f64, w: f64, h: f64, r: f64, color: u32) {
        let d = (2. * r).min(w).min(h);
        let [x, y, w, h] = self.bounds(x, y, w, h);
        let d = (d * self.scale()) as f32;
        if d <= 0. {
            return;
        }
        // SAFETY: a live path. Arcs are joined by straight edges.
        self.path(color, 1., |path| unsafe {
            for (x, y, start) in [
                (x, y, 180.),
                (x + w - d, y, 270.),
                (x + w - d, y + h - d, 0.),
                (x, y + h - d, 90.),
            ] {
                GdipAddPathArc(path, x, y, d, d, start, 90.);
            }
            GdipClosePathFigure(path);
        });
    }
    pub fn poly(&self, p: &[Point], color: u32) {
        let p = self.points(p);
        // SAFETY: The points outlive the synchronous call.
        self.fill(color, 1., |g, brush| unsafe {
            GdipFillPolygon(g, brush, p.as_ptr(), p.len() as i32, WINDING);
        });
    }
    /// A translucent polygon.
    pub fn wash(&self, p: &[Point], color: u32, alpha: f64) {
        let p = self.points(p);
        // SAFETY: The points outlive the synchronous call.
        self.fill(color, alpha, |g, brush| unsafe {
            GdipFillPolygon(g, brush, p.as_ptr(), p.len() as i32, WINDING);
        });
    }
    /// Redraw part of an image that `image` placed in `frame`, displaced by
    /// `motion` and cut to `shape`. Transparent pixels show `under`.
    pub fn patch(
        &self,
        image: &Image,
        [x, y, w, h]: [f64; 4],
        shape: &[Point],
        motion: [f64; 6],
        under: u32,
    ) {
        let cache = image.cache.borrow();
        let Some(bitmap) = cache.as_ref() else {
            return;
        };
        let shape: Vec<_> = shape.iter().map(|&p| self.place(p)).collect();
        // From device pixels to the caller's points, back through the
        // motion, then to the cached pixels of the image.
        let (back, still) = (invert(self.matrix.get()), invert(motion));
        let (across, down) = (bitmap.width as f64 / w, bitmap.height as f64 / h);
        self.surface.settle();
        cover(&shape, self.surface.size(), |column, row, amount| {
            let device = (column as f64 + 0.5, row as f64 + 0.5);
            let (u, v) = apply(still, apply(back, device));
            let color = bitmap.sample((u - x) * across - 0.5, (v - y) * down - 0.5);
            let pixel = &self.surface.pixels[row * self.surface.width + column];
            pixel.set(mix(pixel.get(), over(color, under), amount));
        });
    }
    pub fn line(&self, p: &[Point], width: f64, color: u32) {
        let p = self.points(p);
        let width = (width * self.scale()) as f32;
        let mut pen = null_mut();
        // SAFETY: The points and the pen outlive the synchronous call.
        unsafe {
            if GdipCreatePen1(0xff00_0000 | color, width, PIXELS, &mut pen) == 0 {
                GdipSetPenLineCap197819(pen, ROUND, ROUND, 0);
                GdipSetPenLineJoin(pen, ROUND);
                GdipDrawLines(self.surface.graphics, pen, p.as_ptr(), p.len() as i32);
                GdipDeletePen(pen);
            }
        }
    }
    // A lacquer reflection must leave the brighter brass inlay visible.
    // GDI+ has no such blend mode, so keep the lighter channel ourselves.
    pub fn reflected_key(&self, shape: &[Point], color: u32) {
        let shape: Vec<_> = shape.iter().map(|&p| self.place(p)).collect();
        self.surface.settle();
        cover(&shape, self.surface.size(), |x, y, amount| {
            let pixel = &self.surface.pixels[y * self.surface.width + x];
            let below = pixel.get();
            let lighter = [0, 8, 16]
                .map(|s| (below >> s & 255).max(color >> s & 255) << s)
                .into_iter()
                .sum();
            pixel.set(mix(below, lighter, amount));
        });
    }
    // GDI+ never strokes thinner than a pixel, and most strings are. Fill
    // each visible span as its own quad. Square ends stop the light at the
    // edge of each obstruction.
    pub fn segments(
        &self,
        lines: impl Iterator<Item = [Point; 2]>,
        width: f64,
        color: u32,
        alpha: f64,
    ) {
        let half = width * self.scale() * 0.5;
        let mut lines = lines.peekable();
        if lines.peek().is_none() {
            return;
        }
        self.path(color, alpha, |path| {
            for [a, b] in lines {
                let ((x, y), (u, v)) = (self.place(a), self.place(b));
                let length = (u - x).hypot(v - y);
                if length == 0. {
                    continue;
                }
                let (dx, dy) = ((y - v) / length * half, (u - x) / length * half);
                let quad = [
                    (x + dx, y + dy),
                    (u + dx, v + dy),
                    (u - dx, v - dy),
                    (x - dx, y - dy),
                ]
                .map(|(x, y)| PointF(x as f32, y as f32));
                // SAFETY: The path copies the four points.
                unsafe { GdipAddPathPolygon(path, quad.as_ptr(), 4) };
            }
        });
    }
    pub fn text_fit(&self, value: &str, at: Point, width: f64, size: f64, color: u32) {
        let label: String = value.chars().filter(|ch| !ch.is_control()).collect();
        self.text(&label, at, size, Font::Normal, Align::Fit(width), color);
    }
    // y is the baseline.
    pub fn text(&self, value: &str, at: Point, size: f64, font: Font, align: Align, color: u32) {
        let (x, y) = self.place(at);
        let scale = self.scale();
        let size = size * scale;
        let Type { family, format } = self.surface.kind;
        let g = self.surface.graphics;
        let style = match font {
            Font::Normal => 0,
            Font::Bold => 1,
        };
        let encode = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let mut face = null_mut();
        let (mut em, mut ascent) = (0_u16, 0_u16);
        // SAFETY: The font lives until the end of the function. Strings are
        // passed with their length. An empty rectangle means no limit.
        unsafe {
            GdipGetEmHeight(family, style, &mut em);
            GdipGetCellAscent(family, style, &mut ascent);
            if em == 0 || GdipCreateFont(family, size as f32, style, PIXELS, &mut face) != 0 {
                return;
            }
            let measure = |text: &[u16]| {
                let mut bounds = RectF(0., 0., 0., 0.);
                GdipMeasureString(
                    g,
                    text.as_ptr(),
                    text.len() as i32,
                    face,
                    &RectF(0., 0., 0., 0.),
                    format,
                    &mut bounds,
                    null_mut(),
                    null_mut(),
                );
                f64::from(bounds.2)
            };
            let mut text = encode(value);
            if let Align::Fit(limit) = align
                && measure(&text) > limit * scale
            {
                // Cut the middle to preserve the filename extension.
                let chars: Vec<char> = value.chars().collect();
                let short = |keep: usize| {
                    let head = chars[..keep.div_ceil(2)].iter();
                    let tail = chars[chars.len() - keep / 2..].iter();
                    encode(&head.chain(&['…']).chain(tail).collect::<String>())
                };
                let (mut low, mut high) = (0, chars.len());
                while low < high {
                    let middle = (low + high).div_ceil(2);
                    if measure(&short(middle)) <= limit * scale {
                        low = middle;
                    } else {
                        high = middle - 1;
                    }
                }
                text = short(low);
            }
            let offset = match align {
                Align::Left | Align::Fit(_) => 0.,
                Align::Center => measure(&text) * 0.5,
                Align::Right => measure(&text),
            };
            let top = y - size * f64::from(ascent) / f64::from(em);
            let layout = RectF((x - offset) as f32, top as f32, 0., 0.);
            self.fill(color, 1., |g, brush| {
                GdipDrawString(
                    g,
                    text.as_ptr(),
                    text.len() as i32,
                    face,
                    &layout,
                    format,
                    brush,
                );
            });
            GdipDeleteFont(face);
        }
    }
}

/// Read from the header chunk, which the format requires to come first.
fn source_size(png: &[u8]) -> (usize, usize) {
    let number = |at: usize| {
        png[at..at + 4]
            .iter()
            .fold(0, |n, &b| (n << 8) | usize::from(b))
    };
    (number(16), number(20))
}

/// Report the covered fraction of each pixel touched by a simple polygon.
/// Four scanlines per pixel row, with exact coverage along each of them.
fn cover(shape: &[Point], (w, h): (usize, usize), mut paint: impl FnMut(usize, usize, f64)) {
    const LINES: usize = 4;
    let range = |axis: fn(&Point) -> f64, limit: usize| {
        let low = shape.iter().map(axis).fold(f64::INFINITY, f64::min);
        let high = shape.iter().map(axis).fold(f64::NEG_INFINITY, f64::max);
        low.floor().clamp(0., limit as f64) as usize..high.ceil().clamp(0., limit as f64) as usize
    };
    let columns = range(|p| p.0, w);
    let mut row = vec![0.; columns.len()];
    let mut edges = Vec::new();
    for y in range(|p| p.1, h) {
        row.fill(0.);
        for line in 0..LINES {
            let at = y as f64 + (line as f64 + 0.5) / LINES as f64;
            edges.clear();
            for (&(a, b), &(c, d)) in shape.iter().zip(shape.iter().cycle().skip(1)) {
                if (b <= at) != (d <= at) {
                    edges.push(a + (c - a) * (at - b) / (d - b));
                }
            }
            edges.sort_by(f64::total_cmp);
            for pair in edges.chunks_exact(2) {
                for (amount, x) in row.iter_mut().zip(columns.clone()) {
                    let x = x as f64;
                    *amount += (pair[1].min(x + 1.) - pair[0].max(x)).max(0.) / LINES as f64;
                }
            }
        }
        for (&amount, x) in row.iter().zip(columns.clone()) {
            if amount > 0. {
                paint(x, y, amount);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_uses_the_display_scale_and_refreshes_after_live_resize() {
        let photo = Image::png(include_bytes!("../../macos/grand/shut.png"));
        let surface = Surface::new(256, 256).unwrap();
        let draw = |width, resizing| {
            surface.draw(resizing, |c| {
                c.group([2., 0., 0., 2., 0., 0.], || {
                    let bounds = c.image(&photo, [0.15, 0.15, width, 39.5]).unwrap();
                    // All four edges used for key and string projection
                    // must land on device pixels.
                    assert!(bounds.iter().all(|x| (x * 2.).fract() == 0.));
                });
            });
            let cache = photo.cache.borrow();
            let bitmap = cache.as_ref().unwrap();
            (bitmap.width, bitmap.height)
        };
        assert_eq!(draw(65., false), (130, 79));
        assert_eq!(draw(99.4, true), (130, 79));
        assert_eq!(draw(99.4, false), (199, 79));
    }

    #[test]
    fn shrinking_preserves_flat_colour_and_total_light() {
        let flat = vec![[10, 200, 30, 255]; 7];
        let b = shrink((7, 5), (3, 2), |_| &flat);
        assert_eq!((b.width, b.height), (3, 2));
        assert!(b.pixels.iter().all(|&p| p == 0xff1e_c80a));
        for (from, to) in [(4160, 733), (10, 3), (5, 5)] {
            let cells = coverage(from, to);
            let total: f64 = cells.iter().flat_map(|c| &c.1).map(|&w| f64::from(w)).sum();
            assert!((total - to as f64).abs() < 0.001);
        }
    }

    #[test]
    fn reflections_cover_exact_areas_and_only_ever_lighten() {
        let mut area = 0.;
        cover(
            &[(1.5, 1.), (4.25, 1.), (4.25, 3.), (1.5, 3.)],
            (9, 9),
            |_, _, a| area += a,
        );
        assert!((area - 5.5).abs() < 1e-9);
        cover(&[(-9., -9.), (99., -9.), (0., 99.)], (4, 4), |x, y, _| {
            assert!(x < 4 && y < 4);
        });
        let surface = Surface::new(8, 8).unwrap();
        surface.draw(false, |c| {
            c.rect(0., 0., 8., 8., 0x20f040);
            c.reflected_key(&[(0., 0.), (8., 0.), (8., 8.), (0., 8.)], 0xb97536);
        });
        assert_eq!(surface.pixels[27].get() & 0xff_ffff, 0xb9f040);
    }

    #[test]
    fn patches_move_image_pixels_through_the_display_scale() {
        let photo = Image::png(&[]);
        let ramp = (0..64).map(|i| 0xff00_0000 | (i % 8 * 30) << 8 | i / 8 * 30);
        *photo.cache.borrow_mut() = Some(Bitmap {
            width: 8,
            height: 8,
            pixels: ramp.collect(),
        });
        let surface = Surface::new(16, 16).unwrap();
        surface.draw(false, |c| {
            c.group([2., 0., 0., 2., 0., 0.], || {
                // The image covers 4 points at (2, 2). Shift it by one down.
                let shape = [(2., 3.), (6., 3.), (6., 7.), (2., 7.)];
                c.patch(
                    &photo,
                    [2., 2., 4., 4.],
                    &shape,
                    [1., 0., 0., 1., 0., 1.],
                    0,
                );
            });
        });
        let at = |x: usize, y: usize| surface.pixels[y * 16 + x].get() & 0xff_ffff;
        assert_eq!(at(4, 6), 0);
        assert_eq!(at(7, 6), 0x5a00);
        assert_eq!(at(7, 8), 0x5a3c);
        assert_eq!(at(3, 8), 0);
        let m = [1.2, 0.1, -0.3, 0.9, 5., 7.];
        let (x, y) = apply(invert(m), apply(m, (3., 4.)));
        assert!((x - 3.).abs() < 1e-9 && (y - 4.).abs() < 1e-9);
    }

    #[test]
    fn long_titles_keep_their_ending_within_the_limit() {
        let surface = Surface::new(300, 40).unwrap();
        surface.draw(false, |c| {
            c.rect(0., 0., 300., 40., 0);
            c.text_fit(&"long name ".repeat(20), (10., 25.), 200., 14., 0xffffff);
        });
        let lit = |x: usize| (0..40).any(|y| surface.pixels[y * 300 + x].get() & 0xff_ffff != 0);
        assert!((10..200).any(lit));
        assert!(!(214..300).any(lit));
    }
}
