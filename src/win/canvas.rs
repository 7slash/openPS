//! Minimal immediate-mode drawing over GDI+. Only this layer and window.rs
//! talk to the native graphics APIs. Coordinates are logical points.
//!
//! The canvas transforms every point itself, so GDI+ always works in device
//! pixels. It draws into a buffer we own, which leaves the picture of the piano
//! to safe code.
use std::cell::Cell;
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
struct Guid(u32, u16, u16, [u8; 8]);

const RGB: i32 = 0x0002_2009; // PixelFormat32bppRGB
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

    pub fn draw(&self, draw: impl FnOnce(&Canvas)) {
        let canvas = Canvas {
            surface: self,
            matrix: Cell::new([1., 0., 0., 1., 0., 0.]),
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
    /// The size of a frame in device pixels.
    pub fn device(&self, [x, y, w, h]: [f64; 4]) -> (usize, usize) {
        let ((left, top), (right, bottom)) = (self.place((x, y)), self.place((x + w, y + h)));
        (
            (right - left).round() as usize,
            (bottom - top).round() as usize,
        )
    }
    /// Lay premultiplied 0xAARRGGBB pixels over a frame of `device` size.
    pub fn stamp(&self, picture: &[u32], (width, height): (usize, usize), [x, y, ..]: [f64; 4]) {
        let (left, top) = self.place((x, y));
        let (left, top) = (left.round() as isize, top.round() as isize);
        self.surface.settle();
        let (across, down) = (self.surface.width as isize, self.surface.height as isize);
        let columns = left.clamp(0, across)..(left + width as isize).clamp(0, across);
        if columns.is_empty() {
            return;
        }
        for row in top.clamp(0, down)..(top + height as isize).clamp(0, down) {
            let source = &picture[(row - top) as usize * width..][..width];
            let source = &source[(columns.start - left) as usize..];
            let line = &self.surface.pixels[row as usize * self.surface.width..];
            let line = &line[columns.start as usize..columns.end as usize];
            for (pixel, &color) in line.iter().zip(source) {
                pixel.set(over(color, pixel.get()));
            }
        }
    }
    /// One centred line in place of the picture.
    pub fn notice(&self, text: &str, at: Point) {
        self.text(text, at, 14., Font::Normal, Align::Center, 0xa9aeb0);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_lands_on_device_pixels_and_keeps_the_ground_around_it() {
        let surface = Surface::new(16, 16).unwrap();
        surface.draw(|c| {
            c.rect(0., 0., 16., 16., 0x204060);
            c.group([2., 0., 0., 2., 0., 0.], || {
                let frame = [-1.1, 2.2, 4., 3.];
                let size = c.device(frame);
                assert_eq!(size, (8, 6));
                let mut picture = vec![0; 48];
                picture[2] = 0xff11_2233;
                picture[7] = 0x8000_0000;
                c.stamp(&picture, size, frame);
            });
        });
        let at = |x: usize, y: usize| surface.pixels[y * 16 + x].get() & 0xff_ffff;
        assert_eq!(at(0, 4), 0x112233);
        assert_eq!(at(5, 4), 0x102030);
        assert_eq!(at(1, 4), 0x204060);
        assert_eq!(at(9, 9), 0x204060);
    }

    #[test]
    fn long_titles_keep_their_ending_within_the_limit() {
        let surface = Surface::new(300, 40).unwrap();
        surface.draw(|c| {
            c.rect(0., 0., 300., 40., 0);
            c.text_fit(&"long name ".repeat(20), (10., 25.), 200., 14., 0xffffff);
        });
        let lit = |x: usize| (0..40).any(|y| surface.pixels[y * 300 + x].get() & 0xff_ffff != 0);
        assert!((10..200).any(lit));
        assert!(!(214..300).any(lit));
    }
}
