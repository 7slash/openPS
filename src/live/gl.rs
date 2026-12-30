//! The few OpenGL 3.3 functions that the piano needs, and a context without
//! a window: WGL on Windows, CGL on macOS, EGL elsewhere for the tests.
use std::ffi::{CStr, c_char, c_void};
use std::ptr::null_mut;

type Ptr = *mut c_void;
pub type Name = u32;

macro_rules! functions {
    ($($name:ident($($arg:ident: $kind:ty),*) $(-> $out:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct Gl { $(pub $name: unsafe extern "system" fn($($kind),*) $(-> $out)?,)* }
        impl Gl {
            /// SAFETY: a context must be current, and `find` must return
            /// the address of the named OpenGL function or null.
            unsafe fn load(find: impl Fn(&CStr) -> Ptr) -> Result<Self, String> {
                Ok(Self { $($name: {
                    let name = concat!("gl", stringify!($name), "\0");
                    // SAFETY: the literal ends with its only null byte.
                    let at = find(unsafe { CStr::from_bytes_with_nul_unchecked(name.as_bytes()) });
                    if at.is_null() {
                        return Err(format!("OpenGL has no {}", stringify!($name)));
                    }
                    // SAFETY: the driver implements this signature from glcorearb.h.
                    unsafe { std::mem::transmute::<Ptr, unsafe extern "system" fn($($kind),*) $(-> $out)?>(at) }
                },)* })
            }
        }
    };
}

functions! {
    ActiveTexture(unit: u32);
    AttachShader(program: Name, shader: Name);
    BindAttribLocation(program: Name, index: u32, name: *const c_char);
    BindBuffer(target: u32, buffer: Name);
    BindFramebuffer(target: u32, buffer: Name);
    BindRenderbuffer(target: u32, buffer: Name);
    BindTexture(target: u32, texture: Name);
    BindVertexArray(array: Name);
    BlendFunc(source: u32, target: u32);
    BlitFramebuffer(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, mask: u32, filter: u32);
    BufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    CheckFramebufferStatus(target: u32) -> u32;
    Clear(mask: u32);
    ClearColor(r: f32, g: f32, b: f32, a: f32);
    CompileShader(shader: Name);
    CreateProgram() -> Name;
    CreateShader(kind: u32) -> Name;
    DeleteBuffers(count: i32, names: *const Name);
    DeleteFramebuffers(count: i32, names: *const Name);
    DeleteRenderbuffers(count: i32, names: *const Name);
    DeleteShader(shader: Name);
    DeleteTextures(count: i32, names: *const Name);
    DeleteVertexArrays(count: i32, names: *const Name);
    DepthMask(on: u8);
    Disable(what: u32);
    DrawArrays(mode: u32, first: i32, count: i32);
    DrawElements(mode: u32, count: i32, kind: u32, offset: *const c_void);
    Enable(what: u32);
    EnableVertexAttribArray(index: u32);
    FramebufferRenderbuffer(target: u32, attachment: u32, kind: u32, buffer: Name);
    FramebufferTexture2D(target: u32, attachment: u32, kind: u32, texture: Name, level: i32);
    GenBuffers(count: i32, names: *mut Name);
    GenFramebuffers(count: i32, names: *mut Name);
    GenRenderbuffers(count: i32, names: *mut Name);
    GenTextures(count: i32, names: *mut Name);
    GenVertexArrays(count: i32, names: *mut Name);
    GetIntegerv(what: u32, value: *mut i32);
    GetProgramInfoLog(program: Name, size: i32, length: *mut i32, log: *mut u8);
    GetProgramiv(program: Name, what: u32, value: *mut i32);
    GetShaderInfoLog(shader: Name, size: i32, length: *mut i32, log: *mut u8);
    GetShaderiv(shader: Name, what: u32, value: *mut i32);
    GetString(what: u32) -> *const c_char;
    GetUniformLocation(program: Name, name: *const c_char) -> i32;
    LinkProgram(program: Name);
    PixelStorei(what: u32, value: i32);
    ReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, kind: u32, data: *mut c_void);
    RenderbufferStorageMultisample(target: u32, samples: i32, format: u32, w: i32, h: i32);
    ShaderSource(shader: Name, count: i32, text: *const *const c_char, length: *const i32);
    TexImage2D(target: u32, level: i32, inner: i32, w: i32, h: i32, border: i32, format: u32, kind: u32, data: *const c_void);
    TexImage3D(target: u32, level: i32, inner: i32, w: i32, h: i32, d: i32, border: i32, format: u32, kind: u32, data: *const c_void);
    TexParameteri(target: u32, what: u32, value: i32);
    Uniform1fv(at: i32, count: i32, value: *const f32);
    Uniform1i(at: i32, value: i32);
    Uniform2fv(at: i32, count: i32, value: *const f32);
    Uniform3fv(at: i32, count: i32, value: *const f32);
    Uniform4fv(at: i32, count: i32, value: *const f32);
    UseProgram(program: Name);
    VertexAttribIPointer(index: u32, size: i32, kind: u32, stride: i32, offset: *const c_void);
    VertexAttribPointer(index: u32, size: i32, kind: u32, normalized: u8, stride: i32, offset: *const c_void);
    Viewport(x: i32, y: i32, w: i32, h: i32);
}

pub const ARRAY_BUFFER: u32 = 0x8892;
pub const BGRA: u32 = 0x80e1;
pub const BLEND: u32 = 0x0be2;
pub const CLAMP: i32 = 0x812f;
pub const CLIP_DISTANCE0: u32 = 0x3000;
pub const COLOR_ATTACHMENT0: u32 = 0x8ce0;
pub const COLOR_BIT: u32 = 0x4000;
pub const COMPILE_STATUS: u32 = 0x8b81;
pub const DEPTH_ATTACHMENT: u32 = 0x8d00;
pub const DEPTH_BIT: u32 = 0x100;
pub const DEPTH_COMPONENT32F: u32 = 0x8cac;
pub const DEPTH_TEST: u32 = 0x0b71;
pub const DRAW_FRAMEBUFFER: u32 = 0x8ca9;
pub const ELEMENT_ARRAY_BUFFER: u32 = 0x8893;
pub const FLOAT: u32 = 0x1406;
pub const FRAGMENT_SHADER: u32 = 0x8b30;
pub const FRAMEBUFFER: u32 = 0x8d40;
pub const FRAMEBUFFER_COMPLETE: u32 = 0x8cd5;
pub const LINEAR: i32 = 0x2601;
pub const LINK_STATUS: u32 = 0x8b82;
pub const MAG_FILTER: u32 = 0x2800;
pub const MAX_SAMPLES: u32 = 0x8d57;
pub const MIN_FILTER: u32 = 0x2801;
pub const MULTISAMPLE: u32 = 0x809d;
pub const NEAREST: i32 = 0x2600;
pub const ONE: u32 = 1;
pub const ONE_MINUS_SRC_ALPHA: u32 = 0x303;
pub const READ_FRAMEBUFFER: u32 = 0x8ca8;
pub const RENDERBUFFER: u32 = 0x8d41;
pub const RENDERER: u32 = 0x1f01;
pub const RGB: u32 = 0x1907;
pub const RGB8: i32 = 0x8051;
pub const RGBA: u32 = 0x1908;
pub const RGBA16F: i32 = 0x881a;
pub const RGBA32F: i32 = 0x8814;
pub const RGBA8: u32 = 0x8058;
pub const SHORT: u32 = 0x1402;
pub const STATIC_DRAW: u32 = 0x88e4;
pub const STREAM_DRAW: u32 = 0x88e0;
pub const TEXTURE0: u32 = 0x84c0;
pub const TEXTURE_2D: u32 = 0x0de1;
pub const TEXTURE_3D: u32 = 0x806f;
pub const TRIANGLES: u32 = 4;
pub const UNPACK_ALIGNMENT: u32 = 0x0cf5;
pub const UNSIGNED_BYTE: u32 = 0x1401;
pub const UNSIGNED_INT: u32 = 0x1405;
pub const UNSIGNED_INT_2_10_10_10_REV: u32 = 0x8368;
pub const UNSIGNED_INT_8_8_8_8_REV: u32 = 0x8367;
pub const UNSIGNED_SHORT: u32 = 0x1403;
pub const VERTEX_SHADER: u32 = 0x8b31;
pub const WRAP_R: u32 = 0x8072;
pub const WRAP_S: u32 = 0x2802;
pub const WRAP_T: u32 = 0x2803;

#[cfg(windows)]
#[allow(clashing_extern_declarations)] // window.rs has its own types
mod system {
    use super::*;
    use std::ptr::null;
    #[repr(C)]
    struct Class {
        size: u32,
        style: u32,
        procedure: Ptr,
        extra: [i32; 2],
        instance: Ptr,
        icon: Ptr,
        cursor: Ptr,
        background: Ptr,
        menu: *const u16,
        name: *const u16,
        small: Ptr,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Format {
        size: u16,
        version: u16,
        flags: u32,
        kind: u8,
        color: u8,
        channels: [u8; 6],
        alpha: [u8; 2],
        accumulation: [u8; 5],
        depth: u8,
        stencil: u8,
        auxiliary: u8,
        layer: u8,
        reserved: u8,
        masks: [u32; 3],
    }
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn RegisterClassExW(class: *const Class) -> u16;
        #[rustfmt::skip]
        fn CreateWindowExW(
            extra: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Ptr,
            menu: Ptr,
            instance: Ptr,
            data: Ptr,
        ) -> Ptr;
        fn DefWindowProcW(window: Ptr, message: u32, a: usize, b: isize) -> isize;
        fn GetDC(window: Ptr) -> Ptr;
    }
    #[link(name = "gdi32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn ChoosePixelFormat(dc: Ptr, format: *const Format) -> i32;
        fn SetPixelFormat(dc: Ptr, index: i32, format: *const Format) -> i32;
    }
    #[link(name = "opengl32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn wglCreateContext(dc: Ptr) -> Ptr;
        fn wglDeleteContext(context: Ptr) -> i32;
        fn wglMakeCurrent(dc: Ptr, context: Ptr) -> i32;
        fn wglGetProcAddress(name: *const c_char) -> Ptr;
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Ptr;
        fn GetProcAddress(module: Ptr, name: *const c_char) -> Ptr;
    }
    // Drivers of laptops with two graphics chips look for these.
    #[unsafe(no_mangle)]
    #[used]
    pub static NvOptimusEnablement: u32 = 1;
    #[unsafe(no_mangle)]
    #[used]
    pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    /// Make a 3.3 core context current on this thread, for the life of the process.
    pub fn open() -> Result<impl Fn(&CStr) -> Ptr, String> {
        // SAFETY: Signatures follow winuser.h, wingdi.h and wglext.h. All
        // pointers are live for the calls. The window is never shown and,
        // like its context, lives as long as the process.
        unsafe {
            let name = wide("openPS graphics");
            let instance = GetModuleHandleW(null());
            let class = Class {
                size: size_of::<Class>() as u32,
                style: 0x20, // CS_OWNDC
                procedure: DefWindowProcW as *const () as Ptr,
                extra: [0; 2],
                instance,
                icon: null_mut(),
                cursor: null_mut(),
                background: null_mut(),
                menu: null(),
                name: name.as_ptr(),
                small: null_mut(),
            };
            RegisterClassExW(&class);
            #[rustfmt::skip]
            let window = CreateWindowExW(0, name.as_ptr(), name.as_ptr(), 0x8000_0000,
                0, 0, 8, 8, null_mut(), null_mut(), instance, null_mut());
            let dc = GetDC(window);
            let format = Format {
                size: size_of::<Format>() as u16,
                version: 1,
                flags: 0x4 | 0x20 | 1, // window, OpenGL, two buffers
                color: 32,
                depth: 24,
                ..Default::default()
            };
            if window.is_null() || SetPixelFormat(dc, ChoosePixelFormat(dc, &format), &format) == 0
            {
                return Err("No pixel format for OpenGL".into());
            }
            let first = wglCreateContext(dc);
            if first.is_null() || wglMakeCurrent(dc, first) == 0 {
                return Err("OpenGL is not available".into());
            }
            let create = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr());
            if create.is_null() {
                return Err("The graphics driver is too old".into());
            }
            type Create = unsafe extern "system" fn(Ptr, Ptr, *const i32) -> Ptr;
            let create = std::mem::transmute::<Ptr, Create>(create);
            // Major, minor and the core profile.
            let wanted = [0x2091, 3, 0x2092, 3, 0x9126, 1, 0];
            let context = create(dc, null_mut(), wanted.as_ptr());
            wglMakeCurrent(dc, null_mut());
            wglDeleteContext(first);
            if context.is_null() || wglMakeCurrent(dc, context) == 0 {
                return Err("The graphics driver has no OpenGL 3.3".into());
            }
            let library = GetModuleHandleW(wide("opengl32.dll").as_ptr());
            Ok(move |name: &CStr| {
                // Old functions come from the library itself. The driver
                // reports them as missing with a small number.
                let at = wglGetProcAddress(name.as_ptr());
                if (-1..=3).contains(&(at as isize)) {
                    GetProcAddress(library, name.as_ptr())
                } else {
                    at
                }
            })
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    #[link(name = "OpenGL", kind = "framework")]
    unsafe extern "C" {
        fn CGLChoosePixelFormat(wanted: *const i32, format: *mut Ptr, count: *mut i32) -> i32;
        fn CGLCreateContext(format: Ptr, share: Ptr, context: *mut Ptr) -> i32;
        fn CGLSetCurrentContext(context: Ptr) -> i32;
    }
    unsafe extern "C" {
        fn dlsym(library: Ptr, name: *const c_char) -> Ptr;
    }
    /// Make a core context current on this thread, for the life of the process.
    pub fn open() -> Result<impl Fn(&CStr) -> Ptr, String> {
        // kCGLPFAOpenGLProfile with 3.2 core, which gives the newest one,
        // kCGLPFAAccelerated and kCGLPFAAllowOfflineRenderers.
        let wanted = [99, 0x3200, 73, 96, 0];
        let (mut format, mut count, mut context) = (null_mut(), 0, null_mut());
        // SAFETY: signatures follow OpenGL/OpenGL.h, and all pointers are live.
        unsafe {
            if CGLChoosePixelFormat(wanted.as_ptr(), &mut format, &mut count) != 0
                || format.is_null()
                || CGLCreateContext(format, null_mut(), &mut context) != 0
                || CGLSetCurrentContext(context) != 0
            {
                return Err("OpenGL is not available".into());
            }
        }
        const DEFAULT: isize = -2; // RTLD_DEFAULT
        // SAFETY: the framework is linked, so its functions are visible.
        Ok(|name: &CStr| unsafe { dlsym(DEFAULT as Ptr, name.as_ptr()) })
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod system {
    use super::*;
    use std::ptr::null;
    unsafe extern "C" {
        fn dlopen(name: *const c_char, flags: i32) -> Ptr;
        fn dlsym(library: Ptr, name: *const c_char) -> Ptr;
    }
    /// Make a context without any display current on this thread.
    pub fn open() -> Result<impl Fn(&CStr) -> Ptr, String> {
        // SAFETY: signatures follow EGL/egl.h, and all pointers are live.
        unsafe {
            let library = dlopen(c"libEGL.so.1".as_ptr(), 2);
            let find = |name: &CStr| {
                (!library.is_null())
                    .then(|| dlsym(library, name.as_ptr()))
                    .filter(|p| !p.is_null())
                    .ok_or("EGL is not available")
            };
            macro_rules! egl {
                ($name:literal, $kind:ty) => {
                    std::mem::transmute::<Ptr, $kind>(find($name)?)
                };
            }
            let address = egl!(c"eglGetProcAddress", extern "C" fn(*const c_char) -> Ptr);
            type Display = extern "C" fn(u32, Ptr, *const isize) -> Ptr;
            let display = address(c"eglGetPlatformDisplay".as_ptr());
            if display.is_null() {
                return Err("EGL is too old".into());
            }
            let display = std::mem::transmute::<Ptr, Display>(display);
            let display = display(0x31dd, null_mut(), null()); // surfaceless
            egl!(c"eglInitialize", extern "C" fn(Ptr, Ptr, Ptr) -> u32)(
                display,
                null_mut(),
                null_mut(),
            );
            egl!(c"eglBindAPI", extern "C" fn(u32) -> u32)(0x30a2);
            type Create = extern "C" fn(Ptr, Ptr, Ptr, *const i32) -> Ptr;
            let wanted = [0x3098, 3, 0x30fb, 3, 0x30fd, 1, 0x3038];
            let context =
                egl!(c"eglCreateContext", Create)(display, null_mut(), null_mut(), wanted.as_ptr());
            type Current = extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> u32;
            if context.is_null()
                || egl!(c"eglMakeCurrent", Current)(display, null_mut(), null_mut(), context) == 0
            {
                return Err("OpenGL is not available".into());
            }
            Ok(move |name: &CStr| address(name.as_ptr()))
        }
    }
}

impl Gl {
    /// Open a context on this thread. It stays current until the end.
    pub fn open() -> Result<Self, String> {
        let find = system::open()?;
        // SAFETY: the context has just become current.
        unsafe { Self::load(find) }
    }

    pub fn renderer(&self) -> String {
        // SAFETY: a static string of the driver.
        unsafe {
            let name = (self.GetString)(RENDERER);
            if name.is_null() {
                return String::new();
            }
            CStr::from_ptr(name).to_string_lossy().into_owned()
        }
    }

    /// Compile and link. The attributes get their numbers in order.
    pub fn program(&self, vertex: &str, fragment: &str, inputs: &[&CStr]) -> Result<Name, String> {
        // SAFETY: every string is live and has an explicit length or a null.
        unsafe {
            let program = (self.CreateProgram)();
            let mut log = [0_u8; 2048];
            let mut length = 0;
            for (kind, text) in [(VERTEX_SHADER, vertex), (FRAGMENT_SHADER, fragment)] {
                let shader = (self.CreateShader)(kind);
                (self.ShaderSource)(shader, 1, &text.as_ptr().cast(), &(text.len() as i32));
                (self.CompileShader)(shader);
                let mut good = 0;
                (self.GetShaderiv)(shader, COMPILE_STATUS, &mut good);
                if good == 0 {
                    (self.GetShaderInfoLog)(shader, 2048, &mut length, log.as_mut_ptr());
                    return Err(String::from_utf8_lossy(&log[..length as usize]).into());
                }
                (self.AttachShader)(program, shader);
                (self.DeleteShader)(shader);
            }
            for (i, name) in inputs.iter().enumerate() {
                (self.BindAttribLocation)(program, i as u32, name.as_ptr());
            }
            (self.LinkProgram)(program);
            let mut good = 0;
            (self.GetProgramiv)(program, LINK_STATUS, &mut good);
            if good == 0 {
                (self.GetProgramInfoLog)(program, 2048, &mut length, log.as_mut_ptr());
                return Err(String::from_utf8_lossy(&log[..length as usize]).into());
            }
            Ok(program)
        }
    }
}
