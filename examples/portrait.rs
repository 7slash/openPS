//! Generate the original concert grand artwork with the standard library.
//! Run the release example outside the app, once per view.
#![forbid(unsafe_code)]
#[path = "portrait/model.rs"]
mod model;
#[path = "portrait/shapes.rs"]
mod shapes;
#[path = "portrait/trace.rs"]
mod trace;
use std::{io::Write, path::PathBuf};
use trace::*;
struct Camera {
    eye: V,
    forward: V,
    right: V,
    up: V,
    distance: f32,
    width: f32,
}
impl Camera {
    fn new() -> Self {
        let (x, y) = 51_f32.to_radians().sin_cos();
        let (h, q) = 17_f32.to_radians().sin_cos();
        let center = V(-6., 98., 75.);
        let distance = 1010.;
        let forward = V(-x * q, y * q, -h);
        let right = V(y, x, 0.);
        Self {
            eye: center - forward * distance,
            forward,
            right,
            up: right.cross(forward),
            distance,
            width: 388.,
        }
    }
    fn ray(&self, u: f32, v: f32) -> Ray {
        let d = self.forward * self.distance + self.right * ((u - 0.5) * self.width)
            - self.up * ((v - 0.5) * self.width * 2. / 3.);
        Ray {
            o: self.eye,
            d: d.unit(),
        }
    }
    fn project(&self, p: V) -> [f32; 2] {
        let d = p - self.eye;
        let a = self.distance / (d.dot(self.forward) * self.width);
        [0.5 + a * d.dot(self.right), 0.5 - 1.5 * a * d.dot(self.up)]
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let path = PathBuf::from(args.next().expect("Output TGA"));
    let lid = args.next().unwrap().parse::<f32>().unwrap();
    let w = args
        .next()
        .unwrap_or("840".into())
        .parse::<usize>()
        .unwrap();
    let side = args.next().unwrap_or("2".into()).parse::<usize>().unwrap();
    assert!(matches!(lid, 0. | 0.5 | 1.), "Use 0, 0.5 or 1 for the lid");
    assert!((60..=6000).contains(&w) && (1..=32).contains(&side));
    let h = w * 2 / 3;
    let camera = Camera::new();
    let m = model::instrument(lid);
    let scene = Scene::new(m.faces);
    let mut pixels = vec![[0u8; 4]; w * h];
    let workers = std::thread::available_parallelism().unwrap().get().min(7);
    std::thread::scope(|scope| {
        let mut portions: Vec<_> = (0..workers).map(|_| Vec::new()).collect();
        for (y, row) in pixels.chunks_mut(w).enumerate() {
            portions[y % workers].push((y, row))
        }
        for part in portions {
            let cam = &camera;
            let world = &scene;
            scope.spawn(move || {
                for (y, row) in part {
                    let mut rng = 0x25BE1795 ^ (y as u32 * 14105);
                    for (x, pix) in row.iter_mut().enumerate() {
                        let mut sum = V::default();
                        let mut alpha = 0.;
                        for sub in 0..side * side {
                            let u =
                                (x as f32 + (0.5 + (sub % side) as f32) / side as f32) / w as f32;
                            let v =
                                (y as f32 + (0.5 + (sub / side) as f32) / side as f32) / h as f32;
                            let (c, a) = world.sample(cam.ray(u, v), &mut rng);
                            sum = sum + c * a;
                            alpha += a;
                        }
                        let fade = |a: usize, b: usize| {
                            ((a.min(b - a - 1) as f32) / (b as f32 * 0.05)).min(1.)
                        };
                        let a = (alpha / (side * side) as f32) * fade(x, w) * fade(y, h);
                        let c = sum * (1. / alpha.max(0.0001));
                        let byte = |x: f32| {
                            (255. * (1. - (-1.55 * x.max(0.)).exp()).powf(0.485)).round() as u8
                        };
                        *pix = [byte(c.2), byte(c.1), byte(c.0), (a * 255.).round() as u8];
                    }
                }
            });
        }
    });
    let mut file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    // Uncompressed true-colour TGA, BGRA, top-left origin.
    let mut header = [0u8; 18];
    header[2] = 2;
    header[12..14].copy_from_slice(&(w as u16).to_le_bytes());
    header[14..16].copy_from_slice(&(h as u16).to_le_bytes());
    header[16..].copy_from_slice(&[32, 40]);
    file.write_all(&header).unwrap();
    for px in pixels {
        file.write_all(&px).unwrap();
    }
    file.flush().unwrap();
    let mut marks =
        std::io::BufWriter::new(std::fs::File::create(path.with_extension("marks")).unwrap());
    // Each note has one projected quadrilateral and zero or more visible
    // wire segments. Save normalised coordinates, independent of pixel size.
    for note in 0..88 {
        let mut point = |p: V| write_point(camera.project(p), &mut marks);
        let (a, b) = model::key(note);
        let sharp = b.2 > 75.;
        let front = if sharp { 8.67 } else { 1.98 };
        let rear = if sharp { 18.18 } else { 8.25 };
        let x = if sharp { 0.04 } else { 0. };
        for p in [
            V(a.0 + x, front, b.2),
            V(b.0 - x, front, b.2),
            V(b.0 - x, rear, b.2),
            V(a.0 + x, rear, b.2),
        ] {
            point(p)
        }
        let (a, b) = model::wire(note);
        let mut start = None;
        let mut lines = Vec::new();
        for i in 0..=256 {
            let p = a + (b - a) * (i as f32 / 256.) + Z * 0.19;
            if i < 256 && scene.visible(p, camera.eye) {
                start.get_or_insert(p);
            } else if let Some(prev) = start.take()
                && (prev - p).dot(prev - p) > 1.0
            {
                lines.push([prev, p]);
            }
        }
        marks
            .write_all(&[u8::try_from(lines.len()).unwrap()])
            .unwrap();
        for p in lines.into_iter().flatten() {
            write_point(camera.project(p), &mut marks)
        }
    }
    marks.flush().unwrap();
}
fn write_point(uv: [f32; 2], out: &mut impl Write) {
    for coord in uv {
        assert!((0.0..=1.).contains(&coord));
        out.write_all(&((coord * 65535.).round() as u16).to_le_bytes())
            .unwrap()
    }
}
