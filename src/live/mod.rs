//! Four concert grands in three dimensions, seen by three fixed cameras.
//! The light on wood, metal and felt was computed once for each camera and
//! is part of the surfaces. The moving parts, the grain and the reflections
//! of the studio in the lacquer are drawn here, off screen.
mod gl;
pub mod scene;

use gl::{Gl, Name};
use openps::{KEYS, LOW, Make};
use scene::{Scene, V3};
use std::ffi::{CStr, c_void};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    Side,
    Front,
    Action,
}

/// Everything that moves, as fractions of its full travel. The keys count
/// from LOW, or from the lowest key of one piano after `from`.
#[derive(Clone, PartialEq)]
pub struct Pose {
    pub held: [bool; KEYS],
    pub keys: [f64; KEYS],
    pub dampers: [f64; KEYS],
    pub hammers: [f64; KEYS],
    pub pedals: [f64; 3], // soft, sostenuto, sustain
}

impl Pose {
    pub const REST: Self = Self {
        held: [false; KEYS],
        keys: [0.; KEYS],
        dampers: [0.; KEYS],
        hammers: [0.; KEYS],
        pedals: [0.; 3],
    };

    fn from(&self, low: u8) -> Self {
        let mut pose = self.clone();
        let more = usize::from(low - LOW);
        pose.held.rotate_left(more);
        for values in [&mut pose.keys, &mut pose.dampers, &mut pose.hammers] {
            values.rotate_left(more);
        }
        pose
    }

    /// Move part of the way towards a target. The audio thread reports
    /// positions once per block, which would look jerky on its own.
    pub fn follow(&mut self, target: &Self) {
        self.held = target.held;
        let pairs = (self.keys.iter_mut().zip(&target.keys))
            .chain(self.dampers.iter_mut().zip(&target.dampers))
            .chain(self.pedals.iter_mut().zip(&target.pedals));
        for (x, &to) in pairs {
            *x += 0.62 * (to - *x);
            if (*x - to).abs() < 0.02 {
                *x = to;
            }
        }
        for (x, &to) in self.hammers.iter_mut().zip(&target.hammers) {
            // Show every blow at once and let the hammer fall back visibly.
            *x = if to >= *x || *x - to < 0.02 {
                to
            } else {
                *x + 0.55 * (to - *x)
            };
        }
    }
}

/// How far the front leaf is folded over, and the angle of the lid, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub leaf: f32,
    pub lid: f32,
}

macro_rules! scenes {
    ($($make:literal),*) => {
        [$([
            include_bytes!(concat!("../../models/", $make, "-side.scene")),
            include_bytes!(concat!("../../models/", $make, "-front.scene")),
            include_bytes!(concat!("../../models/", $make, "-action.scene")),
        ]),*]
    };
}

/// The packed surfaces, in the order of `Make::ALL` and of `Angle`.
static MODELS: [[&[u8]; 3]; 4] = scenes!("steinway", "yamaha", "fazioli", "bosendorfer");
static TONE: &[u8; 33 * 33 * 33 * 3] = include_bytes!("../../models/tone.lut");

pub fn model(make: Make, angle: Angle) -> &'static [u8] {
    MODELS[make as usize][angle as usize]
}

/// The first three rows of a transformation.
type Matrix = [[f32; 4]; 3];
const STILL: Matrix = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];

fn turn(m: &Matrix, p: V3) -> V3 {
    m.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3])
}

/// Let the linear part of `m` act around a point.
fn about(mut m: Matrix, p: V3) -> Matrix {
    for row in &mut m {
        row[3] = 0.;
    }
    let to = turn(&m, p);
    for k in 0..3 {
        m[k][3] = p[k] - to[k];
    }
    m
}

fn tilt_x(p: V3, degrees: f32) -> Matrix {
    let (s, c) = degrees.to_radians().sin_cos();
    about([[1., 0., 0., 0.], [0., c, -s, 0.], [0., s, c, 0.]], p)
}

fn tilt_y(p: V3, degrees: f32) -> Matrix {
    let (s, c) = degrees.to_radians().sin_cos();
    about([[c, 0., s, 0.], [0., 1., 0., 0.], [-s, 0., c, 0.]], p)
}

/// First b, then a.
fn after(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let sum: f32 = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            sum + if j == 3 { a[i][3] } else { 0. }
        })
    })
}

/// Swing and stretch the lid stay about its foot, from one end to another.
fn swing(foot: V3, from: V3, to: V3) -> Matrix {
    let arm = |p: V3| {
        let d = [p[0] - foot[0], p[1] - foot[1], p[2] - foot[2]];
        let long = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        (d.map(|x| x / long), long)
    };
    let ((a, before), (b, now)) = (arm(from), arm(to));
    let [x, y, z] = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let k = 1. / (1. + a[0] * b[0] + a[1] * b[1] + a[2] * b[2]);
    let s = now / before;
    #[rustfmt::skip]
    let m = [
        [1. - k * (y * y + z * z), k * x * y - z, k * x * z + y, 0.],
        [k * x * y + z, 1. - k * (x * x + z * z), k * y * z - x, 0.],
        [k * x * z - y, k * y * z + x, 1. - k * (x * x + y * y), 0.],
    ];
    about(m.map(|r| r.map(|v| v * s)), foot)
}

// Numbers of the moving parts, as in art/cfx/live.py.
const LID: usize = 1;
const LEAF: usize = 2;
const STAY: usize = 3;
const PEDALS: usize = 4;
const SHELF: usize = 7;
const KEY: usize = 100;
const DAMPER: usize = 200;
const HAMMER: usize = 300;
const WIRE: usize = 400;
const PARTS: usize = 512;

/// A place, how much it glows and how much shade lies on it.
type Part = [[f32; 4]; 4];

fn parts(scene: &Scene, opening: Opening, pose: &Pose) -> Box<[Part; PARTS]> {
    let part =
        |m: Matrix, glow: f64, shade: f64| [m[0], m[1], m[2], [glow as f32, shade as f32, 0., 0.]];
    let mut out = Box::new([part(STILL, 0., 0.); PARTS]);
    let hinge = tilt_y(scene.pivot, 32. - opening.lid);
    out[LID] = part(hinge, 0., 0.);
    let fold = tilt_x([0., 0.610, 1.0315], opening.leaf);
    out[LEAF] = part(after(&fold, &hinge), 0., 0.);
    out[STAY] = if opening.lid < 0.5 {
        [[0.; 4]; 4] // stowed
    } else {
        let below = (opening.lid as usize).min(31);
        let t = opening.lid - below as f32;
        let end = std::array::from_fn(|k| {
            scene.lid_end[below][k] * (1. - t) + scene.lid_end[below + 1][k] * t
        });
        part(swing(scene.stay[0], scene.lid_end[32], end), 0., 0.)
    };
    if opening.leaf < 150. {
        out[SHELF] = [[0.; 4]; 4];
    }
    for (i, &t) in pose.pedals.iter().enumerate() {
        out[PEDALS + i] = part(tilt_x([0., 0.259, 0.078], 6.7 * t as f32), 0., 0.);
    }
    let throw = (46_f32 / 128.).asin().to_degrees();
    for i in 0..scene.keys.len() {
        let held = f64::from(pose.held[i]);
        let sharp = matches!((usize::from(scene.low) + i) % 12, 1 | 3 | 6 | 8 | 10);
        let glow = held * pose.keys[i] * if sharp { 0.62 } else { 0.5 };
        let down = tilt_x([0., 0.252, 0.711], 2.5 * pose.keys[i] as f32);
        out[KEY + i] = part(down, glow, 0.16 * pose.keys[i]);
        let mut up = STILL;
        up[2][3] = 0.011 * pose.dampers[i] as f32;
        out[DAMPER + i] = part(up, 0., 0.);
        if let Some(&axle) = scene.axles.get(i) {
            let blow = tilt_x(axle, throw * pose.hammers[i] as f32);
            out[HAMMER + i] = part(blow, held * 0.42, 0.);
        }
        out[WIRE + i] = part(STILL, held, 0.);
    }
    out
}

struct Loaded {
    scene: Scene<'static>,
    baked: (Name, i32),
    lacquer: (Name, i32),
    buffers: [Name; 4],
}

/// Buffers for one size of the picture.
struct Targets {
    size: (i32, i32),
    many: (Name, [Name; 2]),
    single: (Name, Name),
    small: (Name, Name),
    mirror: (Name, Name, Name),
}

struct Program {
    name: Name,
    eye: i32,
    ratio: i32,
    low: i32,
    size: i32,
    mirror: i32,
    only: i32,
    lid: i32,
    linear: i32,
    pixels: i32,
    camera: i32,
    grains: [i32; 3],
    lights: i32,
    stops: i32,
    count: i32,
}

pub struct Stage {
    gl: Gl,
    surface: Program,
    lacquer: Program,
    overlay: Name,
    textures: [Name; 2], // tone, parts
    loose: (Name, Name),
    loaded: Vec<((Make, Angle), Loaded)>,
    targets: Option<Targets>,
    /// Pixels in each direction and samples in each of them.
    detail: (i32, i32),
}

const LIGHTS: usize = 36;

impl Stage {
    pub fn new() -> Result<Self, String> {
        let gl = Gl::open()?;
        let vertex = include_str!("surface.vert");
        let fragment = include_str!("surface.frag");
        let with = |text: &str, define: &str| {
            text.replacen(
                "#version 330 core\n",
                &format!("#version 330 core\n{define}"),
                1,
            )
        };
        let define = format!("#define LACQUER\n#define LIGHTS {LIGHTS}\n");
        let inputs = [c"place", c"tag", c"stored", c"inside"];
        let surface = gl.program(vertex, fragment, &inputs)?;
        let lacquer = gl.program(&with(vertex, &define), &with(fragment, &define), &inputs)?;
        let overlay = gl.program(
            include_str!("overlay.vert"),
            include_str!("overlay.frag"),
            &[c"place", c"tint", c"shape"],
        )?;
        let mut textures = [0; 2];
        let (mut array, mut buffer, mut most) = (0, 0, 0);
        // SAFETY: a current context. The tables outlive the calls, and their
        // sizes follow from their types.
        unsafe {
            (gl.GenTextures)(2, textures.as_mut_ptr());
            (gl.ActiveTexture)(gl::TEXTURE0);
            (gl.BindTexture)(gl::TEXTURE_3D, textures[0]);
            (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 1);
            #[rustfmt::skip]
            (gl.TexImage3D)(gl::TEXTURE_3D, 0, gl::RGB8, 33, 33, 33, 0, gl::RGB, gl::UNSIGNED_BYTE,
                TONE.as_ptr().cast());
            for (what, value) in [
                (gl::MIN_FILTER, gl::LINEAR),
                (gl::MAG_FILTER, gl::LINEAR),
                (gl::WRAP_S, gl::CLAMP),
                (gl::WRAP_T, gl::CLAMP),
                (gl::WRAP_R, gl::CLAMP),
            ] {
                (gl.TexParameteri)(gl::TEXTURE_3D, what, value);
            }
            (gl.ActiveTexture)(gl::TEXTURE0 + 1);
            (gl.BindTexture)(gl::TEXTURE_2D, textures[1]);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::MIN_FILTER, gl::NEAREST);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::MAG_FILTER, gl::NEAREST);
            (gl.GenVertexArrays)(1, &mut array);
            (gl.GenBuffers)(1, &mut buffer);
            (gl.BindVertexArray)(array);
            (gl.BindBuffer)(gl::ARRAY_BUFFER, buffer);
            for (index, size, offset) in [(0, 4, 0), (1, 4, 16), (2, 3, 32)] {
                (gl.EnableVertexAttribArray)(index);
                let at = std::ptr::without_provenance(offset);
                (gl.VertexAttribPointer)(index, size, gl::FLOAT, 0, 44, at);
            }
            (gl.GetIntegerv)(gl::MAX_SAMPLES, &mut most);
            for name in [surface, lacquer] {
                (gl.UseProgram)(name);
                for (unit, sampler) in [(0, c"tone"), (1, c"parts"), (2, c"reflection")] {
                    (gl.Uniform1i)((gl.GetUniformLocation)(name, sampler.as_ptr()), unit);
                }
            }
        }
        let program = |name: Name| {
            // SAFETY: a linked program and a null-terminated name.
            let at = |s: &CStr| unsafe { (gl.GetUniformLocation)(name, s.as_ptr()) };
            Program {
                name,
                eye: at(c"eye"),
                ratio: at(c"ratio"),
                low: at(c"low"),
                size: at(c"size"),
                mirror: at(c"mirror"),
                only: at(c"only"),
                lid: at(c"lid"),
                linear: at(c"linear"),
                pixels: at(c"pixels"),
                camera: at(c"camera"),
                grains: [at(c"dark"), at(c"bright"), at(c"stretch")],
                lights: at(c"lights"),
                stops: at(c"stops"),
                count: at(c"count"),
            }
        };
        Ok(Self {
            surface: program(surface),
            lacquer: program(lacquer),
            overlay,
            textures,
            loose: (array, buffer),
            loaded: Vec::new(),
            targets: None,
            detail: (2, most.clamp(1, 4)),
            gl,
        })
    }

    /// The name of the graphics card, for examples/stage.rs.
    #[allow(dead_code)]
    pub fn renderer(&self) -> String {
        self.gl.renderer()
    }

    /// Drawn pixels in each direction for one of the picture.
    pub fn set_scale(&mut self, scale: i32) {
        self.detail.0 = scale;
        self.forget_targets();
    }

    fn load(&mut self, make: Make, angle: Angle) -> Option<usize> {
        let key = (make, angle);
        if let Some(at) = self.loaded.iter().position(|(k, _)| *k == key) {
            return Some(at);
        }
        let scene = Scene::read(model(make, angle))?;
        let gl = &self.gl;
        let mut buffers = [0; 4];
        let mut arrays = [0; 2];
        // SAFETY: a current context. The data outlives the calls, which copy
        // it. The strides and offsets are those of art/cfx/pack.py.
        unsafe {
            (gl.GenBuffers)(4, buffers.as_mut_ptr());
            (gl.GenVertexArrays)(2, arrays.as_mut_ptr());
            for (k, mesh) in [&scene.baked, &scene.lacquer].into_iter().enumerate() {
                (gl.BindVertexArray)(arrays[k]);
                (gl.BindBuffer)(gl::ARRAY_BUFFER, buffers[2 * k]);
                (gl.BufferData)(
                    gl::ARRAY_BUFFER,
                    mesh.vertices.len() as isize,
                    mesh.vertices.as_ptr().cast(),
                    gl::STATIC_DRAW,
                );
                (gl.BindBuffer)(gl::ELEMENT_ARRAY_BUFFER, buffers[2 * k + 1]);
                (gl.BufferData)(
                    gl::ELEMENT_ARRAY_BUFFER,
                    size_of_val(&mesh.indices[..]) as isize,
                    mesh.indices.as_ptr().cast(),
                    gl::STATIC_DRAW,
                );
                let at = |offset| std::ptr::without_provenance::<c_void>(offset);
                let stride = [Scene::BAKED, Scene::LACQUER][k] as i32;
                (0..3).for_each(|i| (gl.EnableVertexAttribArray)(i));
                (gl.VertexAttribPointer)(0, 3, gl::UNSIGNED_SHORT, 1, stride, at(0));
                (gl.VertexAttribIPointer)(1, 1, gl::UNSIGNED_SHORT, stride, at(6));
                let kind = [gl::UNSIGNED_INT_2_10_10_10_REV, gl::SHORT][k];
                (gl.VertexAttribPointer)(2, 4, kind, 1, stride, at(8));
                if k == 1 {
                    (gl.EnableVertexAttribArray)(3);
                    let packed = gl::UNSIGNED_INT_2_10_10_10_REV;
                    (gl.VertexAttribPointer)(3, 4, packed, 1, stride, at(16));
                }
            }
        }
        let count = |mesh: &mut scene::Mesh| {
            std::mem::take(&mut mesh.indices).len() as i32 // the card has a copy
        };
        let mut scene = scene;
        let loaded = Loaded {
            baked: (arrays[0], count(&mut scene.baked)),
            lacquer: (arrays[1], count(&mut scene.lacquer)),
            scene,
            buffers,
        };
        // A few recent views stay on the card.
        if self.loaded.len() > 3 {
            let (_, old) = self.loaded.remove(0);
            // SAFETY: names of this context, no longer used afterwards.
            unsafe {
                (self.gl.DeleteBuffers)(4, old.buffers.as_ptr());
                (self.gl.DeleteVertexArrays)(2, [old.baked.0, old.lacquer.0].as_ptr());
            }
        }
        self.loaded.push((key, loaded));
        Some(self.loaded.len() - 1)
    }

    fn forget_targets(&mut self) {
        let Some(t) = self.targets.take() else {
            return;
        };
        let gl = &self.gl;
        // SAFETY: names of this context, no longer used afterwards.
        unsafe {
            (gl.DeleteFramebuffers)(4, [t.many.0, t.single.0, t.small.0, t.mirror.0].as_ptr());
            let buffers = [t.many.1[0], t.many.1[1], t.single.1, t.small.1, t.mirror.2];
            (gl.DeleteRenderbuffers)(5, buffers.as_ptr());
            (gl.DeleteTextures)(1, &t.mirror.1);
        }
    }

    fn aim(&mut self, size: (i32, i32)) -> Option<()> {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return Some(());
        }
        self.forget_targets();
        let gl = &self.gl;
        let (scale, samples) = self.detail;
        let (w, h) = (size.0 * scale, size.1 * scale);
        let (mut frames, mut buffers, mut texture) = ([0; 4], [0; 5], 0);
        // SAFETY: a current context, and out-pointers for the given counts.
        let complete = unsafe {
            (gl.GenFramebuffers)(4, frames.as_mut_ptr());
            (gl.GenRenderbuffers)(5, buffers.as_mut_ptr());
            (gl.GenTextures)(1, &mut texture);
            let store = |name, samples, format, (w, h)| {
                (gl.BindRenderbuffer)(gl::RENDERBUFFER, name);
                (gl.RenderbufferStorageMultisample)(gl::RENDERBUFFER, samples, format, w, h);
            };
            store(buffers[0], samples, gl::RGBA8, (w, h));
            store(buffers[1], samples, gl::DEPTH_COMPONENT32F, (w, h));
            store(buffers[2], 0, gl::RGBA8, (w, h));
            store(buffers[3], 0, gl::RGBA8, size);
            store(buffers[4], 0, gl::DEPTH_COMPONENT32F, size);
            (gl.ActiveTexture)(gl::TEXTURE0 + 2);
            (gl.BindTexture)(gl::TEXTURE_2D, texture);
            #[rustfmt::skip]
            (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::RGBA16F, size.0, size.1, 0, gl::RGBA, gl::FLOAT,
                std::ptr::null());
            for what in [gl::MIN_FILTER, gl::MAG_FILTER] {
                (gl.TexParameteri)(gl::TEXTURE_2D, what, gl::LINEAR);
            }
            let color = gl::COLOR_ATTACHMENT0;
            for (frame, attached) in [
                (
                    frames[0],
                    &[(color, buffers[0]), (gl::DEPTH_ATTACHMENT, buffers[1])][..],
                ),
                (frames[1], &[(color, buffers[2])]),
                (frames[2], &[(color, buffers[3])]),
                (frames[3], &[(gl::DEPTH_ATTACHMENT, buffers[4])]),
            ] {
                (gl.BindFramebuffer)(gl::FRAMEBUFFER, frame);
                for &(place, name) in attached {
                    (gl.FramebufferRenderbuffer)(gl::FRAMEBUFFER, place, gl::RENDERBUFFER, name);
                }
            }
            (gl.FramebufferTexture2D)(gl::FRAMEBUFFER, color, gl::TEXTURE_2D, texture, 0);
            frames.iter().all(|&frame| {
                (gl.BindFramebuffer)(gl::FRAMEBUFFER, frame);
                (gl.CheckFramebufferStatus)(gl::FRAMEBUFFER) == gl::FRAMEBUFFER_COMPLETE
            })
        };
        self.targets = Some(Targets {
            size,
            many: (frames[0], [buffers[0], buffers[1]]),
            single: (frames[1], buffers[2]),
            small: (frames[2], buffers[3]),
            mirror: (frames[3], texture, buffers[4]),
        });
        complete.then_some(())
    }

    /// The soft shadows under the feet, then the light around the strings.
    fn overlays(scene: &Scene, pose: &Pose, camera_side: bool) -> (Vec<[f32; 11]>, usize) {
        let mut out = Vec::new();
        let corners = [
            (-1., -1.),
            (1., -1.),
            (1., 1.),
            (-1., -1.),
            (1., 1.),
            (-1., 1.),
        ];
        let clip = |p: V3, (dx, dy): (f32, f32), nearer: f32| {
            let row = |k: usize| {
                let m = &scene.eye[4 * k..];
                m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3]
            };
            let w = row(2);
            let (x, y) = (row(0) / w + dx, row(1) / w + dy);
            let (near, far) = (0.5, 16.);
            let z = w - nearer;
            let depth = (z * (far + near) - 2. * far * near) / (far - near) * w / z;
            let size = 4160.;
            [
                (2. * x / size - 1.) * w,
                (1. - 2. * y / (size * scene.ratio)) * w,
                depth,
                w,
            ]
        };
        if scene.axles.is_empty() {
            let mut shade = |x: f32, y: f32, w: f32, d: f32, density: f32, z: f32| {
                for (a, b) in corners {
                    let p = clip([x + a * w, y + b * d, z], (0., 0.), 0.);
                    out.push([p[0], p[1], p[2], p[3], 0., 0., 0., density, a, b, 0.]);
                }
            };
            shade(-0.06, 1.25, 1.26, 1.71, 0.5, -0.002);
            for &[x, y] in &scene.legs {
                shade(x, y, 0.246, 0.214, 0.62, -0.001);
                shade(x, y, 0.079, 0.058, 0.91, -0.0002);
            }
        }
        let shades = out.len();
        for wire in scene.wires.iter().filter(|w| pose.held[w.key]) {
            let at = |p: V3| {
                let (u, v) = scene.project(p);
                (u * 4160., v * 4160. * scene.ratio)
            };
            let ((ax, ay), (bx, by)) = (at(wire.ends[0]), at(wire.ends[1]));
            let long = (bx - ax).hypot(by - ay);
            if long < 1. {
                continue;
            }
            let wide = if camera_side { 9. } else { 13. } + 9000. * wire.radius;
            let (nx, ny) = ((ay - by) / long * wide, (bx - ax) / long * wide);
            for (a, b) in corners {
                let end = wire.ends[usize::from(b > 0.)];
                let p = clip(end, (a * nx, a * ny), 0.012);
                out.push([p[0], p[1], p[2], p[3], 0.72, 0.36, 0.06, 0.45, a, b, 1.]);
            }
        }
        (out, shades)
    }

    /// Draw one piano on a transparent ground. Returns premultiplied
    /// 0xAARRGGBB pixels, the top row first.
    pub fn draw(
        &mut self,
        make: Make,
        angle: Angle,
        opening: Opening,
        pose: &Pose,
        (width, height): (usize, usize),
    ) -> Option<Vec<u32>> {
        let size = (width as i32, height as i32);
        if size.0 < 1 || size.1 < 1 {
            return None;
        }
        self.aim(size)?;
        let at = self.load(make, angle)?;
        let (gl, targets) = (&self.gl, self.targets.as_ref()?);
        let Loaded {
            scene,
            baked,
            lacquer,
            ..
        } = &self.loaded[at].1;
        let pose = &pose.from(scene.low);
        let table = parts(scene, opening, pose);
        let (overlays, shades) = Self::overlays(scene, pose, angle == Angle::Side);
        let scale = self.detail.0;
        let (w, h) = (size.0 * scale, size.1 * scale);
        let shut = usize::from(opening.lid < 0.5 && scene.lights.len() > 1);
        let lights = &scene.lights[shut];
        let count = lights.len().min(LIGHTS);
        let flat: Vec<[f32; 4]> = lights[..count]
            .iter()
            .flat_map(|l| {
                [
                    [l.at[0], l.at[1], l.at[2], f32::from(u8::from(l.two_sided))],
                    [l.u[0], l.u[1], l.u[2], 0.],
                    [l.v[0], l.v[1], l.v[2], 0.],
                    [l.tint[0], l.tint[1], l.tint[2], 0.],
                ]
            })
            .collect();
        let stops: Vec<f32> = lights[..count]
            .iter()
            .flat_map(|l| l.stops)
            .flatten()
            .collect();
        let grain = |f: fn(&scene::Grain) -> V3| scene.grains.iter().map(f).collect::<Vec<_>>();
        let grains = [grain(|g| g.dark), grain(|g| g.bright), grain(|g| g.stretch)];
        let [low, high] = scene.bounds;
        let span = [high[0] - low[0], high[1] - low[1], high[2] - low[2]];
        // The plane of the lid, its hinge line and its other two edges.
        let (s, c) = opening.lid.to_radians().sin_cos();
        let end = scene.lid_end[opening.lid.round().clamp(0., 32.) as usize];
        let plane = [-s, 0., c, c * end[2] - s * end[0] + 0.006];
        let [x, y, z] = scene.pivot;
        let (across, along) = (-2. * x, high[1]);
        let lid = [
            [x, y, z, 0.],
            [across * c, 0., across * s, 0.],
            [0., along, 0., 0.],
        ];
        const DIRECT: [f32; 4] = [0.; 4];
        let mut pixels = vec![0_u32; width * height];
        // SAFETY: a current context and names it made. Every pointer covers
        // the count passed with it, and the buffer holds all pixels.
        unsafe {
            (gl.ActiveTexture)(gl::TEXTURE0);
            (gl.BindTexture)(gl::TEXTURE_3D, self.textures[0]);
            (gl.ActiveTexture)(gl::TEXTURE0 + 1);
            (gl.BindTexture)(gl::TEXTURE_2D, self.textures[1]);
            #[rustfmt::skip]
            (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::RGBA32F, 4, PARTS as i32, 0, gl::RGBA, gl::FLOAT,
                table.as_ptr().cast());
            (gl.ActiveTexture)(gl::TEXTURE0 + 2);
            let surface = |p: &Program, mesh: &(Name, i32), mirror: [f32; 4], only: i32| {
                (gl.UseProgram)(p.name);
                (gl.Uniform4fv)(p.eye, 3, scene.eye.as_ptr());
                (gl.Uniform1fv)(p.ratio, 1, &scene.ratio);
                (gl.Uniform3fv)(p.low, 1, low.as_ptr());
                (gl.Uniform3fv)(p.size, 1, span.as_ptr());
                (gl.Uniform3fv)(p.camera, 1, scene.at.as_ptr());
                (gl.Uniform4fv)(p.mirror, 1, mirror.as_ptr());
                (gl.Uniform1i)(p.only, only);
                (gl.Uniform1i)(p.linear, i32::from(mirror != DIRECT));
                (gl.Uniform4fv)(p.lid, 3, lid.as_ptr().cast());
                (gl.Uniform2fv)(p.pixels, 1, [w as f32, h as f32].as_ptr());
                for (&at, values) in p.grains.iter().zip(&grains) {
                    (gl.Uniform3fv)(at, values.len().min(8) as i32, values.as_ptr().cast());
                }
                if p.count >= 0 {
                    (gl.Uniform4fv)(p.lights, flat.len() as i32, flat.as_ptr().cast());
                    (gl.Uniform4fv)(p.stops, stops.len() as i32 / 4, stops.as_ptr());
                    (gl.Uniform1i)(p.count, count as i32);
                }
                (gl.BindVertexArray)(mesh.0);
                (gl.DrawElements)(gl::TRIANGLES, mesh.1, gl::UNSIGNED_INT, std::ptr::null());
            };
            (gl.Enable)(gl::DEPTH_TEST);
            (gl.Enable)(gl::MULTISAMPLE);
            (gl.Disable)(gl::BLEND);
            (gl.DepthMask)(1);
            (gl.ClearColor)(0., 0., 0., 0.);
            (gl.BindTexture)(gl::TEXTURE_2D, 0);
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, targets.mirror.0);
            (gl.Viewport)(0, 0, size.0, size.1);
            (gl.Clear)(gl::COLOR_BIT | gl::DEPTH_BIT);
            if angle != Angle::Action {
                (gl.Enable)(gl::CLIP_DISTANCE0);
                // The strings in the lid, then the keyboard in the fallboard.
                if angle == Angle::Side && opening.lid > 3. {
                    surface(&self.surface, baked, plane, 0);
                    (gl.Clear)(gl::DEPTH_BIT);
                }
                surface(&self.surface, baked, [0., 1., 0., 0.1768], KEY as i32);
                (gl.Disable)(gl::CLIP_DISTANCE0);
            }
            (gl.BindTexture)(gl::TEXTURE_2D, targets.mirror.1);
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, targets.many.0);
            (gl.Viewport)(0, 0, w, h);
            (gl.Clear)(gl::COLOR_BIT | gl::DEPTH_BIT);
            (gl.BindBuffer)(gl::ARRAY_BUFFER, self.loose.1);
            #[rustfmt::skip]
            (gl.BufferData)(gl::ARRAY_BUFFER, size_of_val(&overlays[..]) as isize,
                overlays.as_ptr().cast(), gl::STREAM_DRAW);
            (gl.BlendFunc)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            let overlay = |first: usize, count: usize| {
                (gl.Enable)(gl::BLEND);
                (gl.DepthMask)(0);
                (gl.UseProgram)(self.overlay);
                (gl.BindVertexArray)(self.loose.0);
                (gl.DrawArrays)(gl::TRIANGLES, first as i32, count as i32);
                (gl.DepthMask)(1);
                (gl.Disable)(gl::BLEND);
            };
            overlay(0, shades);
            surface(&self.surface, baked, DIRECT, 0);
            surface(&self.lacquer, lacquer, DIRECT, 0);
            overlay(shades, overlays.len() - shades);
            // Average the samples, then the pixels, and turn it over.
            (gl.BindFramebuffer)(gl::READ_FRAMEBUFFER, targets.many.0);
            (gl.BindFramebuffer)(gl::DRAW_FRAMEBUFFER, targets.single.0);
            (gl.BlitFramebuffer)(0, 0, w, h, 0, 0, w, h, gl::COLOR_BIT, gl::NEAREST as u32);
            (gl.BindFramebuffer)(gl::READ_FRAMEBUFFER, targets.single.0);
            (gl.BindFramebuffer)(gl::DRAW_FRAMEBUFFER, targets.small.0);
            #[rustfmt::skip]
            (gl.BlitFramebuffer)(0, 0, w, h, 0, size.1, size.0, 0, gl::COLOR_BIT, gl::LINEAR as u32);
            (gl.BindFramebuffer)(gl::READ_FRAMEBUFFER, targets.small.0);
            #[rustfmt::skip]
            (gl.ReadPixels)(0, 0, size.0, size.1, gl::BGRA, gl::UNSIGNED_INT_8_8_8_8_REV,
                pixels.as_mut_ptr().cast());
        }
        Some(pixels)
    }
}
