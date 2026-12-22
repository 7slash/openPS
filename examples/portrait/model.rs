use super::{shapes::*, trace::*};
use Finish::*;
pub fn instrument(lid: f32) -> Model {
    let mut m = Model::default();
    base(&mut m);
    case(&mut m);
    harp(&mut m);
    keyboard(&mut m);
    roof(&mut m, lid);
    m
}
fn base(m: &mut Model) {
    for (x, y) in [(-69., 15.), (69., 15.), (-35., 249.)] {
        let c = V(x, y, 0.);
        let square = |z, w| {
            [
                V(x - w, y - w, z),
                V(x + w, y - w, z),
                V(x + w, y + w, z),
                V(x - w, y + w, z),
            ]
        };
        for (a, r, b, s, mat) in [
            (11., 4., 13., 4.4, Brass),
            (13., 4.4, 15., 4.4, Lacquer),
            (15., 4.1, 48., 6.6, Lacquer),
            (48., 6.6, 49., 7.2, Lacquer),
            (49., 7.2, 54., 7.2, Lacquer),
            (54., 7.2, 56., 8.7, Lacquer),
            (56., 8.7, 61., 8.7, Lacquer),
        ] {
            m.loft(&square(a, r), &square(b, s), mat);
        }
        for dx in [-1., 1.] {
            for dy in [-1., 1.] {
                let line = V(dx, dy, 0.);
                m.rod(
                    c + line * 4.04 + Z * 15.,
                    c + line * 6.58 + Z * 48.,
                    0.22,
                    Lacquer,
                );
            }
        }
        m.rod(c + Z * 6., c + Z * 11.5, 3.7, Gold);
        m.rod(c + Z * 8., c + Z * 9.8, 4.3, Brass);
        for s in [-1., 1.] {
            let axle = c + Z * 3.65 + Y * 0.45;
            m.rod(axle + X * s, axle + X * (s * 3.8), 3.65, Brass);
            m.rod(axle + X * (s * 3.8), axle + X * (s * 3.99), 2.68, Gold);
            m.rod(axle + X * (s * 4.), axle + X * (s * 4.12), 1.37, Black);
            m.rod(axle + X * (s * 4.1), axle + X * (s * 4.4), 0.74, Brass);
        }
    }
    // Lyre, rods and three gently rising brass pedals.
    m.block(V(-15., 25., 54.), V(15., 38., 61.), Lacquer);
    m.block(V(-14., 19., 6.4), V(14., 32., 14.), Lacquer);
    m.block(V(-14.6, 18.6, 13.), V(14.6, 32.6, 14.45), Satin);
    for s in [-1., 1.] {
        m.block(
            V(10. * s - 2.1, 22., 14.),
            V(10. * s + 2.1, 29., 55.),
            Lacquer,
        );
        m.rod(V(10. * s, 29., 12.), V(25. * s, 87., 60.), 1.08, Black);
    }
    for x in [-6., 0., 6.] {
        m.rod(V(x, 26., 12.), V(x, 29., 55.), 0.53, Brass);
        m.rod(V(x, 24., 9.), V(x, 12., 6.9), 1., Gold);
        let center = V(x, 10.7, 6.95);
        let rim: Vec<_> = (0..24)
            .map(|i| {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 24.).sin_cos();
                center + V(1.83 * c, 4.3 * s, 0.45 * s)
            })
            .collect();
        m.loft(
            &rim,
            &rim.iter().map(|p| *p + Z * 1.25).collect::<Vec<_>>(),
            Gold,
        )
    }
}
fn case(m: &mut Model) {
    let edge = edge(24.);
    let ring = |w, z| inset(&edge, w, z);
    let layers = [
        (0.9, 59.5),
        (0., 60.3),
        (0., 64.),
        (0.36, 64.4),
        (0., 64.7),
        (0., 98.6),
        (0.49, 99.2),
        (3.8, 99.2),
        (4.45, 98.6),
        (4.45, 82.),
    ];
    for (j, s) in layers.windows(2).enumerate() {
        let [a, b] = [s[0], s[1]].map(|(w, z)| ring(w, z));
        m.connect(&a, &b, if j == 8 { Maple } else { Lacquer })
    }
    m.cap(&ring(0.85, 59.5), Black);
    m.cap(&ring(4.36, 82.), Spruce);
    m.pipe(&ring(4.75, 95.8), 0.42, Iron);
    for i in 0..15 {
        let h = 58. + i as f32 * 13.;
        let limit = edge.iter().skip(12).find(|p| p.1 < h).unwrap().0;
        m.rod(V(-75., h, 82.), V(limit - 6., h - 4., 82.), 0.15, Maple)
    }
}
pub fn wire(i: usize) -> (V, V) {
    let t = i as f32 / 87.;
    let x = -62.0 + t * 124.;
    let bass = i < 23;
    let (u, y) = if bass {
        let b = i as f32 / 22.;
        (-57. + b * 59., 247. - b * 47.)
    } else {
        let q = (i - 23) as f32 / 64.;
        (
            -65.0 + 128. * q,
            203. - q * 149. - (q * std::f32::consts::PI).sin() * 18.,
        )
    };
    let z = if bass { 91.2 } else { 89. };
    (
        V(x, 42. + 6. * t, z),
        V(u, y, if bass { 89.7 } else { 88.5 }),
    )
}
fn harp(m: &mut Model) {
    let rail = inset(&edge(42.), 8., 88.);
    for pair in rail.windows(2) {
        m.bar(pair[0], pair[1], 6.8, 6., Iron)
    }
    for j in [0, 23] {
        let a = wire(j).1;
        let b = wire(if j == 0 { 22 } else { 87 }).1;
        m.bar(a - Z * 3.5, b - Z * 3.5, 6., 5., Maple)
    }
    m.block(V(-72., 25., 83.), V(72., 48., 89.), Iron);
    for i in 0..88 {
        let (a, b) = wire(i);
        let bass = i < 23;
        if i < 67 {
            m.block(a + V(-0.59, 6., 1.), a + V(0.6, 13., 3.8), Black)
        }
        for j in 0..if i < 10 {
            1
        } else if bass {
            2
        } else {
            3
        } {
            let s = X * (j as f32 * 0.39);
            m.rod(
                a + s,
                b + s,
                if bass { 0.142 } else { 0.071 },
                if bass { Copper } else { Steel },
            );
            m.rod(a + s - Z * 3., a + s + Z * 0.52, 0.21, Chrome);
            m.rod(b + s - Z * 4., b + s + Z * 0.74, 0.24, Gold)
        }
    }
    for i in 0..6 {
        let x = -50. + 9. * i as f32;
        let y = 252. - (x + 31.).powi(2) * 0.016;
        m.rod(V(x, y, 82.1), V(x, y, 88.), 3.55, Iron);
        m.rod(V(x, y, 88.), V(x, y, 88.15), 2.85, Maple);
    }
    m.bar(V(-70., 43., 91.4), V(70., 48., 91.4), 2.2, 1.2, Felt);
    for (a, b, w) in [
        (V(-25., 42., 95.), V(6., 229., 95.), 5.),
        (V(14., 42., 94.), V(21., 170., 94.), 4.2),
        (V(44., 43., 94.), V(57., 106., 94.), 3.8),
        (V(-67., 44., 94.), V(68., 49., 94.), 5.),
    ] {
        m.bar(a, b, w, 5., Iron);
        m.bar(a + Z * 2.45, b + Z * 2.45, w * 0.60, 0.72, Brass);
        m.rod(a + Z * 2.7, b + Z * 2.7, 0.32, Gold);
        for t in [0.06, 0.93] {
            let p = a + (b - a) * t;
            m.rod(p, p + Z * 3.6, 1.47, Brass);
            m.rod(p + Z * 3.6, p + Z * 3.95, 0.83, Chrome)
        }
    }
}
pub fn key(i: usize) -> (V, V) {
    let n = 21 + i;
    let black = |k| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (21..n).filter(|k| !black(*k)).count();
    let x = -61.6 + 123.2 * whites as f32 / 52.;
    if black(n) {
        (V(x - 0.68, 8.4, 74.1), V(x + 0.68, 19., 75.6))
    } else {
        (
            V(x + 0.045, 2., 72.2),
            V(x + 123.2 / 52. - 0.045, 19., 74.1),
        )
    }
}
fn keyboard(m: &mut Model) {
    m.block(V(-80., 0., 59.5), V(80., 31., 68.6), Lacquer);
    m.block(V(-80., 0., 68.6), V(80., 2., 71.85), Lacquer);
    m.rod(V(-79.95, -0.05, 60.1), V(79.95, -0.05, 60.1), 0.32, Lacquer);
    m.rod(V(-79.95, -0.05, 71.5), V(79.95, -0.05, 71.5), 0.37, Lacquer);
    m.block(V(-79.8, -0.11, 68.1), V(79.8, 0.06, 68.45), Brass);
    m.block(V(-78., 1., 68.6), V(78., 23., 72.15), Black);
    m.block(V(-77., 18.8, 70.), V(77., 26., 96.6), Lacquer);
    m.block(V(-77., 19.2, 96.6), V(77., 27., 98.6), Lacquer);
    m.rod(V(-76., 19.36, 97.6), V(76., 19.36, 97.6), 1.12, Lacquer);
    m.rod(V(-76., 18.81, 91.1), V(76., 18.81, 91.1), 0.25, Satin);
    m.block(V(-78., 21., 98.8), V(78., 28., 99.8), Satin);
    for x in [-51., 0., 51.] {
        m.rod(V(x - 3., 21.3, 99.9), V(x + 3., 21.3, 99.9), 0.31, Gold);
    }
    m.block(V(-72., 18.25, 74.4), V(72., 19.1, 75.9), Felt);
    m.block(V(-75., 18.59, 94.), V(75., 18.86, 94.34), Brass);
    m.block(V(-75., 18.59, 96.), V(75., 18.86, 96.42), Black);
    m.block(V(-2., -0.46, 65.8), V(2., 0., 68.1), Brass);
    m.rod(V(0., -0.49, 67.1), V(0., -0.54, 67.1), 0.51, Black);
    for s in [-1., 1.] {
        let side = |x| {
            let mut curve = vec![
                V(s * x, 0., 64.8),
                V(s * x, 0., 76.8),
                V(s * x, 0.4, 78.2),
                V(s * x, 1.35, 79.2),
            ];
            for i in 0..=32 {
                let y = 2. + i as f32 * 0.87;
                let z = 79.4 + 19.5 / (1. + (-0.40 * (y - 20.25)).exp());
                curve.push(V(s * x, y, z));
            }
            curve.push(V(s * x, 30., 64.8));
            curve
        };
        m.loft(&side(74.65), &side(80.), Lacquer);
        m.pipe(&side(79.86)[2..36], 0.33, Lacquer);
        m.block(
            V(s * 68. - 6.3, 1., 71.),
            V(s * 68. + 6.3, 20., 76.4),
            Lacquer,
        );
        m.block(
            V(s * 68. - 6.3, 1.1, 76.4),
            V(s * 68. + 6.3, 19., 76.79),
            Satin,
        );
    }
    for i in 0..88 {
        let (a, b) = key(i);
        if b.2 > 75. {
            m.block(a, b - Z * 0.2, Sharp);
            m.block(a + V(0.10, 0.35, 1.3), b - X * 0.10, Sharp);
        } else {
            m.block(a, b, Ivory);
            m.block(a + V(0., -0.11, 1.43), b - Y * 16.96, Ivory);
        }
    }
    // The instrument's own six-bar inlay.
    for (i, h) in [2.1, 3.1, 3.7, 3.2, 2.3, 1.3].into_iter().enumerate() {
        let x = -2.2 + i as f32 * 0.82;
        m.block(V(x, 18.59, 83.), V(x + 0.43, 18.81, 83. + h), Gold)
    }
}
fn roof(m: &mut Model, lid: f32) {
    let angle = (lid * 35.).to_radians();
    let (s, c) = angle.sin_cos();
    let map = |p: V| {
        V(
            (p.0 + 80.) * c - 80. - p.2 * s,
            p.1,
            99.9 + p.2 * c + (p.0 + 80.) * s,
        )
    };
    let e = edge(if lid > 0. { 45. } else { 23. });
    let layer = |w, z| inset(&e, w, z).into_iter().map(map).collect::<Vec<_>>();
    let a = layer(-0.7, 0.);
    let b = layer(-1.3, 0.55);
    let u = layer(-1.3, 2.38);
    let v = layer(-0.74, 2.96);
    m.cap(&a, Lid);
    m.connect(&a, &b, Lacquer);
    m.connect(&b, &u, Lacquer);
    m.connect(&u, &v, Lacquer);
    m.cap(&v, Satin);
    for y in [52., 145., 215.] {
        m.rod(V(-80., y, 99.), V(-80., y + 7., 99.), 1.26, Brass)
    }
    m.rod(map(V(-80., 45., 3.)), map(V(80., 45., 3.)), 0.42, Black);
    if lid > 0. {
        let fold = |z| {
            [
                V(-80., 45., z),
                V(80., 45., z),
                V(80., 66., z),
                V(-80., 66., z),
            ]
            .map(map)
        };
        m.loft(&fold(3.1), &fold(5.6), Lacquer);
        let start = V(76.4, 61., 99.1);
        let end = map(V(66., 67., 0.3));
        m.rod(start, end, 1.58, Satin);
        m.rod(start, start + (end - start) * 0.067, 1.93, Gold);
        m.rod(end, end - (end - start) * 0.048, 1.9, Brass);
        for x in [-49., 0., 49.] {
            m.rod(map(V(x - 4., 45., 3.)), map(V(x + 4., 45., 3.)), 0.64, Gold);
        }
    }
}
