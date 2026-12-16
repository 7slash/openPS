//! Original projected cutaway, built from the rim, plate, wire fans and keys.
#![forbid(unsafe_code)]
use super::canvas::{Canvas, Point, mix};
use super::ui::black;
use openps::{HIGH, LOW};

fn bend(points: &mut Vec<Point>, b: Point, c: Point, d: Point) {
    let a = *points.last().unwrap();
    for i in 1..=32 {
        let t = i as f64 / 32.;
        let u = 1. - t;
        let eval = |a: f64, b: f64, c: f64, d: f64| {
            u * u * u * a + 3. * u * u * t * b + 3. * u * t * t * c + t * t * t * d
        };
        points.push((eval(a.0, b.0, c.0, d.0), eval(a.1, b.1, c.1, d.1)));
    }
}

fn contour(end: f64) -> Vec<Point> {
    let mut p = vec![(0., end), (0., 75.)];
    bend(&mut p, (0., 24.), (22., 2.), (76., 2.));
    bend(&mut p, (147., 2.), (174., 28.), (180., 99.));
    bend(&mut p, (187., 183.), (202., 213.), (236., 251.));
    bend(&mut p, (262., 278.), (268., 298.), (268., 327.));
    p.extend([(268., end), (0., end)]);
    p
}

fn post(c: &Canvas, points: &[Point], width: f64) {
    c.line(points, width + 2., 0x412511);
    c.line(points, width, 0x92632b);
    c.line(points, width * 0.68, 0xd49b4e);
    let bright: Vec<_> = points.iter().map(|&(x, y)| (x - width * 0.22, y)).collect();
    c.line(&bright, 0.95, 0xffdb8f);
}

fn plate(c: &Canvas, held: &[bool; 88]) {
    // Lamination follows the inner rim.
    let outline = contour(371.);
    c.poly(&outline, 0x794c24);
    c.line(&outline, 4., 0xc89651);
    for i in 0..22 {
        let y = 18. + i as f64 * 16.;
        let end = match i {
            0 => 108.,
            1 => 133.,
            2 => 147.,
            3..=6 => 156.,
            7..=10 => 161.,
            11..=13 => 170.,
            14 => 181.,
            15 => 199.,
            16 => 215.,
            17 => 233.,
            _ => 243.,
        };
        c.line(&[(15., y + 5.), (end, y)], 1., 0x61411e);
    }
    let mut bridge = vec![(13., 108.)];
    bend(&mut bridge, (73., 122.), (168., 227.), (190., 279.));
    bend(&mut bridge, (212., 303.), (246., 325.), (256., 330.));
    c.line(&bridge, 13., 0x4c2d14);
    c.line(&bridge, 8., 0xbd8540);
    c.line(&bridge, 2., 0x714420);
    c.poly(
        &[
            (9., 325.),
            (94., 313.),
            (186., 325.),
            (263., 344.),
            (264., 368.),
            (9., 368.),
        ],
        0xc28d4b,
    );
    c.line(
        &[(9., 324.), (91., 312.), (187., 324.), (262., 344.)],
        4.5,
        0x832c28,
    );
    for i in (0..88).rev() {
        let t = i as f64 / 87.;
        let x = 14. + t * 240.;
        let y = 353. + 6. * (2.5 * t).sin();
        let bass = i < 23;
        let (u, v) = if bass {
            (33. + t * 371., 46. + (t - 0.1).powi(2) * 1250.)
        } else {
            let z = (t - 0.258) * 1.34;
            (19. + 234. * z, 108. + 239. * z - 15. * z.powi(2))
        };
        let count = if i < 9 {
            1
        } else if bass {
            2
        } else {
            3
        };
        for j in 0..count {
            let shift = j as f64 * if bass { 1.1 } else { 0.7 };
            let points = [(x + shift, y), (u + shift, v)];
            let color = if held[i] {
                0xfff7b8
            } else if bass {
                0xfcaf65
            } else {
                0xffe2a5
            };
            c.line(&points, if bass { 1.55 } else { 0.74 }, 0x5b361e);
            c.line(
                &points,
                if held[i] {
                    1.6
                } else if bass {
                    0.93
                } else {
                    0.38
                },
                color,
            );
            c.circle(x + shift, y + (j % 2) as f64 * 3., 0.72, 0x402c1a);
        }
        c.circle(u, v, 1.13, 0x3c2919);
        c.circle(u - 0.2, v - 0.33, 0.55, 0xffefb6);
    }
    post(
        c,
        &[
            (10., 341.),
            (11., 59.),
            (29., 34.),
            (81., 22.),
            (130., 38.),
            (160., 90.),
        ],
        9.,
    );
    post(c, &[(84., 349.), (136., 55.)], 9.);
    post(c, &[(159., 351.), (164., 134.)], 7.);
    post(c, &[(211., 356.), (224., 268.)], 6.);
    post(
        c,
        &[(13., 349.), (80., 332.), (149., 335.), (256., 354.)],
        9.,
    );
    for (x, y) in [
        (11., 63.),
        (10., 201.),
        (102., 250.),
        (126., 115.),
        (161., 242.),
        (218., 310.),
        (82., 335.),
        (159., 340.),
    ] {
        c.circle(x, y, 3.1, 0x573617);
        c.circle(x - 0.4, y - 0.7, 2.6, 0xefbd72);
        c.line(&[(x - 1.5, y - 1.), (x + 1.5, y)], 0.6, 0x472911);
    }
    for (x, y, r) in [
        (38., 37., 6.),
        (62., 31., 7.),
        (87., 30., 7.),
        (110., 39., 6.),
        (234., 299., 6.),
        (244., 318., 4.),
    ] {
        c.circle(x, y, r + 1., 0xfbd287);
        c.circle(x, y, r, 0x2d1b12);
        c.circle(x + 1., y + 1., r - 1.3, 0x4d2b15);
    }
    for i in 0..68 {
        let x = 14. + i as f64 * 2.78;
        let y = 317. + 0.001 * (x - 82.).powi(2);
        c.round(x, y, 2.45, 16., 0.5, 0x221c1c);
        c.rect(x + 0.3, y, 0.65, 14., 0x6c5440);
    }
}

pub fn draw(c: &Canvas, center: Point, size: f64, lid: f32, held: &[bool; 88]) {
    let rim = contour(453.);
    let (cx, cy) = center;
    // Project the 160 by 275 cm case from above the treble side.
    let project = |dy: f64| {
        [
            0.86 * size,
            0.49 * size,
            -0.82 * size,
            0.424 * size,
            cx + 66. * size,
            cy + (-182. + dy) * size,
        ]
    };
    for i in (1..=16).rev() {
        c.group(project(23. + 0.54 * i as f64), || {
            let tone = mix(0x080909, 0x191b1c, i as f64 / 16.);
            c.line(&rim, 3. * i as f64, tone);
            c.poly(&rim, tone);
        });
    }
    for i in (1..=22).rev() {
        c.group(project(i as f64), || {
            c.poly(
                &rim,
                if i == 22 {
                    0x494c4c
                } else if i == 21 {
                    0x040405
                } else {
                    0x101112
                },
            );
            c.line(
                &[(0., 453.), (268., 453.)],
                1.6,
                if i == 16 { 0x353638 } else { 0x090a0b },
            );
            c.line(
                &[(267., 323.), (268., 452.)],
                1.6,
                mix(0x101113, 0x434342, (i as f64 * 0.132).sin().powi(2)),
            );
        });
    }
    c.group(project(0.), || {
        c.poly(&rim, 0x101112);
        c.line(&rim, 2., 0x777a76);
        c.line(&rim, 1., 0x24282a);
        c.group([0.925, 0., 0., 0.955, 10., 10.], || plate(c, held));
        c.line(&contour(369.), 8., 0x101113);
        c.line(&contour(369.), 1.2, 0x62615b);
        // Roof covers the harp as the lid closes.
        if lid < 0.99 {
            let a = 1. - lid as f64;
            c.group([a, -0.22 * (1. - a), 0., 1., 0., 0.], || {
                let roof = contour(368.);
                c.poly(&roof, 0x25282a);
                c.line(&roof, 2., 0x838582);
                c.line(&[(1., 306.), (263., 306.)], 2., 0x0e1012);
                c.line(&[(0., 9.), (0., 365.)], 2., 0x9c8258);
            });
        }
        for y in [77., 189., 289.] {
            c.round(-2., y, 5., 15., 1., 0xd5aa65);
            c.rect(0., y + 2., 0.75, 11., 0x644728);
        }
        c.rect(2., 368., 264., 29., 0x0d0f10);
        c.rect(3., 369., 262., 1., 0x585b5d);
        c.rect(7., 378., 254., 0.9, 0xd7b578);
        c.rect(8., 390., 252., 1.6, 0x7b2b2a);
        let w = 246. / 52.;
        let mut k = 0.;
        for n in LOW..=HIGH {
            let x = 11. + k * w;
            let down = held[(n - LOW) as usize];
            if !black(n) {
                c.rect(
                    x,
                    392.,
                    w - 0.24,
                    49.,
                    if down { 0xf8bb6b } else { 0xe4e3d9 },
                );
                c.rect(x, 441., w - 0.24, 3., 0xa79e89);
                k += 1.;
            }
        }
        let mut k = 0.;
        for n in LOW..=HIGH {
            if black(n) {
                let x = 11. + k * w;
                c.rect(
                    x - 1.5,
                    392.,
                    3.,
                    31.,
                    if held[(n - LOW) as usize] {
                        0xe88d39
                    } else {
                        0x141619
                    },
                );
                c.rect(x - 1.4, 393., 0.42, 28., 0x787b7d);
            } else {
                k += 1.;
            }
        }
        c.rect(0., 445., 268., 7., 0x242529);
        c.rect(0., 446., 268., 1., 0x656666);
        for x in [2., 259.] {
            c.rect(x, 391., 7., 53., 0x303335);
            c.rect(x, 391., 1., 53., 0x56585a);
        }
    });
}
