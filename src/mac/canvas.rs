//! Minimal immediate-mode drawing for a flipped NSView. Only this layer and
//! window.rs talk to the native graphics APIs. Coordinates are logical points.
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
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
    fn CGContextConvertRectToDeviceSpace(c: Ctx, rect: Rect) -> Rect;
    fn CGContextConvertRectToUserSpace(c: Ctx, rect: Rect) -> Rect;
    fn CGImageGetWidth(image: Ref) -> usize;
    fn CGImageGetColorSpace(image: Ref) -> Ref;
    fn CGBitmapContextCreate(
        data: Ctx,
        width: usize,
        height: usize,
        bits: usize,
        stride: usize,
        color_space: Ref,
        info: u32,
    ) -> Ctx;
    fn CGBitmapContextCreateImage(c: Ctx) -> Ref;
    fn CGContextRelease(c: Ctx);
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
    fn CGContextClip(c: Ctx);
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
    static kCFAllocatorNull: Ref;
    fn CFDataCreateWithBytesNoCopy(alloc: Ref, bytes: *const u8, len: isize, free: Ref) -> Ref;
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

// Keep one display-sized bitmap per pose. Replaying a note or moving the
// meter shouldn't resample a 22-megapixel image on every draw.
pub struct Image {
    png: &'static [u8],
    cache: RefCell<Option<(usize, usize, Bitmap)>>,
}

impl Image {
    pub fn png(png: &'static [u8]) -> Self {
        Self {
            png,
            cache: RefCell::new(None),
        }
    }

    /// Give back the memory of an image that is no longer shown.
    pub fn forget(&self) {
        self.cache.take();
    }
}

struct Bitmap(Ref);

impl Bitmap {
    fn decode(bytes: &'static [u8]) -> Option<Self> {
        // SAFETY: The embedded image lives for the entire process. The null
        // allocator prevents CFData from freeing it. Balance every Create.
        unsafe {
            let data = CFDataCreateWithBytesNoCopy(
                null(),
                bytes.as_ptr(),
                bytes.len() as isize,
                kCFAllocatorNull,
            );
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
    fn downsample(self, width: usize, height: usize) -> Self {
        // SAFETY: The source owns the colour space throughout the draw.
        // Quartz allocates the pixel buffer. CreateImage retains the result
        // after the context is released. Fall back to the source on failure.
        unsafe {
            let space = CGImageGetColorSpace(self.0);
            if width == 0 || height == 0 || width >= CGImageGetWidth(self.0) || space.is_null() {
                return self;
            }
            // kCGImageByteOrder32Little | kCGImageAlphaPremultipliedFirst.
            let c = CGBitmapContextCreate(null_mut(), width, height, 8, width * 4, space, 0x2002);
            if c.is_null() {
                return self;
            }
            CGContextSetBlendMode(c, 17); // kCGBlendModeCopy, including transparent pixels
            CGContextSetInterpolationQuality(c, 3);
            CGContextDrawImage(c, Rect(0., 0., width as f64, height as f64), self.0);
            let scaled = CGBitmapContextCreateImage(c);
            CGContextRelease(c);
            if scaled.is_null() { self } else { Self(scaled) }
        }
    }
}
impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: only owned, non-null images are wrapped.
        unsafe { CFRelease(self.0) }
    }
}
pub struct Canvas {
    ctx: Ctx,
    resizing: bool,
}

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
    /// SAFETY: c must be a live drawing context (normally NSView's drawRect:).
    /// Only lend the wrapper until drawing returns, never transfer ownership.
    pub unsafe fn with(c: Ctx, resizing: bool, draw: impl FnOnce(&Self)) {
        let canvas = Canvas { ctx: c, resizing };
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
            CGContextSaveGState(self.ctx);
            CGContextConcatCTM(self.ctx, Transform(a, b, c, d, x, y));
            draw();
            CGContextRestoreGState(self.ctx);
        }
    }
    /// The Windows canvas decodes in the background here. Image I/O is
    /// quick enough to do so at the first draw.
    pub fn preload(&self, _: &Image, _: [f64; 4]) -> bool {
        true
    }
    /// Decode for the given frame without drawing, so that `patch` can use
    /// the image. False if it cannot be decoded.
    pub fn load(&self, image: &Image, [x, y, w, h]: [f64; 4]) -> bool {
        // SAFETY: Convert with the same live CTM, including the backing scale.
        let Rect(_, _, dw, dh) =
            unsafe { CGContextConvertRectToDeviceSpace(self.ctx, Rect(x, y, w, h)) };
        let (width, height) = (dw.round() as usize, dh.round() as usize);
        let mut cache = image.cache.borrow_mut();
        if width > 0
            && height > 0
            && cache
                .as_ref()
                .is_none_or(|&(cw, ch, _)| !self.resizing && (cw, ch) != (width, height))
        {
            *cache = Bitmap::decode(image.png)
                .map(|source| (width, height, source.downsample(width, height)));
        }
        cache.is_some()
    }
    /// Draw once per device pixel, returning the same pixel-aligned bounds
    /// for the wire and key overlays. The piano has no rotation or shear.
    pub fn image(&self, image: &Image, [x, y, w, h]: [f64; 4]) -> Option<[f64; 4]> {
        // SAFETY: Convert with the same live CTM, including the backing scale.
        let device = unsafe { CGContextConvertRectToDeviceSpace(self.ctx, Rect(x, y, w, h)) };
        let Rect(dx, dy, dw, dh) = device;
        let (width, height) = (dw.round() as usize, dh.round() as usize);
        if width == 0 || height == 0 {
            return None;
        }
        let mut cache = image.cache.borrow_mut();
        // During a live resize, stretch the last good bitmap until AppKit
        // settles on a size. Do not decode all the pixels at every mouse move.
        if cache
            .as_ref()
            .is_none_or(|&(cw, ch, _)| !self.resizing && (cw, ch) != (width, height))
        {
            let source = Bitmap::decode(image.png)?;
            *cache = Some((width, height, source.downsample(width, height)));
        }
        let (_, _, bitmap) = cache.as_ref()?;
        let pixels = Rect(dx.round(), dy.round(), width as f64, height as f64);
        // SAFETY: Pixel coordinates are converted back in the same context.
        let Rect(x, y, w, h) = unsafe { CGContextConvertRectToUserSpace(self.ctx, pixels) };
        // NSView is flipped, Quartz images use a bottom-left origin.
        self.group([1., 0., 0., -1., x, y + h], || {
            // SAFETY: both references are live for this synchronous draw.
            unsafe {
                let quality = if self.resizing {
                    2
                } else if CGImageGetWidth(bitmap.0) == width {
                    1
                } else {
                    3
                };
                CGContextSetInterpolationQuality(self.ctx, quality);
                CGContextDrawImage(self.ctx, Rect(0., 0., w, h), bitmap.0);
            }
        });
        Some([x, y, w, h])
    }
    fn color(&self, color: u32) {
        let [r, g, b] = rgb(color);
        // SAFETY: channel values are normalized for the live drawing context.
        unsafe {
            CGContextSetRGBFillColor(self.ctx, r, g, b, 1.);
        }
    }
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        self.color(color);
        // SAFETY: CGRect is four consecutive CGFloats on 64-bit macOS.
        unsafe {
            CGContextFillRect(self.ctx, Rect(x, y, w, h));
        }
    }
    pub fn circle(&self, x: f64, y: f64, r: f64, color: u32) {
        self.color(color);
        // SAFETY: same context and rectangle layout as rect().
        unsafe {
            CGContextFillEllipseInRect(self.ctx, Rect(x - r, y - r, 2. * r, 2. * r));
        }
    }
    pub fn round(&self, x: f64, y: f64, w: f64, h: f64, r: f64, color: u32) {
        self.color(color);
        // SAFETY: null transform means identity. AddPath copies the path.
        unsafe {
            let path = CGPathCreateWithRoundedRect(Rect(x, y, w, h), r, r, null());
            if !path.is_null() {
                CGContextBeginPath(self.ctx);
                CGContextAddPath(self.ctx, path);
                CGPathRelease(path);
                CGContextFillPath(self.ctx);
            }
        }
    }
    fn path(&self, p: &[Point]) {
        // SAFETY: synchronous point-by-point transfer, no slice pointer retained.
        unsafe {
            CGContextBeginPath(self.ctx);
            if let Some((&(x, y), rest)) = p.split_first() {
                CGContextMoveToPoint(self.ctx, x, y);
                for &(x, y) in rest {
                    CGContextAddLineToPoint(self.ctx, x, y);
                }
            }
        }
    }
    pub fn poly(&self, p: &[Point], color: u32) {
        self.path(p);
        self.color(color);
        // SAFETY: complete and consume this context's current path.
        unsafe {
            CGContextClosePath(self.ctx);
            CGContextFillPath(self.ctx);
        }
    }
    /// A translucent polygon.
    pub fn wash(&self, p: &[Point], color: u32, alpha: f64) {
        self.path(p);
        let [r, g, b] = rgb(color);
        // SAFETY: complete and consume this context's current path.
        unsafe {
            CGContextSetRGBFillColor(self.ctx, r, g, b, alpha);
            CGContextClosePath(self.ctx);
            CGContextFillPath(self.ctx);
        }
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
        let Some((_, _, bitmap)) = cache.as_ref() else {
            return;
        };
        self.poly(shape, under);
        // SAFETY: balanced state operations on the borrowed context. The
        // cached image is live for this synchronous draw.
        unsafe {
            CGContextSaveGState(self.ctx);
            self.path(shape);
            CGContextClosePath(self.ctx);
            CGContextClip(self.ctx);
            let [a, b, c, d, u, v] = motion;
            CGContextConcatCTM(self.ctx, Transform(a, b, c, d, u, v));
            CGContextConcatCTM(self.ctx, Transform(1., 0., 0., -1., x, y + h));
            CGContextSetInterpolationQuality(self.ctx, 2);
            CGContextDrawImage(self.ctx, Rect(0., 0., w, h), bitmap.0);
            CGContextRestoreGState(self.ctx);
        }
    }
    pub fn line(&self, p: &[Point], width: f64, color: u32) {
        self.path(p);
        let [r, g, b] = rgb(color);
        // SAFETY: stroke the path constructed on this same context.
        unsafe {
            CGContextSetRGBStrokeColor(self.ctx, r, g, b, 1.);
            CGContextSetLineWidth(self.ctx, width);
            CGContextStrokePath(self.ctx);
        }
    }
    // A lacquer reflection must leave the brighter brass inlay visible.
    pub fn reflected_key(&self, shape: &[Point], color: u32) {
        // SAFETY: kCGBlendModeLighten is 5. Scope it to this one fill.
        unsafe {
            CGContextSaveGState(self.ctx);
            CGContextSetBlendMode(self.ctx, 5);
            self.poly(shape, color);
            CGContextRestoreGState(self.ctx);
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
            CGContextSaveGState(self.ctx);
            CGContextSetLineCap(self.ctx, 0);
            CGContextBeginPath(self.ctx);
            for [(x, y), (u, v)] in lines {
                CGContextMoveToPoint(self.ctx, x, y);
                CGContextAddLineToPoint(self.ctx, u, v);
            }
            CGContextSetRGBStrokeColor(self.ctx, r, g, b, alpha);
            CGContextSetLineWidth(self.ctx, width);
            CGContextStrokePath(self.ctx);
            CGContextRestoreGState(self.ctx);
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
        let c = self.ctx;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_uses_the_backing_scale_and_refreshes_after_live_resize() {
        let photo = Image::png(include_bytes!("../../macos/grand/shut.png"));
        let source = Bitmap::decode(photo.png).unwrap();
        // SAFETY: The decoded image owns the RGB space for the test. The
        // context owns its storage and stays live for all three draws.
        unsafe {
            let space = CGImageGetColorSpace(source.0);
            let ctx = CGBitmapContextCreate(null_mut(), 256, 256, 8, 1024, space, 0x2002);
            assert!(!ctx.is_null());
            let draw = |width, resizing| {
                Canvas::with(ctx, resizing, |c| {
                    c.group([2., 0., 0., -2., 0., 256.], || {
                        let bounds = c.image(&photo, [0.15, 0.15, width, 39.5]).unwrap();
                        // All four edges used for key and string projection
                        // must land on device pixels in the flipped context.
                        assert!(bounds.iter().all(|x| (x * 2.).fract() == 0.));
                    });
                });
                let cache = photo.cache.borrow();
                let (w, h, bitmap) = cache.as_ref().unwrap();
                assert_eq!(CGImageGetWidth(bitmap.0), *w);
                (*w, *h)
            };
            assert_eq!(draw(65., false), (130, 79));
            assert_eq!(draw(99.4, true), (130, 79));
            assert_eq!(draw(99.4, false), (199, 79));
            CGContextRelease(ctx);
        }
    }
}
