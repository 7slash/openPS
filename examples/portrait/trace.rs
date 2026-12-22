//! A small offline triangle renderer for the three native views of the grand.
//! No rendering threads or scene data are needed by the audio application.
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        V(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl Mul for V {
    type Output = V;
    fn mul(self, b: V) -> V {
        V(self.0 * b.0, self.1 * b.1, self.2 * b.2)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        self * (-1.)
    }
}
pub const Z: V = V(0., 0., 1.);
pub const X: V = V(1., 0., 0.);
pub const Y: V = V(0., 1., 0.);
pub const WHITE: V = V(1., 1., 1.);
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: V) -> V {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn unit(self) -> V {
        self * (1. / self.dot(self).sqrt().max(1e-12))
    }
    fn min(self, b: V) -> V {
        V(self.0.min(b.0), self.1.min(b.1), self.2.min(b.2))
    }
    fn max(self, b: V) -> V {
        V(self.0.max(b.0), self.1.max(b.1), self.2.max(b.2))
    }
    fn at(self, i: usize) -> f32 {
        [self.0, self.1, self.2][i]
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Finish {
    Lid,
    Lacquer,
    Satin,
    Black,
    Chrome,
    Gold,
    Brass,
    Iron,
    Spruce,
    Maple,
    Felt,
    Copper,
    Steel,
    Ivory,
    Sharp,
}
#[derive(Clone, Copy)]
pub struct Tri {
    a: V,
    ab: V,
    ac: V,
    normal: [V; 3],
    pub mat: Finish,
}
impl Tri {
    pub fn new([a, b, c]: [V; 3], mat: Finish) -> Self {
        let n = (b - a).cross(c - a).unit();
        Self {
            a,
            ab: b - a,
            ac: c - a,
            normal: [n; 3],
            mat,
        }
    }
    pub fn smooth(mut self, n: [V; 3]) -> Self {
        self.normal = n;
        self
    }
    fn center(&self) -> V {
        self.a + (self.ab + self.ac) * (1. / 3.)
    }
}
#[derive(Clone, Copy, Default)]
struct Node {
    lo: V,
    hi: V,
    first: usize,
    count: usize,
    axis: usize,
}
pub struct Scene {
    faces: Vec<Tri>,
    tree: Vec<Node>,
}
#[derive(Clone, Copy)]
pub struct Ray {
    pub o: V,
    pub d: V,
}
struct Hit {
    t: f32,
    face: usize,
    u: f32,
    v: f32,
}
impl Scene {
    pub fn new(faces: Vec<Tri>) -> Self {
        let n = faces.len();
        let mut s = Self {
            faces,
            tree: vec![Node::default()],
        };
        s.split(0, 0, n);
        s
    }
    fn split(&mut self, idx: usize, a: usize, b: usize) {
        let mut lo = WHITE * 1e5;
        let mut hi = -lo;
        let mut t = lo;
        let mut u = hi;
        for f in &self.faces[a..b] {
            for p in [f.a, f.a + f.ab, f.a + f.ac] {
                lo = lo.min(p);
                hi = hi.max(p)
            }
            t = t.min(f.center());
            u = u.max(f.center());
        }
        let extent = u - t;
        let axis = if extent.0 > extent.1 && extent.0 > extent.2 {
            0
        } else if extent.1 > extent.2 {
            1
        } else {
            2
        };
        let mut node = Node {
            lo: lo - WHITE * 0.001,
            hi: hi + WHITE * 0.001,
            first: a,
            count: b - a,
            axis,
        };
        if b - a > 5 {
            let m = (a + b) / 2;
            self.faces[a..b].select_nth_unstable_by(m - a, |x, y| {
                x.center().at(axis).total_cmp(&y.center().at(axis))
            });
            let j = self.tree.len();
            node.first = j;
            node.count = 0;
            self.tree.extend([Node::default(); 2]);
            self.split(j, a, m);
            self.split(j + 1, m, b);
        }
        self.tree[idx] = node;
    }
    fn hit(&self, ray: Ray, far: f32, shadow: bool) -> Option<Hit> {
        let Ray { o, d } = ray;
        let inv = V(1. / d.0, 1. / d.1, 1. / d.2);
        let mut best = Hit {
            t: far,
            face: 0,
            u: 0.,
            v: 0.,
        };
        let mut stack = [0usize; 48];
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let node = &self.tree[stack[n]];
            let a = (node.lo - o) * inv;
            let b = (node.hi - o) * inv;
            let l = a.min(b);
            let h = a.max(b);
            if l.0.max(l.1).max(l.2).max(0.) > h.0.min(h.1).min(h.2).min(best.t) {
                continue;
            }
            if node.count == 0 {
                let rev = usize::from(d.at(node.axis) < 0.);
                stack[n] = node.first + 1 - rev;
                stack[n + 1] = node.first + rev;
                n += 2;
                continue;
            }
            for (i, f) in self
                .faces
                .iter()
                .enumerate()
                .skip(node.first)
                .take(node.count)
            {
                let p = d.cross(f.ac);
                let det = f.ab.dot(p);
                if det.abs() < 1e-8 {
                    continue;
                }
                let off = o - f.a;
                let u = off.dot(p) / det;
                if !(0.0..=1.).contains(&u) {
                    continue;
                }
                let q = off.cross(f.ab);
                let v = d.dot(q) / det;
                if v < 0. || u + v > 1. {
                    continue;
                }
                let t = f.ac.dot(q) / det;
                if t > 0.001 && t < best.t {
                    best = Hit { t, face: i, u, v };
                    if shadow {
                        return Some(best);
                    }
                }
            }
        }
        (best.t < far).then_some(best)
    }
    pub fn visible(&self, p: V, eye: V) -> bool {
        let delta = eye - p;
        self.hit(
            Ray {
                o: p,
                d: delta.unit(),
            },
            delta.dot(delta).sqrt(),
            true,
        )
        .is_none()
    }
    pub fn sample(&self, ray: Ray, seed: &mut u32) -> (V, f32) {
        if let Some(h) = self.hit(ray, 1e4, false) {
            return (self.surface(ray, h, Some(seed)), 1.);
        }
        let p = ray.o - ray.d * (ray.o.2 / ray.d.2);
        let mut a = 0.;
        for (x, y, w, h, alpha) in [
            (-5., 88., 100., 162., 0.43),
            (20., 36., 90., 43., 0.34),
            (-26., 190., 48., 101., 0.29),
        ] {
            a += alpha * (-((p.0 - x) / w).powi(2) - ((p.1 - y) / h).powi(2)).exp();
        }
        for (x, y) in [(-69., 15.), (69., 15.), (-35., 249.), (0., 17.)] {
            let q = (p.0 - x).powi(2) + (p.1 - y).powi(2);
            a += 0.6 * (-q / 129.).exp() + 0.34 * (-q / 25.).exp();
        }
        (V(0.002, 0.002, 0.002), a.min(0.91))
    }
    fn surface(&self, ray: Ray, hit: Hit, seed: Option<&mut u32>) -> V {
        let f = &self.faces[hit.face];
        let [a, b, c] = f.normal;
        let p = ray.o + ray.d * hit.t;
        let mut n = (a + (b - a) * hit.u + (c - a) * hit.v).unit();
        if n.dot(ray.d) > 0. {
            n = -n
        }
        let r = ray.d - n * (2. * ray.d.dot(n));
        let start = p + n * 0.009;
        use Finish::*;
        let (base, metal, spec, rough) = match f.mat {
            Lid => (V(0.003, 0.003, 0.004), WHITE, 0.09, 0.024),
            Lacquer => (V(0.0014, 0.0015, 0.002), WHITE, 0.078, 0.003),
            Satin => (V(0.009, 0.011, 0.014), WHITE, 0.068, 0.125),
            Black => (V(0.009, 0.009, 0.011), WHITE, 0.027, 0.15),
            Gold => (V(0.22, 0.099, 0.022), V(1., 0.62, 0.21), 0.87, 0.03),
            Brass => (V(0.14, 0.081, 0.031), V(1., 0.72, 0.33), 0.74, 0.064),
            Chrome => (V(0.045, 0.05, 0.058), WHITE, 0.72, 0.015),
            Iron => (V(0.49, 0.243, 0.065), V(1., 0.65, 0.29), 0.28, 0.23),
            Spruce => {
                let wood = (p.0 * 4.1 + p.1 * 1.36 + (p.1 * 0.072).sin()).sin();
                (
                    V(0.58, 0.31, 0.105) * (1. + 0.073 * wood),
                    WHITE,
                    0.07,
                    0.25,
                )
            }
            Maple => (V(0.234, 0.075, 0.024), WHITE, 0.10, 0.10),
            Felt => (V(0.43, 0.01, 0.009), WHITE, 0.004, 0.34),
            Copper => (V(0.39, 0.142, 0.039), V(1., 0.54, 0.22), 0.52, 0.17),
            Steel => (V(0.18, 0.163, 0.13), V(1., 0.91, 0.72), 0.59, 0.12),
            Ivory => (V(0.94, 0.91, 0.83), WHITE, 0.07, 0.09),
            Sharp => (V(0.011, 0.012, 0.014), WHITE, 0.066, 0.025),
        };
        let mut light = (n.dot(V(0.36, -0.58, 0.73))).max(0.) * 0.88;
        let mut ambient = 0.29 + 0.19 * n.2;
        let mut gloss = match f.mat {
            Lid => V(0.15, 0.14, 0.14) * (0.14 + (p.1 / 275.).powi(4)),
            Lacquer | Satin => lacquer(r, p, n),
            _ => studio(r, p, rough),
        };
        if let Some(rng) = seed {
            let v = V(
                0.55 + rnd(rng) * 0.93,
                -0.46 + rnd(rng) * 0.98,
                1. + rnd(rng) * 0.51,
            )
            .unit();
            if n.dot(v) > 0. && self.hit(Ray { o: start, d: v }, 600., true).is_some() {
                light *= 0.09
            }
            let ao = (n + disk(rng)).unit();
            if self.hit(Ray { o: start, d: ao }, 40., true).is_some() {
                ambient *= 0.24
            }
            if spec > 0.04 {
                let d = (r + disk(rng) * rough).unit();
                let bounce = Ray { o: start, d };
                if let Some(h) = self.hit(bounce, 520., false) {
                    gloss = self.surface(bounce, h, None)
                        * match f.mat {
                            Lacquer => 0.95,
                            Lid => 0.19,
                            _ => 0.57,
                        }
                }
            }
        }
        let fresnel = (1. + n.dot(ray.d)).clamp(0., 1.).powi(5);
        let shininess = spec + (1. - spec) * fresnel * if f.mat == Lid { 0.18 } else { 0.65 };
        base * (ambient + light) + gloss * metal * shininess
    }
}
fn rnd(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as f32 * (2. / 4294967296.) - 1.
}
fn disk(s: &mut u32) -> V {
    loop {
        let p = V(rnd(s), rnd(s), rnd(s));
        let d = p.dot(p);
        if d < 1. && d > 0.001 {
            return p * (1. / d.sqrt());
        }
    }
}
fn studio(r: V, p: V, rough: f32) -> V {
    // Studio strip lights in the reflection of the lacquer and brass.
    let v = (r + p * 0.0016).unit();
    let soft = 0.005 + rough * 0.22;
    let band = |x: f32, a: f32, b: f32| {
        ((x - a) / soft + 0.5).clamp(0., 1.) * ((b - x) / soft + 0.5).clamp(0., 1.)
    };
    let mut color = V(0.040, 0.047, 0.061) * (1.12 + v.2);
    if v.2 < -0.21 {
        color = V(0.029, 0.032, 0.037)
    }
    let high = band(v.2, -0.56, 0.72);
    if v.0 > 0. {
        color = color
            + V(0.86, 0.92, 1.)
                * (high
                    * (band(v.1, -0.83, -0.62) * 1.7
                        + band(v.1, -0.60, -0.58) * 3.7
                        + band(v.1, 0.09, 0.30) * 0.74
                        + band(v.1, 0.47, 0.63) * 2.2));
    } else {
        color = color
            + V(1., 0.923, 0.80)
                * (high
                    * (band(v.1, -0.93, -0.88) * 3.2
                        + band(v.1, 0.14, 0.51) * 1.26
                        + band(v.1, 0.60, 0.64) * 2.4));
    }
    color =
        color + V(0.83, 0.91, 1.) * (band(v.2, 0.60, 0.83) * 2.65 + band(v.2, 0.89, 0.94) * 4.5);
    color
}

fn lacquer(r: V, p: V, n: V) -> V {
    let v = (r + p * 0.0024).unit();
    let g = |x: f32| (-x * x).exp();
    // Long white flags around a dark photographic sweep.
    let theta = v.1.atan2(v.0);
    let sweep = theta + v.2 * 0.18;
    let mut light = 0.009 + 0.024 * g((v.2 + 0.3) * 8.);
    let stripe = |center: f32, width: f32| g((sweep - center) / width);
    light += 0.32 * stripe(0.788, 0.072) + 1.36 * stripe(0.725, 0.009);
    light += 0.8 * stripe(1.29, 0.063) + 0.31 * stripe(1.81, 0.34) + 2.32 * stripe(1.74, 0.028);
    light += 0.43 * stripe(2.41, 0.11) + 1.72 * stripe(2.14, 0.016);
    light += 0.125 * stripe(-2.23, 0.145) + 0.6 * stripe(-2.03, 0.02) + 0.38 * stripe(-2.84, 0.245);
    light *= 0.32 + 0.68 * g((v.2 + 0.13) * 3.4);
    if n.2.abs() > 0.9 {
        let band = v.0 - v.1 * 0.63;
        light = 0.035
            + 0.11 * g((band + 0.91) * 5.)
            + 0.78 * g((band + 1.04) * 27.)
            + 1.2 * g((band + 1.086) * 120.)
            + 0.15 * g((band + 0.45) * 5.);
    } else if n.2.abs() > 0.4 {
        light += 1.33 * g((v.2 - 0.44) * 4.) + 0.73 * g((v.2 + 0.65) * 7.);
    }
    V(0.86, 0.936, 1.06) * light
}
