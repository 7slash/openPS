//! Geometry in centimetres. The keyboard is at y = 0, the bass at x < 0.
use super::trace::*;
use std::f32::consts::TAU;
#[derive(Default)]
pub struct Model {
    pub faces: Vec<Tri>,
}
impl Model {
    pub fn quad(&mut self, a: V, b: V, c: V, d: V, m: Finish) {
        self.faces.push(Tri::new([a, b, c], m));
        self.faces.push(Tri::new([a, c, d], m));
    }
    pub fn connect(&mut self, lo: &[V], hi: &[V], m: Finish) {
        assert_eq!(lo.len(), hi.len());
        for i in 0..lo.len() {
            let j = (i + 1) % lo.len();
            if lo.len() > 80 && j != 0 {
                let normal = |k: usize| {
                    let t = lo[(k + 1).min(lo.len() - 1)] - lo[k.saturating_sub(1)];
                    t.cross(hi[k] - lo[k]).unit()
                };
                let a = normal(i);
                let b = normal(j);
                self.faces
                    .push(Tri::new([lo[i], lo[j], hi[j]], m).smooth([a, b, b]));
                self.faces
                    .push(Tri::new([lo[i], hi[j], hi[i]], m).smooth([a, b, a]));
            } else {
                self.quad(lo[i], lo[j], hi[j], hi[i], m);
            }
        }
    }
    pub fn cap(&mut self, points: &[V], m: Finish) {
        for side in points[1..].windows(2) {
            self.faces.push(Tri::new([points[0], side[0], side[1]], m))
        }
    }
    pub fn loft(&mut self, lo: &[V], hi: &[V], m: Finish) {
        self.connect(lo, hi, m);
        self.cap(lo, m);
        self.cap(hi, m)
    }
    pub fn block(&mut self, a: V, b: V, m: Finish) {
        self.taper(a, b, 0., m)
    }
    pub fn taper(&mut self, a: V, b: V, inset: f32, m: Finish) {
        let ring = |z, t| {
            [
                V(a.0 + t, a.1 + t, z),
                V(b.0 - t, a.1 + t, z),
                V(b.0 - t, b.1 - t, z),
                V(a.0 + t, b.1 - t, z),
            ]
        };
        self.loft(&ring(a.2, inset), &ring(b.2, 0.), m)
    }
    pub fn bar(&mut self, a: V, b: V, width: f32, height: f32, m: Finish) {
        let u = (b - a).cross(Z).unit() * width * 0.5;
        let v = Z * height * 0.5;
        let end = |p| [p + u + v, p - u + v, p - u - v, p + u - v];
        self.loft(&end(a), &end(b), m)
    }
    pub fn rod(&mut self, a: V, b: V, radius: f32, m: Finish) {
        let d = (b - a).unit();
        let u = d.cross(if d.2.abs() > 0.94 { X } else { Z }).unit();
        let v = d.cross(u);
        let mut last = u;
        let steps = if radius < 0.23 {
            5
        } else if radius < 1. {
            9
        } else {
            20
        };
        for i in 1..=steps {
            let (s, c) = (i as f32 * TAU / steps as f32).sin_cos();
            let n = u * c + v * s;
            let x = a + last * radius;
            let y = a + n * radius;
            let t = b + last * radius;
            let w = b + n * radius;
            self.faces
                .push(Tri::new([x, y, t], m).smooth([last, n, last]));
            self.faces.push(Tri::new([t, w, y], m).smooth([last, n, n]));
            self.faces.push(Tri::new([a, y, x], m));
            self.faces.push(Tri::new([b, t, w], m));
            last = n;
        }
    }
    pub fn pipe(&mut self, path: &[V], radius: f32, m: Finish) {
        for pair in path.windows(2) {
            self.rod(pair[0], pair[1], radius, m)
        }
    }
}
pub fn edge(front: f32) -> Vec<V> {
    let mut pts = vec![V(-80., front, 0.), V(-80., 224., 0.)];
    for (b, c, d) in [
        (V(-80., 257., 0.), V(-66., 275., 0.), V(-31., 275., 0.)),
        (V(9., 275., 0.), V(18., 250., 0.), V(23., 220., 0.)),
        (V(33., 155., 0.), V(40., 141., 0.), V(67., 110., 0.)),
        (V(78., 97., 0.), V(80., 86., 0.), V(80., 67., 0.)),
    ] {
        let a = *pts.last().unwrap();
        for i in 1..=24 {
            let t = i as f32 / 24.;
            let u = 1. - t;
            pts.push(
                a * (u * u * u) + b * (3. * t * u * u) + c * (3. * t * t * u) + d * (t * t * t),
            )
        }
    }
    pts.push(V(80., front, 0.));
    pts
}
pub fn inset(outline: &[V], width: f32, z: f32) -> Vec<V> {
    let mut result = Vec::new();
    for (i, &p) in outline.iter().enumerate() {
        let dir = outline[(i + 1).min(outline.len() - 1)] - outline[i.saturating_sub(1)];
        result.push(p + dir.cross(Z).unit() * width + Z * z)
    }
    result
}
