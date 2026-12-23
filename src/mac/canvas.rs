//! Minimal immediate-mode drawing for a flipped NSView. Only this layer and
//! window.rs talk to the native graphics APIs. Coordinates are logical points.
use std::ffi::c_void;
use std::ptr::null;
type Ref = *const c_void;
type Ctx = *mut c_void;
pub type Point = (f64, f64);
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect(f64, f64, f64, f64);
#[repr(C)]
#[derive(Clone, Copy)]
struct Transform(f64, f64, f64, f64, f64, f64);

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGContextDrawImage(c: Ctx, rect: Rect, image: Ref);
    fn CGContextSetInterpolationQuality(c: Ctx, quality: i32);
    fn CGContextSaveGState(c: Ctx);
    fn CGContextRestoreGState(c: Ctx);
    fn CGContextTranslateCTM(c: Ctx, x: f64, y: f64);
    fn CGContextScaleCTM(c: Ctx, x: f64, y: f64);
    fn CGContextConcatCTM(c: Ctx, t: Transform);
    fn CGContextSetTextMatrix(c: Ctx, t: Transform);
    fn CGContextSetTextPosition(c: Ctx, x: f64, y: f64);
    fn CGContextSetRGBFillColor(c: Ctx, r: f64, g: f64, b: f64, a: f64);
    fn CGContextSetRGBStrokeColor(c: Ctx, r: f64, g: f64, b: f64, a: f64);
    fn CGContextSetBlendMode(c: Ctx, mode: i32);
    fn CGContextSetLineWidth(c: Ctx, w: f64);
    fn CGContextSetLineCap(c: Ctx, cap: i32);
    fn CGContextSetLineJoin(c: Ctx, join: i32);
    fn CGContextFillRect(c: Ctx, rect: Rect);
    fn CGContextFillEllipseInRect(c: Ctx, rect: Rect);
    fn CGContextBeginPath(c: Ctx);
    fn CGContextMoveToPoint(c: Ctx, x: f64, y: f64);
    fn CGContextAddLineToPoint(c: Ctx, x: f64, y: f64);
    fn CGContextClosePath(c: Ctx);
    fn CGContextFillPath(c: Ctx);
    fn CGContextStrokePath(c: Ctx);
    fn CGContextAddPath(c: Ctx, path: Ref);
    fn CGPathCreateWithRoundedRect(rect: Rect, rx: f64, ry: f64, t: Ref) -> Ref;
    fn CGPathRelease(path: Ref);
    fn CGColorCreateGenericRGB(r: f64, g: f64, b: f64, a: f64) -> Ref;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataCreate(alloc: Ref, bytes: *const u8, len: isize) -> Ref;
    fn CFRelease(x: Ref);
    fn CFStringCreateWithBytes(
        alloc: Ref,
        bytes: *const u8,
        len: isize,
        encoding: u32,
        external: u8,
    ) -> Ref;
    fn CFDictionaryCreate(
        alloc: Ref,
        keys: *const Ref,
        values: *const Ref,
        count: isize,
        keycb: Ref,
        valcb: Ref,
    ) -> Ref;
    fn CFAttributedStringCreate(alloc: Ref, string: Ref, attributes: Ref) -> Ref;
}

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    static kCTFontAttributeName: Ref;
    static kCTForegroundColorAttributeName: Ref;
    fn CTFontCreateUIFontForLanguage(kind: u32, size: f64, language: Ref) -> Ref;
    fn CTLineCreateWithAttributedString(string: Ref) -> Ref;
    fn CTLineGetTypographicBounds(line: Ref, a: Ctx, d: Ctx, l: Ctx) -> f64;
    fn CTLineCreateTruncatedLine(line: Ref, width: f64, kind: u32, token: Ref) -> Ref;
    fn CTLineDraw(line: Ref, c: Ctx);
}

#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    fn CGImageSourceCreateWithData(data: Ref, options: Ref) -> Ref;
    fn CGImageSourceCreateImageAtIndex(source: Ref, index: usize, options: Ref) -> Ref;
}

pub struct Image(Ref);

impl Image {
    pub fn png(bytes: &[u8]) -> Option<Self> {
        // SAFETY: CFData copies the slice. Each successful Create owns
        // one reference. The CGImage retains its own backing storage.
        unsafe {
            let data = CFDataCreate(null(), bytes.as_ptr(), bytes.len() as isize);
            if data.is_null() {
                return None;
            }
            let source = CGImageSourceCreateWithData(data, null());
            CFRelease(data);
            if source.is_null() {
                return None;
            }
            let image = CGImageSourceCreateImageAtIndex(source, 0, null());
            CFRelease(source);
            (!image.is_null()).then(|| Self(image))
        }
    }
}
impl Drop for Image {
    fn drop(&mut self) {
        // SAFETY: only owned, non-null images are wrapped.
        unsafe { CFRelease(self.0) }
    }
}
pub struct Canvas(Ctx);

pub fn mix(from: u32, to: u32, amount: f64) -> u32 {
    let part = |s: u32| {
        let a = ((from >> s) & 255) as f64;
        let b = ((to >> s) & 255) as f64;
        ((a + amount.clamp(0., 1.) * (b - a)).round() as u32) << s
    };
    part(0) | part(8) | part(16)
}

fn rgb(color: u32) -> [f64; 3] {
    [16, 8, 0].map(|s| ((color >> s) & 255u32) as f64 / 255.)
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

impl Canvas {
    /// SAFETY: c must be the live CGContext of this NSView's drawRect: call.
    /// Only lend the wrapper until drawing returns, never transfer ownership.
    pub unsafe fn with(c: Ctx, draw: impl FnOnce(&Self)) {
        let canvas = Canvas(c);
        // SAFETY: scoped to the host's synchronous draw callback.
        unsafe {
            CGContextSaveGState(c);
            CGContextSetLineCap(c, 1);
            CGContextSetLineJoin(c, 1);
            draw(&canvas);
            CGContextRestoreGState(c);
        }
    }
    pub fn group(&self, matrix: [f64; 6], draw: impl FnOnce()) {
        let [a, b, c, d, x, y] = matrix;
        // SAFETY: balanced state operations on the borrowed context.
        unsafe {
            CGContextSaveGState(self.0);
            CGContextConcatCTM(self.0, Transform(a, b, c, d, x, y));
            draw();
            CGContextRestoreGState(self.0);
        }
    }
    pub fn image(&self, image: &Image, x: f64, y: f64, width: f64, height: f64) {
        // NSView is flipped, Quartz images use a bottom-left origin.
        self.group([1., 0., 0., -1., x, y + height], || {
            // SAFETY: both references are live for this synchronous draw.
            unsafe {
                CGContextSetInterpolationQuality(self.0, 3);
                CGContextDrawImage(self.0, Rect(0., 0., width, height), image.0);
            }
        });
    }
    fn color(&self, color: u32) {
        let [r, g, b] = rgb(color);
        // SAFETY: channel values are normalized for the live drawing context.
        unsafe {
            CGContextSetRGBFillColor(self.0, r, g, b, 1.);
        }
    }
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        self.color(color);
        // SAFETY: CGRect is four consecutive CGFloats on 64-bit macOS.
        unsafe {
            CGContextFillRect(self.0, Rect(x, y, w, h));
        }
    }
    pub fn circle(&self, x: f64, y: f64, r: f64, color: u32) {
        self.color(color);
        // SAFETY: same context and rectangle layout as rect().
        unsafe {
            CGContextFillEllipseInRect(self.0, Rect(x - r, y - r, 2. * r, 2. * r));
        }
    }
    pub fn round(&self, x: f64, y: f64, w: f64, h: f64, r: f64, color: u32) {
        self.color(color);
        // SAFETY: null transform means identity. AddPath copies the path.
        unsafe {
            let path = CGPathCreateWithRoundedRect(Rect(x, y, w, h), r, r, null());
            if !path.is_null() {
                CGContextBeginPath(self.0);
                CGContextAddPath(self.0, path);
                CGPathRelease(path);
                CGContextFillPath(self.0);
            }
        }
    }
    fn path(&self, p: &[Point]) {
        // SAFETY: synchronous point-by-point transfer, no slice pointer retained.
        unsafe {
            CGContextBeginPath(self.0);
            if let Some((&(x, y), rest)) = p.split_first() {
                CGContextMoveToPoint(self.0, x, y);
                for &(x, y) in rest {
                    CGContextAddLineToPoint(self.0, x, y);
                }
            }
        }
    }
    pub fn poly(&self, p: &[Point], color: u32) {
        self.path(p);
        self.color(color);
        // SAFETY: complete and consume this context's current path.
        unsafe {
            CGContextClosePath(self.0);
            CGContextFillPath(self.0);
        }
    }
    pub fn line(&self, p: &[Point], width: f64, color: u32) {
        self.path(p);
        let [r, g, b] = rgb(color);
        // SAFETY: stroke the path constructed on this same context.
        unsafe {
            CGContextSetRGBStrokeColor(self.0, r, g, b, 1.);
            CGContextSetLineWidth(self.0, width);
            CGContextStrokePath(self.0);
        }
    }
    // A lacquer reflection must leave the brighter brass inlay visible.
    pub fn reflected_key(&self, shape: &[Point], color: u32) {
        // SAFETY: kCGBlendModeLighten is 5. Scope it to this one fill.
        unsafe {
            CGContextSaveGState(self.0);
            CGContextSetBlendMode(self.0, 5);
            self.poly(shape, color);
            CGContextRestoreGState(self.0);
        }
    }
    pub fn segments(
        &self,
        lines: impl Iterator<Item = [Point; 2]>,
        width: f64,
        color: u32,
        alpha: f64,
    ) {
        let [r, g, b] = rgb(color);
        let mut lines = lines.peekable();
        if lines.peek().is_none() {
            return;
        }
        // SAFETY: each disjoint subpath belongs to the borrowed draw context.
        // Butt caps end the light at the visible edge of each obstruction.
        unsafe {
            CGContextSaveGState(self.0);
            CGContextSetLineCap(self.0, 0);
            CGContextBeginPath(self.0);
            for [(x, y), (u, v)] in lines {
                CGContextMoveToPoint(self.0, x, y);
                CGContextAddLineToPoint(self.0, u, v);
            }
            CGContextSetRGBStrokeColor(self.0, r, g, b, alpha);
            CGContextSetLineWidth(self.0, width);
            CGContextStrokePath(self.0);
            CGContextRestoreGState(self.0);
        }
    }
    pub fn text_fit(&self, value: &str, at: Point, width: f64, size: f64, color: u32) {
        let label: String = value.chars().filter(|ch| !ch.is_control()).collect();
        self.text(&label, at, size, Font::Normal, Align::Fit(width), color);
    }
    // y is the baseline. System font roles require no font files in the bundle.
    pub fn text(&self, value: &str, at: Point, size: f64, font: Font, align: Align, color: u32) {
        let (x, y) = at;
        let kind = match font {
            Font::Normal => 2,
            Font::Bold => 3,
        };
        let [r, g, b] = rgb(color);
        let c = self.0;
        // SAFETY: CF copies the UTF-8 bytes. The non-retaining dictionary
        // borrows both attributes only while the matching owned references
        // are alive. Release all create-rule objects in reverse order.
        unsafe {
            let string = CFStringCreateWithBytes(
                null(),
                value.as_ptr(),
                value.len() as isize,
                0x08000100,
                0,
            );
            let font = CTFontCreateUIFontForLanguage(kind, size, null());
            let ink = CGColorCreateGenericRGB(r, g, b, 1.);
            let keys = [kCTFontAttributeName, kCTForegroundColorAttributeName];
            let values = [font, ink];
            let attrs =
                CFDictionaryCreate(null(), keys.as_ptr(), values.as_ptr(), 2, null(), null());
            let text = CFAttributedStringCreate(null(), string, attrs);
            let line = CTLineCreateWithAttributedString(text);
            let width = CTLineGetTypographicBounds(
                line,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            let mut line = line;
            if let Align::Fit(limit) = align
                && width > limit
            {
                let dots = "…";
                let token = CFStringCreateWithBytes(
                    null(),
                    dots.as_ptr(),
                    dots.len() as isize,
                    0x08000100,
                    0,
                );
                let label = CFAttributedStringCreate(null(), token, attrs);
                let ellipsis = CTLineCreateWithAttributedString(label);
                // kCTLineTruncationMiddle preserves the filename extension.
                let short = CTLineCreateTruncatedLine(line, limit, 2, ellipsis);
                for item in [ellipsis, label, token, line] {
                    CFRelease(item);
                }
                line = short;
            }
            let offset = match align {
                Align::Left | Align::Fit(_) => 0.,
                Align::Center => width * 0.5,
                Align::Right => width,
            };
            CGContextSaveGState(c);
            CGContextTranslateCTM(c, x - offset, y);
            CGContextScaleCTM(c, 1., -1.);
            CGContextSetTextMatrix(c, Transform(1., 0., 0., 1., 0., 0.));
            CGContextSetTextPosition(c, 0., 0.);
            if !line.is_null() {
                CTLineDraw(line, c);
                CFRelease(line);
            }
            CGContextRestoreGState(c);
            for item in [text, attrs, ink, font, string] {
                CFRelease(item);
            }
        }
    }
}
