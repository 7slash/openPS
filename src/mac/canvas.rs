//! Minimal immediate-mode drawing for a flipped NSView. Only this layer and
//! window.rs talk to the native graphics APIs. Coordinates are logical points.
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
    fn CGImageRelease(image: Ref);
    fn CGColorSpaceCreateWithName(name: Ref) -> Ref;
    fn CGColorSpaceRelease(space: Ref);
    static kCGColorSpaceSRGB: Ref;
    fn CGBitmapContextGetData(c: Ctx) -> Ctx;
    fn CGBitmapContextGetBytesPerRow(c: Ctx) -> usize;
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

pub struct Canvas {
    ctx: Ctx,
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
    pub unsafe fn with(c: Ctx, draw: impl FnOnce(&Self)) {
        let canvas = Canvas { ctx: c };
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
    /// The size of a frame in device pixels.
    pub fn device(&self, [x, y, w, h]: [f64; 4]) -> (usize, usize) {
        // SAFETY: Convert with the same live CTM, including the backing scale.
        let Rect(_, _, dw, dh) =
            unsafe { CGContextConvertRectToDeviceSpace(self.ctx, Rect(x, y, w, h)) };
        (dw.round() as usize, dh.round() as usize)
    }
    /// Lay premultiplied 0xAARRGGBB pixels over a frame of `device` size.
    pub fn stamp(&self, picture: &[u32], (width, height): (usize, usize), frame: [f64; 4]) {
        assert!(width > 0 && picture.len() == width * height);
        let [x, y, w, h] = frame;
        // SAFETY: Quartz allocates the rows, which hold at least width pixels
        // each. CreateImage keeps them after the context is gone. Every
        // Create is balanced, and the conversions use the live CTM.
        unsafe {
            let space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
            // kCGImageByteOrder32Little | kCGImageAlphaPremultipliedFirst.
            let c = CGBitmapContextCreate(null_mut(), width, height, 8, width * 4, space, 0x2002);
            CGColorSpaceRelease(space);
            if c.is_null() {
                return;
            }
            let (data, stride) = (CGBitmapContextGetData(c), CGBitmapContextGetBytesPerRow(c));
            for (row, line) in picture.chunks_exact(width).enumerate() {
                let to = data.cast::<u8>().add(row * stride).cast::<u32>();
                std::ptr::copy_nonoverlapping(line.as_ptr(), to, width);
            }
            let image = CGBitmapContextCreateImage(c);
            CGContextRelease(c);
            if image.is_null() {
                return;
            }
            let Rect(dx, dy, ..) = CGContextConvertRectToDeviceSpace(self.ctx, Rect(x, y, w, h));
            let pixels = Rect(dx.round(), dy.round(), width as f64, height as f64);
            let Rect(x, y, w, h) = CGContextConvertRectToUserSpace(self.ctx, pixels);
            // NSView is flipped, Quartz images use a bottom-left origin.
            self.group([1., 0., 0., -1., x, y + h], || {
                CGContextSetInterpolationQuality(self.ctx, 1);
                CGContextDrawImage(self.ctx, Rect(0., 0., w, h), image);
            });
            CGImageRelease(image);
        }
    }
    /// One centred line in place of the picture.
    pub fn notice(&self, text: &str, at: Point) {
        self.text(text, at, 14., Font::Normal, Align::Center, 0xa9aeb0);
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
