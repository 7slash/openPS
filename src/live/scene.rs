//! The packed surfaces of one piano from one camera. See art/cfx/pack.py.
#![forbid(unsafe_code)]

pub type V3 = [f32; 3];

/// A reflected studio light: its middle, two half axes and its brightness
/// along the first of them.
pub struct Light {
    pub at: V3,
    pub u: V3,
    pub v: V3,
    pub two_sided: bool,
    pub tint: V3,
    pub stops: [[f32; 2]; 8],
}

/// Dark and light relative to the mean, and the frequency per metre.
pub struct Grain {
    pub dark: V3,
    pub bright: V3,
    pub stretch: V3,
}

/// A straight piece of the strings of one key.
pub struct Wire {
    pub key: usize,
    pub ends: [V3; 2],
    pub radius: f32,
}

pub struct Mesh<'a> {
    pub vertices: &'a [u8],
    pub indices: Vec<u32>,
}

pub struct Scene<'a> {
    /// From metres to a picture of 4160 pixels, with the depth last.
    pub eye: [f32; 12],
    /// Height per width.
    pub ratio: f32,
    pub at: V3,
    pub pivot: V3,
    /// The lower and the upper end of the lid stay.
    pub stay: [V3; 2],
    /// Where the lid takes the stay, for each degree.
    pub lid_end: Vec<V3>,
    /// With the lid open. In the front view also with the lid shut.
    pub lights: Vec<Vec<Light>>,
    pub grains: Vec<Grain>,
    pub legs: Vec<[f32; 2]>,
    /// The lowest key and the middle of each key.
    pub low: u8,
    pub keys: Vec<f32>,
    pub axles: Vec<V3>,
    pub wires: Vec<Wire>,
    pub bounds: [V3; 2],
    /// Its light is stored in the vertices.
    pub baked: Mesh<'a>,
    /// Lacquer, which reflects the studio.
    pub lacquer: Mesh<'a>,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (now, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(now)
    }
    fn count(&mut self) -> Option<usize> {
        let bytes = self.take(4)?.try_into().ok()?;
        usize::try_from(u32::from_le_bytes(bytes)).ok()
    }
    fn number(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn numbers<const N: usize>(&mut self) -> Option<[f32; N]> {
        let mut out = [0.; N];
        for x in &mut out {
            *x = self.number()?;
        }
        Some(out)
    }
    fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        (0..self.count()?).map(|_| item(self)).collect()
    }
    fn mesh(&mut self, stride: usize) -> Option<Mesh<'a>> {
        let (points, count, size) = (self.count()?, self.count()?, self.count()?);
        let vertices = self.take(points.checked_mul(stride)?)?;
        let mut code = self.take(size)?.iter();
        let mut indices = Vec::with_capacity(count.min(size));
        let mut last = 0_u32;
        for _ in 0..count {
            let (mut value, mut shift) = (0_u32, 0);
            loop {
                let &byte = code.next()?;
                value |= u32::from(byte & 127).checked_shl(shift)?;
                shift += 7;
                if byte < 128 {
                    break;
                }
            }
            // Even numbers go up, odd ones down.
            let step = (value >> 1) ^ (value & 1).wrapping_neg();
            last = last.wrapping_add(step);
            if last as usize >= points {
                return None;
            }
            indices.push(last);
        }
        code.next().is_none().then_some(Mesh { vertices, indices })
    }
}

impl<'a> Scene<'a> {
    pub const BAKED: usize = 12;
    pub const LACQUER: usize = 20;

    pub fn read(data: &'a [u8]) -> Option<Self> {
        let (scene, rest) = Self::start(data)?;
        let r = &mut Reader(rest);
        let (baked, lacquer) = (r.mesh(Self::BAKED)?, r.mesh(Self::LACQUER)?);
        r.0.is_empty().then_some(Self {
            baked,
            lacquer,
            ..scene
        })
    }

    /// Everything but the surfaces, which take longer to read.
    pub fn outline(data: &'a [u8]) -> Option<Self> {
        Some(Self::start(data)?.0)
    }

    fn start(data: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let nothing = || Mesh {
            vertices: &[],
            indices: Vec::new(),
        };
        let r = &mut Reader(data.strip_prefix(b"OPG1")?);
        let scene = Self {
            eye: r.numbers()?,
            ratio: r.number()?,
            at: r.numbers()?,
            pivot: r.numbers()?,
            stay: [r.numbers()?, r.numbers()?],
            lid_end: (0..33).map(|_| r.numbers()).collect::<Option<_>>()?,
            lights: r.list(|r| {
                r.list(|r| {
                    let (at, u, v) = (r.numbers()?, r.numbers()?, r.numbers()?);
                    let (two, tint) = (r.number()?, r.numbers()?);
                    let (place, level) = (r.numbers::<8>()?, r.numbers::<8>()?);
                    Some(Light {
                        at,
                        u,
                        v,
                        two_sided: two > 0.,
                        tint,
                        stops: std::array::from_fn(|i| [place[i], level[i]]),
                    })
                })
            })?,
            grains: r.list(|r| {
                Some(Grain {
                    dark: r.numbers()?,
                    bright: r.numbers()?,
                    stretch: r.numbers()?,
                })
            })?,
            legs: r.list(|r| r.numbers())?,
            low: u8::try_from(r.count()?).ok()?,
            keys: r.list(|r| r.number())?,
            axles: r.list(|r| r.numbers())?,
            wires: r.list(|r| {
                Some(Wire {
                    key: r.count()?,
                    ends: [r.numbers()?, r.numbers()?],
                    radius: r.number()?,
                })
            })?,
            bounds: [r.numbers()?, r.numbers()?],
            baked: nothing(),
            lacquer: nothing(),
        };
        (!scene.lights.is_empty()).then_some((scene, r.0))
    }

    /// Where a point appears, as fractions of the width and the height.
    pub fn project(&self, [x, y, z]: V3) -> (f32, f32) {
        let row = |k: usize| {
            let m = &self.eye[4 * k..];
            m[0] * x + m[1] * y + m[2] * z + m[3]
        };
        let w = row(2) * 4160.;
        (row(0) / w, row(1) / (w * self.ratio))
    }

    /// The point of a level plane that appears at the given fractions.
    pub fn on_level(&self, (u, v): (f32, f32), z: f32) -> Option<[f32; 2]> {
        let (px, py) = (u * 4160., v * 4160. * self.ratio);
        let m = |r: usize, c: usize| self.eye[4 * r + c];
        // (row0 - px row2)(x, y, z, 1) = 0, and the same for the height.
        let line = |r: usize, p: f32| {
            let k = |c| m(r, c) - p * m(2, c);
            (k(0), k(1), -k(2) * z - k(3))
        };
        let ((a, b, e), (c, d, f)) = (line(0, px), line(1, py));
        let det = a * d - b * c;
        let (x, y) = ((e * d - b * f) / det, (a * f - e * c) / det);
        let depth = m(2, 0) * x + m(2, 1) * y + m(2, 2) * z + m(2, 3);
        (det != 0. && depth > 0.).then_some([x, y])
    }
}
