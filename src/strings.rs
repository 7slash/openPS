//! Modal solution of a stiff string. SI units throughout, except that the
//! felt law is expressed in millimetres to keep its coefficients readable.
mod axial;
mod damper;
mod key;
use self::axial::ResonantPair;
use self::damper::Damper;
use self::key::Key;
use super::DT;
use crate::make::{Make, Traits};
use std::f32::consts::{PI, TAU};

/// Approximate concert-grand scale. Interpolate physical dimensions in log
/// space so the unwound speaking lengths roughly halve with each octave.
struct Scale {
    hz: f32,
    length: f32,
    tension: f32,
    wound: bool,
    core_mm: f32,
    count: usize,
    hammer_g: f32,
    speed_ratio: f32,
    ease: f32,
    upper_loss: f32,
    end_loss: f32,
    knock: f32,
    loss: [f32; 2],
    fibre_stiffness: f32,
    patch_ratio: f32,
    short: f32,
    upper_weight: f32,
    touch: [f32; 2],
    quadratic: f32,
    cubic: f32,
    quartic: f32,
    surface: f32,
    felt_depth: f32,
    dense_fraction: f32,
    inner_stiffness: f32,
    strike: f32,
    relaxation: f32,
}

fn curve(note: u8, knots: &[(u8, f32)]) -> f32 {
    let note = note.max(knots[0].0);
    for pair in knots.windows(2) {
        let [(lo, a), (hi, b)] = [pair[0], pair[1]];
        if note <= hi {
            return a * (b / a).powf((note - lo) as f32 / (hi - lo) as f32);
        }
    }
    knots.last().unwrap().1
}

impl Scale {
    fn new(note: u8, traits: &Traits) -> Self {
        let ratio = |knots| curve(note, knots);
        let n = note as f32 - 69.0;
        // A lighter hammer in the tenor and middle register.
        // Crossfade at the wound break and towards the short treble scale.
        let middle =
            ((note as f32 - 38.) / 18.).clamp(0., 1.) * ((92. - note as f32) / 17.).clamp(0., 1.);
        // Carry more head mass and a more yielding crown through the
        // singing register. Keep the light tenor hammers and taper back
        // to the short contact needed at the top of the scale.
        let singing = 0.5
            * ((note as f32 - 60.) / 7.).clamp(0., 1.)
            * ((84. - note as f32) / 8.).clamp(0., 1.);
        let mass_ratio = 1. - 0.19 * middle + 0.115 * singing;
        // Regulate the speed above the softest blow. Leave the bass
        // alone, lift the melody slightly and give the short hammers
        // more room for accents. The two limits blend with key velocity.
        let melody =
            ((note as f32 - 52.) / 8.).clamp(0., 1.) * ((77. - note as f32) / 8.).clamp(0., 1.);
        let high = ((note as f32 - 77.) / 16.).clamp(0., 1.);
        let short = ((note as f32 - 88.) / 15.).clamp(0., 1.);
        // The shortest hammers are dense already. Hardening them further
        // only upsets the balance between their attack and ring.
        let firm = ((84. - note as f32) / 10.).clamp(0., 1.);
        // The rapid surface response is strongest in the plain wire
        // scale. Fade into the much stiffer, shallower treble hammers.
        let fibre =
            ((note as f32 - 46.) / 24.).clamp(0., 1.) * ((96. - note as f32) / 12.).clamp(0., 1.);
        // Reference stiffness at the transition to hard blows.
        let stiffness = curve(
            note,
            &[
                (21, 445.),
                (35, 495.),
                (41, 350.),
                (60, 600.),
                (78, 1120.),
                // Shorten contact as the wire period falls below a
                // millisecond. A long, light push can otherwise cancel
                // most of the fundamental before the head rebounds.
                (84, 4300.),
                (87, 4800.),
                (92, 5400.),
                (96, 6700.),
                (108, 24500.),
            ],
        );
        let depth = (215. / stiffness).cbrt();
        // Long bass hammers have more yielding felt before the dense
        // core takes the load. Keep soft blows in this outer layer,
        // blending into the shorter crown above the bass scale break.
        let crown = curve(
            note,
            &[
                (21, 0.15),
                (35, 0.084),
                (40, 0.074),
                (44, 0.092),
                (48, 0.220),
                (54, 0.365),
                (60, 0.40),
                (68, 0.58),
                (78, 1.10),
                (108, 1.),
            ],
        );
        let cubic = 0.11 * crown * stiffness;
        let quartic = 0.89 * crown * stiffness / depth;
        let mut scale = Self {
            wound: note <= 40,
            hz: 440.0 * (n / 12.0).exp2(),
            length: ratio(traits.length)
                * curve(
                    note,
                    &[
                        (21, 2.018),
                        (32, 1.71),
                        (40, 1.38),
                        (41, 1.79),
                        (45, 1.47),
                        (48, 1.25),
                        (60, 0.674),
                        (69, 0.405),
                        (72, 0.343),
                        (84, 0.178),
                        (96, 0.094),
                        (108, 0.052),
                    ],
                ),
            tension: ratio(traits.tension) * curve(note, &[(21, 1210.), (31, 1010.), (40, 840.)]),
            core_mm: ratio(traits.core)
                * curve(
                    note,
                    &[
                        (21, 1.47),
                        (25, 1.38),
                        (28, 1.21),
                        (29, 1.15),
                        (33, 1.07),
                        (36, 1.01),
                        (40, 1.02),
                        (41, 1.16),
                        (45, 1.10),
                        (48, 1.07),
                        (60, 1.00),
                        (69, 0.98),
                        (84, 0.89),
                        (108, 0.8),
                    ],
                ),
            // CFX scale breakpoints by key index. See Tominaga & Sato
            // section 3 and the calibration notes in docs/model.md.
            count: match note {
                n if n <= traits.singles => 1,
                n if n <= traits.pairs => 2,
                _ => 3,
            },
            upper_weight: ((note as f32 - 39.) / 21.).clamp(0., 1.),
            touch: [0.10 * melody - 0.40 * high, -0.07 * high],
            // Even out the level towards the top, where the shortest wires
            // would otherwise stand out as shrill.
            ease: ratio(traits.level)
                * curve(note, &[(72, 1.), (88, 1.18), (96, 0.95), (108, 0.75)]),
            // Loss of the upper partials of plain wires, in 1/s per hertz
            // above the fundamental. Fitted to recorded decays.
            upper_loss: curve(
                note,
                &[
                    (41, 0.00008),
                    (55, 0.00012),
                    (60, 0.00020),
                    (67, 0.00055),
                    (76, 0.00054),
                    (82, 0.0008),
                    (92, 0.0024),
                    (108, 0.0075),
                ],
            ),
            // The short treble wires lose their energy at the capo and the
            // pins, in 1/s. Without it the top two octaves whistle on long
            // after a real string has fallen silent.
            end_loss: curve(note, &[(76, 0.05), (84, 1.4), (96, 2.4), (108, 5.)]),
            // Share of the blow that the action sends into the case and
            // the soundboard. On the short treble wires this wooden knock
            // is almost as loud as the note itself for a moment.
            knock: traits.knock * curve(note, &[(40, 1.), (70, 1.6), (108, 2.)]),
            loss: [ratio(traits.loss), ratio(traits.upper_loss)],
            speed_ratio: mass_ratio.sqrt().recip(),
            // Relaxation stiffness in N/mm. The low-rate limit of this
            // branch is approximately 5.4 N s/m at full contact area.
            fibre_stiffness: 5.4 * fibre * (1. - 0.53 * singing) * fibre_rate() / (1000. * DT),
            // The width of the felt footprint falls more slowly than
            // head mass at the top. Average over more of the short wire.
            // A firm crown also stays narrower than soft felt.
            patch_ratio: (1. - 0.4 * firm) * (1. + 0.12 * middle + 0.65 * short),
            short,
            hammer_g: mass_ratio
                * curve(
                    note,
                    &[(21, 13.2), (48, 10.8), (69, 9.12), (90, 6.9), (108, 5.33)],
                ),
            // Surface stiffness (N/mm) after the loose fibres compress.
            surface: curve(
                note,
                &[
                    (21, 0.36),
                    (48, 1.25),
                    (60, 4.),
                    (72, 12.),
                    (78, 18.),
                    (84, 44.),
                    (87, 125.),
                    (90, 370.),
                    (96, 1320.),
                    (108, 4850.),
                ],
            ),
            // As the crown gets thinner, less of it can be softened.
            // Ease into that limit before the hammer mass falls away.
            // This term affects only the softer half of the control.
            dense_fraction: 0.5 * ((note as f32 - 67.) / 21.).clamp(0., 1.),
            // Estimated depth to denser felt in mm, and incremental
            // hardening in N/mm³ once the outer layer is compressed.
            felt_depth: curve(
                note,
                &[
                    (21, 0.765),
                    (40, 0.938),
                    (44, 0.890),
                    (48, 0.790),
                    (54, 0.605),
                    (60, 0.510),
                    (69, 0.414),
                    (77, 0.350),
                    (84, 0.2115),
                    (89, 0.126),
                    (96, 0.0702),
                    (108, 0.0423),
                ],
            ),
            inner_stiffness: curve(
                note,
                &[
                    (21, 52800.),
                    (41, 36600.),
                    (60, 38500.),
                    (69, 67200.),
                    (77, 12000.),
                    (84, 16400.),
                    (89, 25200.),
                    (96, 126000.),
                    (108, 224000.),
                ],
            ),
            quadratic: 0.,
            cubic,
            quartic,
            // Approximate the effective contact relaxation by register.
            relaxation: 1.
                - (-DT
                    / curve(
                        note,
                        &[
                            (21, 0.000055),
                            (55, 0.000060),
                            (78, 0.00027),
                            (108, 0.000105),
                        ],
                    ))
                .exp(),
            strike: curve(
                note,
                &[
                    (21, 0.126),
                    (48, 0.119),
                    (69, 0.12),
                    (78, 0.106),
                    (84, 0.091),
                    // Let the strike line sit a little farther from
                    // the capo across the last dampers. Approach it
                    // again on the shortest wires to keep quiet blows.
                    (90, 0.106),
                    (93, 0.098),
                    (96, 0.081),
                    (99, 0.059),
                    (108, 0.049),
                ],
            ),
        };
        // Share the force at a working compression between three powers
        // of x. The quadratic term lets the outer felt carry load sooner.
        // The separate dense core still takes over on strong strokes.
        let x = 0.86 * scale.felt_depth;
        let reference = cubic + quartic * x;
        // The more compliant surface lets the wire indent further. A
        // steep jump into the dense core would produce a second sharp
        // peak when the reflected wave arrives back at the hammer.
        // Ease the initial compression and the rapid fibre response
        // together. Leave the deeper backing available to a hard blow.
        let stiffness_ratio = (1. + 0.08 * middle) * (1. - 0.62 * singing);
        // Dense, hard-pressed heads for a brilliant voice. They leave the
        // wire sooner and keep the partials that a softer crown would mute.
        // Fitted to the partials of single recorded notes of a concert
        // grand. See "Calibration against a real grand" in docs/model.md.
        let brilliance = ratio(traits.hammer)
            * (1. + 0.7 * firm)
            * curve(
                note,
                &[
                    (21, 0.50),
                    (40, 1.82),
                    (52, 2.59),
                    (64, 4.48),
                    (76, 3.32),
                    (88, 1.),
                    (108, 1.),
                ],
            );
        let stiffness_ratio = brilliance * stiffness_ratio;
        // The loose outer felt hardens less, so a soft blow stays mellow
        // and an accent opens up.
        let nap = brilliance.powf(0.2);
        scale.surface *= nap;
        // The long bass wires want a deep, forgiving core under a hard blow.
        let deep = (-1.3 * ((52. - note as f32) / 12.).clamp(0., 1.)).exp();
        scale.inner_stiffness *= brilliance * deep * (1. - 0.72 * middle);
        let outer = 0.20 * middle;
        let body = 0.70 * middle;
        let remaining = 1. - outer - body;
        scale.quadratic = stiffness_ratio * nap / brilliance * outer * x * reference;
        scale.cubic = stiffness_ratio * (remaining * cubic + body * reference);
        scale.quartic = stiffness_ratio * remaining * quartic;
        scale.strike *= ratio(traits.strike) * (1. + 0.08 * middle);
        scale.relaxation *= 1. - 0.13 * middle;
        scale.retension();
        scale
    }

    // On plain steel the gauge fixes the linear density. Solve the
    // stiff-string fundamental for tension. Wound wires instead use an
    // estimated tension, with the winding included in effective density.
    fn retension(&mut self) {
        if !self.wound {
            let d = self.core_mm * 0.001;
            let density = 7860. * PI * d * d * 0.25;
            self.tension = density * (2. * self.hz * self.length).powi(2)
                - YOUNG * PI.powi(3) * d.powi(4) / (64. * self.length.powi(2));
        }
    }

    fn inharmonicity(&self) -> f32 {
        let bending = YOUNG * PI * (self.core_mm * 0.001).powi(4) / 64.;
        PI * PI * bending / (self.tension * self.length.powi(2))
    }
}

const YOUNG: f32 = 2.0e11;

// Equal temperament around A4 from the middle up. A stretched scale would
// follow the inharmonic partials, but its top octaves sound sharp next to
// recordings and electronic instruments. In the bass the ear takes the pitch
// from partials far above the fundamental, which stiffness raises. Lower the
// fundamentals just enough to bring these partials in tune with the middle.
// In cents.
fn stretch(note: u8, [bass, treble]: [f32; 2]) -> f32 {
    let x = |lo: f32, hi: f32| ((hi - note as f32) / (hi - lo)).clamp(0., 1.);
    // Pianos with stiffer strings are tuned with wider outer octaves.
    let low = (69. - note as f32).max(0.) / 48.;
    let high = (note as f32 - 69.).max(0.) / 39.;
    let wide = treble * high * high - bass * low * low;
    wide - 2. * x(40., 62.) - 1.5 * x(30., 40.) - 5.5 * x(21., 30.)
}

pub(super) fn keyboard(a4: f32, make: Make) -> Vec<Course> {
    let traits = make.traits();
    (make.low()..=crate::HIGH)
        .map(|note| {
            let mut scale = Scale::new(note, traits);
            scale.hz =
                a4 * ((note as f32 - 69. + 0.01 * stretch(note, traits.stretch)) / 12.).exp2();
            scale.retension();
            Course::new(note, scale, make)
        })
        .collect()
}

// Four partials advanced together. q = angular_frequency * displacement,
// v = velocity. A free step rotates (q, v), attenuating both coordinates.
// The hot loop stays vectorizable without unsafe SIMD intrinsics.
#[derive(Default)]
struct Modes {
    q: [f32; 4],
    v: [f32; 4],
    cos: [f32; 4],
    sin: [f32; 4],
    port: [f32; 4],
    contact: [f32; 4],
    inverse_omega: [f32; 4],
    felt_loss: [f32; 4],
}

// Axial strain caused by changes of transverse slope. Each strain
// component moves around a time-varying equilibrium, leaving a free
// longitudinal vibration after the hammer separates.
struct AxialMode {
    pair: Option<ResonantPair>,
    strain: f32,
    velocity: f32,
    cos: f32,
    sin: f32,
    pickup: f32,
}

impl AxialMode {
    fn new(hz: f32, pickup: f32, pair: Option<ResonantPair>) -> Self {
        let (s, c) = (TAU * hz * DT).sin_cos();
        let decay = (-(5.5 + 0.002 * hz) * DT).exp();
        Self {
            pair,
            strain: 0.,
            velocity: 0.,
            cos: c * decay,
            sin: s * decay,
            pickup: pickup * ((11000. - hz) / 3000.).clamp(0., 1.),
        }
    }

    fn step(&mut self, mut extension: f32, modes: &mut [Modes]) -> f32 {
        let mut resonant = 0.;
        if let Some(pair) = &mut self.pair {
            let (remove, add) = pair.step(modes, self.cos, self.sin);
            extension -= remove;
            resonant = add;
        }
        let x = self.strain + extension;
        let residual = self.cos * x + self.sin * self.velocity;
        self.velocity = self.cos * self.velocity - self.sin * x;
        self.strain = residual - extension;
        self.pickup * (residual + resonant)
    }
}

// Immutable reference rotations live outside the per-sample hot loop.
struct Stretch {
    cos: [f32; 4],
    sin: [f32; 4],
    sensitivity: [f32; 4],
    slope: [f32; 4],
}

// Two projections of the rounded hammer face onto a group of modes. The
// contact widens under load. Only the active blow needs these coefficients.
struct Patch {
    surface: [f32; 4],
    widening: [f32; 4],
}

struct Wire {
    vertical_groups: usize,
    tilt: f32,
    stretch: Vec<Stretch>,
    tension_phase: u8,
    stretch_gain: f32,
    modes: Vec<Modes>,
    inv_mass: f32,
    patches: Vec<Patch>,
    clearance: f32,
    damper_shape: [[[f32; 4]; 3]; 2],
    axial_gain: f32,
    slopes: Vec<[f32; 4]>,
    longitudinal: Vec<AxialMode>,
}

impl Wire {
    fn new(scale: &Scale, cents: f32, clearance: f32) -> Self {
        let hz = scale.hz * (cents / 1200.).exp2();
        // Tune by changing tension at fixed mass per length. Estimate
        // differences in the bending term independently of the tuning
        // offsets, using the wire's seating at the two bearings.
        let nominal = scale.inharmonicity();
        let density = scale.tension * (1. + nominal) / (2. * scale.hz * scale.length).powi(2);
        let seat = (clearance * 95_000. - 0.96).clamp(-1., 1.);
        let spread = if scale.count == 1 { 0. } else { 0.012 * seat };
        let bending = nominal * scale.tension * (1. + spread);
        let tension = density * (2. * hz * scale.length).powi(2) - bending;
        let b = bending / tension;
        let speed = (tension / density).sqrt();
        let inv_mass = 2. / (density * scale.length);
        let mut modes = Vec::new();
        let mut horizontal = Vec::with_capacity(2);

        let mut slopes = Vec::new();
        let area = PI * (scale.core_mm * 0.0005).powi(2);
        // Width of the group of damper felts, from ~9 cm to ~4 cm.
        let width = (0.065 * scale.length.sqrt()).clamp(0.04, 0.09) / scale.length;
        let center = scale.strike + 0.055;
        let mut damper_shape = [[[0.; 4]; 3]; 2];
        let axial_hz = (YOUNG * area / density).sqrt() / (2. * scale.length);
        // A wound string also dissipates energy in the wrap. For plain
        // wire, track the bending share of each mode's elastic energy.
        let fundamental_bend = b / (1. + b);
        let patch_scale = scale.patch_ratio * (scale.hammer_g / 10.).sqrt();
        for i in 0..192 {
            let n = (i + 1) as f32;
            let dispersion = (1. + b * n * n).sqrt();
            let freq = hz * n * dispersion / (1. + b).sqrt();
            if freq > 15_000. {
                break;
            }
            let omega = TAU * freq;
            let patch = 0.0016 * patch_scale;
            let contact = (PI * n * scale.strike).sin()
                * (-0.5 * (n * PI * patch / scale.length).powi(2)).exp();
            // Baseline losses include the fundamental. Extra dissipation
            // from flexing steel is proportional to the bending energy
            // fraction EI k² / (T + EI k²), with an estimated loss angle.
            // Count only the increase above mode one. The two ends also
            // shed energy through the explicitly coupled supports.
            let calm = if scale.wound { 0.12 } else { 0.15 };
            let baseline = scale.end_loss + calm + 0.00021 * hz + 0.00012 * freq + 5.0e-8 * hz * hz;
            let bend = b * n * n / (1. + b * n * n);
            let extra = if scale.wound {
                0.10 * (8.5e-7 * (freq * freq - hz * hz)
                    + 0.012 * (n - 1.).powf(1.21)
                    + 0.00084 * (freq - hz))
            } else {
                PI * freq * 0.0016 * (bend - fundamental_bend)
                    + scale.upper_loss * (freq - hz)
                    + 0.00288 * (n - 1.).powf(1.21)
            };
            let [whole, upper] = scale.loss;
            let loss = (whole * baseline + upper * extra) * (1. + 0.12 * seat);
            let decay = (-loss * DT).exp();
            let (s, c) = (omega * DT).sin_cos();
            let j = i % 4;
            if j == 0 {
                modes.push(Modes::default());
            }
            // Limit products of transverse partials to below Nyquist.
            if freq < 11000. && i < 32 {
                if j == 0 {
                    slopes.push([0.; 4]);
                }
                slopes[i / 4][j] = 1. / (speed * dispersion);
            }
            let m = &mut modes[i / 4];
            // Average squared motion under the felt patch. Retain loss
            // at a node from other contact surfaces and the opposite plane.
            let half = PI * n * width;
            m.felt_loss[j] = 1. - 0.39 * (TAU * n * center).cos() * half.sin() / half;
            // Resolve the lower partials at the pad for intermittent
            // contact, leaving room for the nonlinear sum frequencies.
            if i < 12 && freq < 6500. {
                // Integrate each half separately. Opposite lobes under a
                // pad can touch the felt at different points in the cycle.
                let quarter = 0.25 * half;
                for (pad, sign) in damper_shape.iter_mut().zip([-1., 1.]) {
                    pad[i / 4][j] =
                        (PI * n * center + sign * quarter).sin() * quarter.sin() / quarter;
                }
            }
            m.sin[j] = s * decay;
            m.cos[j] = c * decay;
            m.contact[j] = contact;
            m.inverse_omega[j] = omega.recip();
            // Transverse force at the far end is -T du/dx. Opposite
            // polarities for even and odd modes give the correct travel time.
            let sign = if i % 2 == 0 { 1. } else { -1. };
            m.port[j] = sign * tension / (speed * dispersion);
            if i < 8 && freq < 9500. {
                if j == 0 {
                    horizontal.push(Modes::default());
                }
                let lateral = &mut horizontal[i / 4];
                // An oblique strike also excites the lateral polarization.
                // A slight frequency split and lower loss let it ring on.
                // A pinned wire turns more easily in one plane than the
                // other. Keep the length correction at the fundamental.
                // As bending takes a larger share of the elastic energy,
                // the contact with the pin contributes an extra split.
                // Limit it as the compliance of the support takes over.
                let split = 0.00019 * (1. + 0.64 * seat + 0.21 * (hz * 0.036).sin());
                let flex = (bend - fundamental_bend) / (0.007 + bend);
                let ratio =
                    1. + split * (1. + 0.12 * (n - 1.)) + 0.004 * (0.65 + 0.35 * seat) * flex;
                let (s, c) = (omega * DT * ratio).sin_cos();
                lateral.felt_loss[j] = m.felt_loss[j];
                // Seating also affects how strongly the strike excites
                // sideways motion and how long that component rings.
                let ring = (-loss * (0.76 + 0.14 * seat) * DT).exp();
                lateral.sin[j] = s * ring;
                lateral.cos[j] = c * ring;
                lateral.port[j] = m.port[j];
                lateral.contact[j] = (0.24 + 0.11 * seat) * contact;
                lateral.inverse_omega[j] = (omega * ratio).recip();
            }
        }
        let vertical_groups = modes.len();
        modes.extend(horizontal);
        // The reference hammer spreads from 1.6 to 4 mm. Scale both
        // widths together to preserve the change under compression.
        // Use the same spatial shape for each direction of vibration.
        let width_delta = (0.0040_f32.powi(2) - 0.0016_f32.powi(2)) * patch_scale.powi(2);
        let patches = modes
            .iter()
            .enumerate()
            .map(|(i, m)| Patch {
                surface: m.contact,
                widening: std::array::from_fn(|j| {
                    let n = 4 * (i % vertical_groups) + j + 1;
                    let k = PI * n as f32 / scale.length;
                    m.contact[j] * (-0.5 * k * k * width_delta).exp_m1()
                }),
            })
            .collect();
        let stretch = modes
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let slope = std::array::from_fn(|j| {
                    let n = 4 * (i % vertical_groups) + j + 1;
                    1. / (1. + b * (n * n) as f32)
                });
                Stretch {
                    cos: m.cos,
                    sin: m.sin,
                    slope,
                    sensitivity: std::array::from_fn(|j| m.sin[j].atan2(m.cos[j]) * slope[j]),
                }
            })
            .collect();
        let longitudinal = (1..=4)
            .take_while(|&k| axial_hz * (k as f32) < 11000.)
            .map(|k| {
                let phase = if k % 2 == 0 { 1. } else { -1. };
                let pair = ResonantPair::find(k, axial_hz, scale.length, &modes, &slopes);
                AxialMode::new(k as f32 * axial_hz, phase * 0.52 * YOUNG * area, pair)
            })
            .collect();
        Self {
            vertical_groups,
            tilt: 0.14 + 0.044 * seat,
            modes,
            tension_phase: 0,
            stretch,
            // The short treble wires are particularly stiff axially.
            // Model end compliance as additional elastic length in
            // series with the speaking length, including the backscale.
            stretch_gain: (scale.length / (1.65 * scale.length + 0.19)) * YOUNG * area
                / (16. * tension * speed * speed),
            inv_mass,
            patches,
            clearance,
            damper_shape,
            axial_gain: 0.25 * YOUNG * area,
            slopes,
            longitudinal,
        }
    }

    fn retune(&mut self) {
        // Average squared slope over position and a cycle. q² + v²
        // follows the energy envelope without an audio-rate pitch wobble.
        let mut energy = [0.; 4];
        for (m, base) in self.modes.iter().zip(&self.stretch) {
            for (i, e) in energy.iter_mut().enumerate() {
                *e += (m.q[i] * m.q[i] + m.v[i] * m.v[i]) * base.slope[i];
            }
        }
        // First-order fractional pitch shift ΔT/(2T). Softly bound the
        // approximation during extreme retriggers, without a discontinuity
        // in pitch slope at the loud end of the normal playing range.
        let raw = self.stretch_gain * energy.iter().sum::<f32>();
        let delta = raw / (1. + (raw / 0.006).powi(2)).sqrt();
        for (m, base) in self.modes.iter_mut().zip(&self.stretch) {
            for j in 0..4 {
                let angle = base.sensitivity[j] * delta;
                let cos = 1. - 0.5 * angle * angle;
                m.cos[j] = base.cos[j] * cos - base.sin[j] * angle;
                m.sin[j] = base.sin[j] * cos + base.cos[j] * angle;
            }
        }
    }

    // Keep independent accumulators in four-lane vectors until the final
    // reduction. Inlining the sums here makes LLVM shuffle lane pairs
    // through the inner loop on Apple silicon.
    #[inline(never)]
    fn slope_products(&self) -> ([f32; 4], [[f32; 4]; 4]) {
        // Half the squared slope projected onto cos(k*pi*x/L). The
        // product of two cosines contributes at their sum and difference.
        // Accumulate four lanes independently. For each group the left
        // factors at distances one through four straddle the previous
        // group and this one. Start with zero slope outside the wire's
        // modal range. The spatial mean also drives the axial force
        // above the last audible longitudinal mode.
        let mut prev = [0_f32; 4];
        let mut square = [0.; 4];
        let mut products = [[0.; 4]; 4];
        for (m, coeff) in self.modes.iter().zip(&self.slopes) {
            let x = std::array::from_fn(|i| m.q[i] * coeff[i]);
            for i in 0..4 {
                square[i] += x[i] * x[i];
            }
            let near = [
                [prev[3], x[0], x[1], x[2]],
                [prev[2], prev[3], x[0], x[1]],
                [prev[1], prev[2], prev[3], x[0]],
                prev,
            ];
            for (band, left) in products.iter_mut().zip(near) {
                for i in 0..4 {
                    band[i] += left[i] * x[i];
                }
            }
            prev = x;
        }
        (square, products)
    }

    fn extension_force(&mut self) -> f32 {
        let (square, products) = self.slope_products();
        let mean_square = square.iter().sum::<f32>();
        let mut pairs = products.map(|p| p.iter().sum::<f32>());
        // Sum-index terms for k <= 4 only involve the first three slopes.
        let slope = |j: usize| self.modes[0].q[j] * self.slopes[0][j];
        let (a, b, c) = (slope(0), slope(1), slope(2));
        pairs[1] += 0.5 * a * a;
        pairs[2] += a * b;
        pairs[3] += a * c + 0.5 * b * b;
        self.axial_gain * mean_square
            + self
                .longitudinal
                .iter_mut()
                .zip(pairs)
                .map(|(mode, pair)| mode.step(0.5 * pair, &mut self.modes))
                .sum::<f32>()
    }

    // Freeze the area at the preceding compression for one audio frame.
    // The impulse in advance(), contact work and the compliance calculation
    // must all use this same projection, even during partial separation.
    fn at_hammer(&mut self, area: f32) -> (f32, f32, f32) {
        // Keep the modal lanes independent until the final reduction.
        let (mut x, mut v, mut mass_sum) = ([0.; 4], [0.; 4], [0.; 4]);
        for (m, shape) in self.modes.iter_mut().zip(&self.patches) {
            for j in 0..4 {
                let weight = shape.surface[j] + area * shape.widening[j];
                m.contact[j] = weight;
                x[j] += weight * m.inverse_omega[j] * m.q[j];
                v[j] += weight * m.v[j];
                mass_sum[j] += weight * weight;
            }
        }
        (
            x.iter().sum(),
            v.iter().sum(),
            mass_sum.iter().sum::<f32>() * self.inv_mass,
        )
    }

    #[inline]
    fn advance<const HIT: bool>(
        &mut self,
        ends: [f32; 3],
        contact_loss: [f32; 2],
        impulse: f32,
        full: bool,
    ) -> [f32; 4] {
        // A free wire has neither normal nor sideways felt contact.
        // Choose once per wire so the inner loop can skip the loss
        // coefficients entirely during a strike or sustained passage.
        if contact_loss[0] == 0. {
            debug_assert_eq!(contact_loss[1], 0.);
            self.advance_modes::<HIT, false>(ends, contact_loss, impulse, full)
        } else {
            self.advance_modes::<HIT, true>(ends, contact_loss, impulse, full)
        }
    }
    #[inline]
    fn advance_modes<const HIT: bool, const DAMP: bool>(
        &mut self,
        ends: [f32; 3],
        contact_loss: [f32; 2],
        impulse: f32,
        full: bool,
    ) -> [f32; 4] {
        let [velocity, frame, side] = ends;
        if full {
            if self.tension_phase == 0 {
                self.retune();
            }
            self.tension_phase = (self.tension_phase + 1) % 16;
        }
        let back = velocity * self.inv_mass * DT;
        // A front-end displacement reverses the sign for even
        // partials, just as in the bearing reaction below.
        let front = frame * self.inv_mass * DT;
        let motion = [back + front, back - front, back + front, back - front];
        let dv = impulse * self.inv_mass;
        let step = |m: &mut Modes, motion: [f32; 4], force: &mut [f32; 4], loss: f32| {
            for (j, f) in force.iter_mut().enumerate() {
                let q = m.q[j] - motion[j] * m.port[j];
                let v = if HIT {
                    m.v[j] + dv * m.contact[j]
                } else {
                    m.v[j]
                };
                let damping = if DAMP { 1. - loss * m.felt_loss[j] } else { 1. };
                m.q[j] = damping * (m.cos[j] * q + m.sin[j] * v);
                m.v[j] = damping * (m.cos[j] * v - m.sin[j] * q);
                *f += m.port[j] * m.q[j];
            }
        };
        let mut force = [0.; 4];
        let mut lateral = [0.; 4];
        // The bridge moves most easily normal to the board. Project a
        // fraction of that motion onto the second polarization and return
        // its force with the same factor. Shear has its own response.
        if full {
            let (vertical, horizontal) = self.modes.split_at_mut(self.vertical_groups);
            for m in vertical {
                step(m, motion, &mut force, contact_loss[0]);
            }
            let slide = side * self.inv_mass * DT;
            let cross = motion.map(|x| self.tilt * x + slide);
            for m in horizontal {
                step(m, cross, &mut lateral, contact_loss[1]);
            }
            for j in 0..4 {
                force[j] += self.tilt * lateral[j];
            }
        } else {
            // Unstruck open wires keep up to twelve vertical modes.
            let count = self.vertical_groups.min(3);
            for m in &mut self.modes[..count] {
                step(m, motion, &mut force, contact_loss[0]);
            }
        }
        let bearing = (force[0] + force[2]) - (force[1] + force[3]);
        let tension = if full { self.extension_force() } else { 0. };
        [force.iter().sum(), bearing, tension, lateral.iter().sum()]
    }

    fn clear(&mut self) {
        self.tension_phase = 0;
        for (m, b) in self.modes.iter_mut().zip(&self.stretch) {
            m.cos = b.cos;
            m.sin = b.sin;
        }
        for mode in &mut self.longitudinal {
            if let Some(pair) = &mut mode.pair {
                pair.clear();
            }
            mode.strain = 0.;
            mode.velocity = 0.;
        }
        for m in &mut self.modes {
            m.q = [0.; 4];
            m.v = [0.; 4];
        }
    }
}

// Bending at the crown, relative to the freely moving hammer.
// As in the wire modes q = omega * displacement. inv_mass includes
// the participation of the hammer head in each bending mode.
#[derive(Default)]
struct Bend {
    q: f32,
    v: f32,
    omega: f32,
    inv_mass: f32,
    cos: f32,
    sin: f32,
}
impl Bend {
    fn new(hz: f32, inv_mass: f32, loss: f32) -> Self {
        let omega = TAU * hz;
        let (s, c) = (omega * DT).sin_cos();
        let decay = (-loss * DT).exp();
        Self {
            q: 0.,
            v: 0.,
            omega,
            inv_mass,
            cos: c * decay,
            sin: s * decay,
        }
    }

    fn step(&mut self, impulse: f32) -> f32 {
        let v = self.v - self.inv_mass * impulse;
        let q = self.q;
        self.q = self.cos * q + self.sin * v;
        self.v = self.cos * v - self.sin * q;
        self.omega * self.q
    }
}
// About 0.94 ms at 48 kHz. The deeper layer recovers more slowly
// than the crown, both during the blow and after separation.
const BACKING_RATE: f32 = 0.022;

// A fast relaxing branch models the initial compaction of loose wool.
// Each groove starts with almost no area in contact, then approaches a
// constant incremental stiffness. Distances here are in mm.
fn fibre_rate() -> f32 {
    1. - (-DT / 0.000037).exp()
}

fn fibre_contact(x: f32) -> (f32, f32) {
    // Both the width in contact and the fraction of fibres carrying
    // load grow as the groove fills. The displacement and its first
    // two derivatives start at zero, even on a fast strike.
    let fraction = x / (x + 0.145);
    let area = fraction * fraction;
    (x * area, area * (3. - 2. * fraction))
}

#[derive(Default)]
struct Action {
    hammer_x: f32,
    speed: f32,
    felt_energy: f32,
    travel: f32,
    active: bool,
    fibre: [f32; 3],
    stress: [f32; 3],
    backing: [f32; 3],
    contact_area: [f32; 3],
    pad_load: f32,
    checked: bool,
    jack: f32,
    catch_speed: f32,
    catch_load: f32,
    finger_speed: f32,
    finger_load: f32,
    stop: f32,
    stop_rate: f32,
    impact: f32,
    shank: f32,
    mount: f32,
    flange: f32,
    bending: [Bend; 2],
    key_x: f32,
    key_speed: f32,
    shifted: bool,
}

impl Action {
    fn ready(hammer_g: f32) -> Self {
        let inv_mass = 1000. / hammer_g;
        let pitch = (9. / hammer_g).sqrt();
        Self {
            bending: [
                Bend::new(250. * pitch, 0.078 * inv_mass, 77.),
                Bend::new(650. * pitch, 0.042 * inv_mass, 128.),
            ],
            hammer_x: -0.046,
            jack: 1.,
            ..Self::default()
        }
    }

    fn launch(&mut self, speed: f32, soft: bool) {
        // MIDI observes a blow near let-off. Infer its last portion from
        // the available return stroke. The repetition lever leaves the
        // hammer higher and the key less room to accelerate to the stop.
        let raised = ((self.hammer_x + 0.046) / 0.031).clamp(0., 1.);
        let drive = (speed / 5.).min(1.);
        let remaining = (0.00085 + speed * 0.00275 * drive.powi(2)) * (1. - 0.22 * raised);
        // Some controllers send the next strike without an intervening
        // key-up. Allow the jack to finish resetting instead of losing it.
        self.travel = remaining + speed * (1. - self.jack) * 0.00075;
        self.key_x = (0.0091 - 0.00245 * (1. - drive).powi(2)).max(self.key_x.min(0.0091));
        self.key_speed = speed * (0.18 - 0.017 * raised);
        self.speed = if soft { speed * 0.79 } else { speed };
        self.hammer_x = -0.00145;
        self.active = true;
        self.checked = false;
        self.jack = 0.;
        self.shifted = soft;
        self.felt_energy = 0.;
        self.contact_area = [0.; 3];
        // Retain the felt indentation, flexure and rail motion.
    }

    fn return_stroke(&mut self, hammer_g: f32) {
        // The backcheck catches the returning hammer about 15 mm from
        // the wires. Releasing the key frees it onto the repetition lever.
        if self.key_x < 0.0092 {
            self.checked = false;
        }
        if self.key_x < 0.007 && !self.checked {
            self.jack += 0.012 * (1. - self.jack);
        }
        if self.checked || self.hammer_x <= -0.046 {
            return;
        }
        let previous = self.hammer_x;
        let lever = (-0.046 + 5.1 * self.key_x).min(-0.003);
        let compression = lever - previous;
        // Approximate the spring-loaded roller support. It can push up,
        // never pull the hammer down with a falling key.
        let mut reaction = 0.;
        if compression > 0. {
            let omega = 58. * (9. / hammer_g).sqrt();
            reaction = (omega * (omega * compression - 0.82 * self.speed)).max(0.);
        }
        self.speed += (reaction - 9.81) * DT;
        self.hammer_x += self.speed * DT;
        self.checked = previous > -0.015 && self.hammer_x <= -0.015 && self.key_x >= 0.0092;
        if self.checked || self.hammer_x <= -0.046 {
            self.hammer_x = if self.checked { -0.015 } else { -0.046 };
            self.catch_speed += self.speed * hammer_g * 0.01;
            self.speed = 0.;
        } else if self.hammer_x > -0.003 && self.speed > 0. {
            // Drop screw limits the rebound of the repetition lever.
            self.hammer_x = -0.003;
            self.speed = 0.;
        }
    }
}

// The dense underfelt deflects under the *sum* of all wire loads. Each
// groove on the face has its own compression and viscoelastic memory.
// Distances below are in mm, pressures integrated over the patch in N.
#[derive(Default, Clone, Copy)]
struct Contact {
    gap: f32,
    speed: f32,
    inv_mass: f32,
    compression: f32,
    force: f32,
    slope: f32,
    intercept: f32,
}

struct Felt {
    fibre: f32,
    nap: f32,
    surface: f32,
    quadratic: f32,
    cubic: f32,
    quartic: f32,
    depth: f32,
    inner: f32,
}

impl Felt {
    fn load(&self, x: f32) -> (f32, f32) {
        let nap = x / (x + self.nap);
        let deep = (x - self.depth).max(0.);
        let force = self.surface * x * nap
            + x * x * (self.quadratic + x * (self.cubic + x * self.quartic))
            + self.inner * deep.powi(3);
        let slope = self.surface * nap * (2. - nap)
            + x * (2. * self.quadratic + x * (3. * self.cubic + 4. * x * self.quartic))
            + 3. * self.inner * deep * deep;
        (force, slope)
    }

    // Solve x_i + c_i F_i(x_i) + h sum(F_j) = gap_i. The shared term
    // includes both hammer motion and the lower pad. Eliminating each
    // local compliance leaves one scalar equation per Newton step.
    fn solve(&self, contacts: &mut [Contact], stress: &[f32; 3], shared: f32) {
        if !contacts.iter().any(|c| c.gap > 0.) {
            return;
        }
        for _ in 0..8 {
            let mut sum = 0.;
            let mut slope_sum = 0.;
            for (i, c) in contacts.iter_mut().enumerate() {
                if c.gap <= 0. {
                    continue;
                }
                let (elastic, tangent) = self.load(c.compression);
                // Include the instantaneous part of the relaxing branch
                // in the Newton solve. Its history is already in stress.
                let (x, dx) = fibre_contact(c.compression);
                let force = elastic + self.fibre * x;
                let slope = tangent + self.fibre * dx;
                let inv = (1. + 250. * DT * DT * c.inv_mass * slope).recip();
                c.intercept = ((force - stress[i]) + slope * (c.gap - c.compression)).max(0.) * inv;
                c.slope = if c.intercept > 0. { slope * inv } else { 0. };
                sum += c.intercept;
                slope_sum += c.slope;
            }
            // Contacts may open as the common backing yields. Removing
            // a negative force can only increase that displacement.
            let mut shift = shared * sum / (1. + shared * slope_sum);
            for _ in 1..contacts.len() {
                let mut changed = false;
                for c in contacts.iter_mut() {
                    if c.intercept < shift * c.slope {
                        sum -= c.intercept;
                        slope_sum -= c.slope;
                        c.intercept = 0.;
                        c.slope = 0.;
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
                shift = shared * sum / (1. + shared * slope_sum);
            }
            let mut change = 0_f32;
            for c in contacts.iter_mut() {
                c.force = (c.intercept - c.slope * shift).max(0.);
                let next = (c.gap - shift - 250. * DT * DT * c.inv_mass * c.force).max(0.);
                change = change.max((next - c.compression).abs());
                c.compression = next;
            }
            if change < 1e-6 {
                break;
            }
        }
    }
}

// The short strings outside the speaking length move at one end.
// Four lanes hold their stiff-string partials. Above the acoustic
// bandwidth the lane remains zero, including its coupling coefficient.
#[derive(Default)]
struct Duplex {
    q: [f32; 4],
    v: [f32; 4],
    c: [f32; 4],
    s: [f32; 4],
    port: [f32; 4],
    drive: [f32; 4],
}

impl Duplex {
    fn new(note: u8, scale: &Scale, offset: f32, front: bool, share: f32) -> Self {
        let divisor = match note {
            62..=72 => 5.,
            73..=83 => 4.,
            84..=95 => 3.,
            _ => 2.,
        };
        let length = if front {
            curve(note, &[(62, 0.068), (78, 0.059), (90, 0.046), (108, 0.035)])
        } else {
            scale.length / divisor
        } * (-offset / 1200.).exp2();
        let divisor = scale.length / length;
        let b = scale.inharmonicity();
        let speed = 2. * scale.hz * scale.length / (1. + b).sqrt();
        let mass = 0.5 * length * scale.tension / speed.powi(2);
        let mut end = Self::default();
        for i in 0..4 {
            let n = (i + 1) as f32;
            let dispersion = (1. + b * (n * divisor).powi(2)).sqrt();
            let hz = speed * n * dispersion / (2. * length);
            if hz > 15_000. {
                break;
            }
            let port = scale.tension / (speed * dispersion);
            let (s, c) = (TAU * hz * DT).sin_cos();
            // More loss over the wooden bridge than the metal capo.
            let loss = if front {
                3.7 + 0.0012 * hz
            } else {
                5.1 + 0.0016 * hz
            };
            let decay = (-(loss + 1.4 * (n - 1.).powi(2)) * DT).exp();
            end.s[i] = s * decay;
            end.c[i] = c * decay;
            // One factor for both directions conserves energy.
            let port = port * share.sqrt();
            end.port[i] = port;
            end.drive[i] = port * DT / mass;
        }
        end
    }
    fn step(&mut self, speed: f32) -> f32 {
        let mut force = [0.; 4];
        for (i, out) in force.iter_mut().enumerate() {
            let q = self.q[i] - self.drive[i] * speed;
            self.q[i] = self.c[i] * q + self.s[i] * self.v[i];
            self.v[i] = self.c[i] * self.v[i] - self.s[i] * q;
            *out = self.port[i] * self.q[i];
        }
        force.iter().sum()
    }
}

#[derive(Default, Debug, PartialEq)]
pub(super) struct Loads {
    pub bridge: f32,
    pub bearing: f32,
    pub duplex: f32,
    pub lateral: f32,
    pub tension: f32,
    pub rails: [f32; 2],
    pub action: f32,
    pub key: f32,
}

// All wires on one side of a unison share a yielding support. The
// mobility term dissipates energy. A spring and dashpot in parallel
// also store and release a small displacement proportional to load.
#[derive(Default)]
struct Bearing {
    force: f32,
    relaxed: f32,
    mobility: f32,
    rate: f32,
    flex: f32,
}

impl Bearing {
    fn velocity(&mut self) -> f32 {
        let difference = self.force - self.relaxed;
        self.relaxed += self.rate * difference;
        self.mobility * self.force + self.flex * difference
    }

    fn clear(&mut self) {
        self.force = 0.;
        self.relaxed = 0.;
    }
}

// How much of the yielding of one bearing is common to all keys.
const SHARED_BEARING: f32 = 0.9;

pub(super) struct Course {
    pins: Bearing,
    capo: Bearing,
    duplex: Vec<[Duplex; 2]>,
    wires: Vec<Wire>,
    scale: Scale,
    action: Action,
    key: Key,
    pub held: bool,
    pub captured: bool,
    pub bridge: crate::acoustics::Contact,
    pub weights: [f32; 2],
    pub front_weights: [f32; 2],
    /// Share of the bearing that yields together with the other keys, as a
    /// square root, so that the same factor acts on force and return motion.
    pub share: f32,
    /// Force of the speaking wires on the bridge in the last step.
    pub pull: f32,
    /// Motion of the bearing caused by the wires of all other keys.
    pub neighbours: f32,
    treble: f32,
    undamped: bool,
    damper: Damper,
    mute: f32,
    full: bool,
    quiet_steps: u32,
    seated_steps: u32,
}

impl Course {
    fn new(note: u8, scale: Scale, make: Make) -> Self {
        let traits = make.traits();
        let spread = curve(note, traits.unison)
            * curve(
                note,
                // Close unisons keep the bass and the middle calm. The top notes
                // need a wider spread for their shimmer.
                &[
                    (21, 0.147),
                    (51, 0.336),
                    (69, 0.357),
                    (79, 0.348),
                    (88, 0.486),
                    (93, 0.48),
                    (108, 0.32),
                ],
            )
            * (1. + 0.13 * (note as f32 * 4.1).sin());
        // Stagger beat rates so high notes do not all cancel at once.
        // The bias moves the middle wire while preserving the mean pitch
        // in cents and the distance between the outer two wires.
        // Leave a close pair and a third wire slightly further away.
        // Allow more separation where the bridge pins can flex together.
        // The shorter treble wires need a tighter limit in Hz to avoid
        // pronounced cancellations in the first seconds of the note.
        let middle =
            ((note as f32 - 40.) / 16.).clamp(0., 1.) * ((91. - note as f32) / 18.).clamp(0., 1.);
        let limit = (1. + 1.5 * middle) * (86. + 21. * (note as f32 * 1.83).cos());
        let spread = spread.min(limit / scale.hz);
        let bias = 0.56 + 0.075 * (note as f32 * 2.07).sin();
        let offsets: &[f32] = match scale.count {
            1 => &[0.],
            2 => &[-0.66, 0.66],
            _ => &[-1. - bias * 0.5, bias, 1. - bias * 0.5],
        };
        // The principal bending plane can lean to either side of the
        // hammer's line of travel. Reverse its small transverse projection
        // gradually across the free span of the long bridge. Use that same
        // signed projection for motion and force in advance_modes.
        let roll =
            ((note as f32 - 56.) / 12.).clamp(0., 1.) * ((92. - note as f32) / 9.).clamp(0., 1.);
        let wires = offsets
            .iter()
            .enumerate()
            .map(|(i, d)| {
                // Slight differences in wire height under the felt crown.
                let clearance = [0., 0.000023, 0.000013][i]
                    * (scale.hammer_g / 9.).min(1.)
                    * (1. + 0.28 * (note as f32 * 3.2).sin());
                let mut wire = Wire::new(&scale, d * spread, clearance);
                wire.tilt *= 1. - 2. * roll;
                wire
            })
            .collect();
        let angle = 0.26 + 1.05 * (note as f32 - 21.).max(0.) / 87.;
        let leverage = curve(note, traits.bridge)
            * curve(
                note,
                &[
                    (21, 1.55),
                    (34, 1.36),
                    (48, 1.14),
                    (60, 0.95),
                    (72, 0.70),
                    (84, 0.425),
                    (93, 0.254),
                    (97, 0.19),
                    (108, 0.16),
                ],
            );
        // Panel resonances pull the partials of a strongly coupled string
        // apart, each by a different amount. A firmer grip on the bass
        // bridge keeps a low note's partials in one pitch.
        let leverage = leverage * (1. - 0.17 * ((52. - note as f32) / 12.).clamp(0., 1.));
        // In the wound section, estimate up to two independent bearing
        // areas across the bridge cap. A third wire still loads the cap,
        // but shares its footprint. Refer only that fraction of mobility
        // to the board. The same lever acts on force and return velocity,
        // so its square is the mobility fraction.
        // The plain-wire curve already describes a complete unison.
        let bass_wires = if scale.wound { scale.count } else { 1 };
        let bearing_areas = bass_wires.min(2) as f32;
        let leverage = leverage * (bearing_areas / bass_wires as f32).sqrt();
        // Estimate the extra compliance in m/N for a 405 mm wire.
        // Displacement = compliance * relaxed force, so the velocity
        // coefficient is compliance * relaxation rate / step duration.
        // The broad panel motion falls off towards the rim, but the
        // pins can still yield locally. Let the three wires unload
        // into a common bearing through the last damper section.
        // Taper this extra mobility as the short spans stiffen.
        let treble = ((note as f32 - 83.) / 7.).clamp(0., 1.);
        let cap = treble.powi(2) * (-(note as f32 - 90.).max(0.) / 3.8).exp2();
        let compliance = 3e-8 * (middle + 2. * cap) * (scale.length / 0.405);
        let rate = 1. - (-TAU * 5500. * DT).exp();
        // The common bearing still yields to the shortest unisons
        // after the broad panel contribution has fallen away. Taper
        // this local loss again as the pins approach the rim.
        let end =
            ((note as f32 - 96.) / 5.).clamp(0., 1.) * ((110. - note as f32) / 5.).clamp(0., 1.);
        // Firm bass pins hold the energy in the long wires.
        let sustain = 1. - 0.38 * ((60. - note as f32) / 20.).clamp(0., 1.);
        let pins = Bearing {
            rate,
            flex: compliance * rate / DT,
            mobility: 0.000_165 * cap
                + 0.000_035 * end
                + (1. - 0.18 * middle) * sustain * 0.92 / bearing_areas
                    * curve(
                        note,
                        &[
                            (21, 0.00079),
                            (40, 0.00051),
                            (48, 0.00025),
                            (60, 0.000105),
                            (69, 0.000050),
                            (78, 0.000042),
                            (84, 0.000026),
                            (96, 0.000013),
                            (108, 0.000002),
                        ],
                    ),
            ..Bearing::default()
        };
        // Neighbouring keys pull on the same wooden cap. Part of the local
        // yielding therefore reaches the other wires. While the share is
        // below one, the coupled bearings can only absorb work.
        let share = (SHARED_BEARING * pins.mobility).sqrt();
        let capo_rate = 0.46;
        let capo = Bearing {
            mobility: 0.000010,
            rate: capo_rate,
            flex: if note < 62 {
                0.
            } else {
                curve(
                    note,
                    &[
                        (62, 0.00019),
                        (84, 0.00015),
                        (96, 0.000041),
                        (108, 0.000009),
                    ],
                ) * (1. - capo_rate)
            },
            ..Bearing::default()
        };
        Self {
            share,
            pull: 0.,
            neighbours: 0.,
            pins,
            capo,
            duplex: if note < 62 {
                Vec::new()
            } else {
                // The front segments follow a separate bearing. Retain
                // their within-unison stagger but only a small fraction of
                // the rear pin offset. The previous strong correlation
                // clustered several sympathetic modes near 2.66 kHz.
                let group = 37. + 29. * (note as f32 * 1.31).sin();
                [-13., 0., 12.]
                    .map(|offset| {
                        [
                            Duplex::new(note, &scale, group + offset, false, traits.duplex),
                            Duplex::new(
                                note,
                                &scale,
                                0.08 * group + 1.35 * offset,
                                true,
                                traits.duplex,
                            ),
                        ]
                    })
                    .into()
            },
            damper: Damper::new(note, scale.count),
            wires,
            scale,
            action: Action::default(),
            key: Key::new(note),
            held: false,
            captured: false,
            // Approximate the fall in bridge mobility towards the stiff,
            // short treble end. The same lever maps force and return motion.
            front_weights: [angle.cos(), angle.sin()]
                .map(|w| w * curve(note, &[(21, 1.15), (64, 1.), (83, 0.67), (108, 0.37)])),
            bridge: crate::acoustics::Contact::new(note, make.low(), leverage),
            weights: [angle.cos(), angle.sin()].map(|w| w * leverage),
            treble,
            undamped: note >= 89,
            // The distributed rubbing loss acts in addition to the
            // two contact forces. A flatter pad wraps less of each
            // wire. Reduce its footprint again across the final pads
            // where the bearing itself carries off more vibration.
            mute: curve(note, &[(21, 18.), (45, 32.), (72, 41.), (88, 44.)])
                * (1. - 0.43 * ((note as f32 - 55.) / 9.).clamp(0., 1.) - 0.18 * treble)
                * DT,
            full: false,
            quiet_steps: 0,
            seated_steps: 0,
        }
    }

    pub fn press(&mut self, velocity: u8, soft: bool) {
        if !self.full {
            self.action = Action::ready(self.scale.hammer_g);
        }
        self.held = true;
        self.full = true;
        self.quiet_steps = 0;
        self.seated_steps = 0;
        let u = velocity as f32 / 127.;
        // Leave room above a strong accent for the fastest strokes.
        // Blend continuously across the change in hammer mass.
        let bass = 0.24 + 4.9 * u.powf(1.55) + 0.88 * u.powi(5);
        let treble = 0.24 + 3.6 * u.powf(1.62) + 2.94 * u.powf(5.8);
        let speed = bass + self.scale.upper_weight * (treble - bass);
        let [quiet, accent] = self.scale.touch;
        let speed = speed + (speed - 0.24) * (quiet + (accent - quiet) * u.powi(4));
        // At low effort a lighter head reaches the same kinetic energy
        // at a higher speed. At full effort the action limits travel speed.
        let ratio = 1. + (self.scale.speed_ratio - 1.) * (1. - u * u);
        self.action.launch(speed * ratio * self.scale.ease, soft);
        // Estimate the transfer from the shank through the action
        // mounts near the treble cheek. Harder blows compress the
        // mounting felt more. Use incident speed before rebound.
        let compression = self.treble * (0.20 + 0.29 * self.action.speed).min(1.);
        self.action.mount = compression * (1. + 0.92 * self.scale.short * compression);
        self.key.accelerate(self.action.key_speed);
        self.damper.raise();
    }

    pub fn release(&mut self, velocity: u8) {
        if self.held {
            self.held = false;
            // Approximate the finger's restraint during key return. A
            // neutral release takes ~43 ms to cover the full 10 mm dip.
            self.action.key_speed = -(0.09 + 0.14 * (velocity as f32 / 64.).powi(2));
        }
    }

    pub fn settle_damper(&mut self, pedal: f32) {
        self.damper.settle(pedal);
    }

    /// Continue the motion of another set of wires on this key.
    pub fn inherit(&mut self, old: &mut Self) {
        for (wire, old) in self.wires.iter_mut().zip(&old.wires) {
            // The two planes of motion can hold a different number of
            // partials below the acoustic limit at the new pitch.
            let (vertical, lateral) = wire.modes.split_at_mut(wire.vertical_groups);
            let (from, sideways) = old.modes.split_at(old.vertical_groups);
            let pairs = vertical.iter_mut().zip(from);
            for (m, old) in pairs.chain(lateral.iter_mut().zip(sideways)) {
                for j in 0..4 {
                    // A lane above the limit no longer moves.
                    if m.inverse_omega[j] != 0. {
                        m.q[j] = old.q[j];
                        m.v[j] = old.v[j];
                    }
                }
            }
        }
        for (end, old) in self
            .duplex
            .iter_mut()
            .flatten()
            .zip(old.duplex.iter().flatten())
        {
            end.q = old.q;
            end.v = old.v;
        }
        for (bearing, old) in [(&mut self.pins, &old.pins), (&mut self.capo, &old.capo)] {
            bearing.force = old.force;
            bearing.relaxed = old.relaxed;
        }
        std::mem::swap(&mut self.action, &mut old.action);
        std::mem::swap(&mut self.key, &mut old.key);
        std::mem::swap(&mut self.damper, &mut old.damper);
        self.pull = old.pull;
        self.held = old.held;
        self.captured = old.captured;
        self.full = old.full;
        self.quiet_steps = old.quiet_steps;
        self.seated_steps = old.seated_steps;
    }

    /// Visible travel of the key, the damper head and the hammer, each from
    /// 0 at rest to 1. The top keys have no damper.
    pub fn motion(&self) -> [f32; 3] {
        // A sleeping action carries no position of its own.
        let hammer = if self.full {
            (self.action.hammer_x / 0.046 + 1.).clamp(0., 1.)
        } else {
            0.
        };
        let damper = if self.undamped {
            0.
        } else {
            self.damper.travel()
        };
        [(self.action.key_x / 0.01).clamp(0., 1.), damper, hammer]
    }

    pub fn clear(&mut self) {
        self.pins.clear();
        self.capo.clear();
        for end in self.duplex.iter_mut().flatten() {
            end.q = [0.; 4];
            end.v = [0.; 4];
        }
        self.damp();
    }

    fn damp(&mut self) {
        for wire in &mut self.wires {
            wire.clear();
        }
        self.pull = 0.;
        self.held = false;
        self.captured = false;
        self.action = Action::default();
        self.key.clear();
        self.full = false;
        self.damper.settle(0.);
        self.quiet_steps = 0;
        self.seated_steps = 0;
    }

    // Individual unilateral contacts share the same moving hammer. Estimate
    // compression at mid-step, accounting for displacement during the impulse.
    fn strike(&mut self, felt: f32) -> [f32; 3] {
        let mut impulses = [0.; 3];
        let (mut work, mut kinetic) = (0., 0.);
        let a = &mut self.action;
        let rigid = 1000. / self.scale.hammer_g;
        let mut inv_h = rigid;
        let mut tip = a.hammer_x;
        let mut speed = a.speed;
        for mode in &a.bending {
            inv_h += mode.inv_mass;
            tip += mode.q / mode.omega;
            speed += mode.v;
        }
        let count = self.scale.count;
        let felt = felt + (1. - felt).max(0.) * self.scale.dense_fraction;
        let share = (felt / count as f32) * if a.shifted { 0.69 } else { 1. };
        // Voicing below the midpoint loosens the outer wool. Give it
        // more travel before the dense backing takes the load. With
        // fixed depth the softest heads bottomed out on ordinary hits.
        let hardness = felt.sqrt();
        let loft = (1. - hardness).max(0.);
        let face = Felt {
            fibre: self.scale.fibre_stiffness * (0.25 + 0.75 * hardness - 0.60 * loft)
                / count as f32
                * if a.shifted { 0.70 } else { 1. },
            nap: 0.055 * (self.scale.hammer_g / 9.).powi(2),
            surface: self.scale.surface * (0.76 + 0.24 * hardness - 0.25 * loft) / count as f32,
            quadratic: self.scale.quadratic * share,
            cubic: self.scale.cubic * share,
            quartic: self.scale.quartic * share,
            inner: self.scale.inner_stiffness * share,
            depth: self.scale.felt_depth * (1. + 1.45 * loft),
        };
        let mut contacts = [Contact::default(); 3];
        let struck = count - usize::from(a.shifted && count > 1);
        // The pad has an instantaneous compliance and a slower creep
        // component. The latter retains a small indentation on rebound.
        let shared = 0.78 / 3000. + 250. * DT * DT * inv_h;
        for (i, wire) in self.wires[..struck].iter_mut().enumerate() {
            let (x, v, inv_mass) = wire.at_hammer(a.contact_area[i]);
            let relative = speed - v;
            let gap = (tip - x - wire.clearance + relative * DT * 0.5) * 1000.
                - 0.22 * a.pad_load / 3000.;
            contacts[i] = Contact {
                speed: relative,
                inv_mass,
                gap,
                compression: gap.max(0.),
                ..Default::default()
            };
        }
        // Fast recovery at the felt surface and slower relaxation in
        // the fibre network below it. Only past loads enter the solve.
        let memory = std::array::from_fn(|i| {
            0.25 * a.stress[i] + 0.22 * a.backing[i] + face.fibre * a.fibre[i]
        });
        face.solve(&mut contacts[..struck], &memory, shared);
        for (i, c) in contacts.iter().enumerate() {
            let (elastic, _) = face.load(c.compression);
            a.fibre[i] += fibre_rate() * (fibre_contact(c.compression).0 - a.fibre[i]);
            a.stress[i] += self.scale.relaxation * (elastic - a.stress[i]);
            a.backing[i] += BACKING_RATE * (elastic - a.backing[i]);
            // The head curvature still sets the width at a given compression.
            a.contact_area[i] = (c.compression / (self.scale.felt_depth * 1.5)).min(1.);
            impulses[i] = DT * c.force;
            work += impulses[i] * c.speed;
            kinetic += 0.5 * c.inv_mass * impulses[i].powi(2);
        }
        let total = impulses.iter().sum::<f32>();
        kinetic += 0.5 * inv_h * total * total;
        // A finite step must not create energy, even at very high stiffness
        // or on a rapid restrike. Scaling impulses by u changes mechanical
        // energy by kinetic*u² - work*u. The felt can give back at most
        // the work previously put into compressing it during this contact.
        if total == 0. {
            a.felt_energy = 0.;
        } else if kinetic - work > a.felt_energy && kinetic > 0. {
            let root = (work * work + 4. * kinetic * a.felt_energy).sqrt();
            let u = ((work + root) / (2. * kinetic)).clamp(0., 1.);
            for impulse in &mut impulses {
                *impulse *= u;
            }
            a.felt_energy = 0.;
        } else {
            a.felt_energy += work - kinetic;
        }
        let accepted = impulses.iter().sum::<f32>();
        a.pad_load += 0.090 * (accepted / DT - a.pad_load);
        let prev = a.speed;
        a.speed -= rigid * accepted + 9.81 * DT;
        a.hammer_x += 0.5 * (a.speed + prev) * DT;
        if a.hammer_x < -0.002 && a.speed < 0. {
            a.active = false; // hand off to the roller and backcheck
        }
        impulses
    }

    pub fn step(&mut self, ends: [f32; 3], pedal: f32, felt: f32) -> Loads {
        let [bridge, frame, side] = ends;
        // All wires in this unison and its duplex share a local load
        // in addition to motion at their position on the two bridges.
        let bridge = bridge + self.pins.velocity();
        let frame = frame + self.capo.velocity();
        let mut tail = 0.;
        let mut cap = 0.;
        for [rear, front] in &mut self.duplex {
            tail += rear.step(bridge);
            cap += front.step(frame);
        }
        self.capo.force = cap;
        self.pins.force = tail;
        self.pull = 0.;
        let loss = if self.held || self.captured || self.undamped {
            [[0.; 2]; 3]
        } else {
            let key_lift = ((self.action.key_x - 0.0035) / 0.004).clamp(0., 1.);
            let idle = || Loads {
                bridge: tail,
                bearing: cap,
                duplex: cap,
                ..Loads::default()
            };
            let lift = pedal.max(key_lift);
            let Some(load) = self.damper.step(lift, &mut self.wires, self.full) else {
                return idle();
            };
            // Retire only fully seated dampers after at least 100 dB of
            // distributed loss, leaving a half-pedaled free tail intact.
            if self.damper.can_rest(lift) && load[..self.wires.len()].iter().all(|&x| x > 0.97) {
                self.quiet_steps += 1;
                // Pedaling interrupts damping but does not reverse loss
                // since the last strike. Require another uninterrupted
                // 150 ms of contact for motion picked up during a lift.
                // Unstruck wires still use only the current contact.
                let loss = if self.full {
                    self.seated_steps = self.seated_steps.saturating_add(1);
                    self.seated_steps as f32 * self.damper.shear
                } else {
                    self.quiet_steps as f32
                };
                const FINAL_CONTACT: u32 = (crate::RATE * 150 / 1000) as u32;
                if self.quiet_steps >= FINAL_CONTACT && loss * self.mute > 21. {
                    self.damp();
                    return idle();
                }
            } else {
                self.quiet_steps = 0;
            }
            load.map(|x| self.damper.loss(x, self.mute))
        };

        let a = &mut self.action;
        if a.key_speed != 0. {
            a.key_x += a.key_speed * DT;
            if a.key_x >= 0.010 || a.key_x <= 0. {
                a.key_x = a.key_x.clamp(0., 0.01);
                // Key momentum enters a cushioned stop. Returning
                // keys hit a softer rest with a shorter effective lever.
                a.stop_rate = 0.048 + 0.065 * a.key_speed.max(0.).powi(2);
                if a.key_speed < 0. {
                    a.stop += 0.25 * a.key_speed;
                } else {
                    // The key stops against the punching before the
                    // compliant fingertip has shed its momentum.
                    a.stop += 0.82 * a.key_speed;
                    a.finger_speed += 0.18 * a.key_speed;
                }
                a.key_speed = 0.;
            }
        }
        // Two equal poles give the felt stop a finite rise and decay.
        let transfer = 0.018 * a.finger_speed;
        a.finger_speed -= transfer;
        a.finger_load += transfer - 0.018 * a.finger_load;
        a.stop += 0.018 * a.finger_load;
        let stop = a.stop_rate * a.stop;
        a.stop -= stop;
        a.impact += stop - a.stop_rate * a.impact;
        if self.full && (!a.active || a.travel > 0.) {
            // Recover even when the hammer is out of reach of the wire.
            a.pad_load *= 0.91;
            for x in &mut a.fibre {
                *x *= 1. - fibre_rate();
            }
            for (stress, backing) in a.stress.iter_mut().zip(&mut a.backing) {
                *stress *= 1. - self.scale.relaxation;
                *backing *= 1. - BACKING_RATE;
            }
            if !a.active {
                a.return_stroke(self.scale.hammer_g);
            } else {
                a.travel -= a.speed * DT;
                if a.travel <= 0. {
                    // Do not preload the crown on an already moving wire.
                    let flex = a.bending.iter().map(|b| b.q / b.omega).sum::<f32>();
                    for wire in &mut self.wires {
                        a.hammer_x = a.hammer_x.min(wire.at_hammer(0.).0 - flex);
                    }
                }
            }
        }
        let transfer = 0.036 * a.catch_speed;
        a.catch_speed -= transfer;
        a.catch_load += transfer - 0.036 * a.catch_load;
        let key = self.key.step(stop, transfer, a.checked);
        let ends = [bridge + self.neighbours, frame, side];
        let mut loads = Loads::default();
        let mut collect = |[end, front, axial, cross]: [f32; 4]| {
            loads.bridge += end;
            loads.bearing += front;
            loads.tension += axial;
            loads.lateral += cross;
        };
        let mut impulse = 0.;
        if a.active && a.travel <= 0. {
            let impulses = self.strike(felt);
            impulse = impulses.iter().sum();
            for ((wire, hit), loss) in self.wires.iter_mut().zip(impulses).zip(loss) {
                collect(wire.advance::<true>(ends, loss, hit, true));
            }
        } else {
            for (wire, loss) in self.wires.iter_mut().zip(loss) {
                collect(wire.advance::<false>(ends, loss, 0., self.full));
            }
        }
        // The same impulse used in the contact work bound drives both
        // bending modes. Their restoring accelerations also excite the rail.
        let a = &mut self.action;
        let mut flex = 0.;
        if self.full {
            let [low, high] = a.bending.each_mut().map(|mode| mode.step(impulse));
            flex = (low - 0.7 * high) * self.scale.hammer_g * 0.001;
        }
        let reaction = impulse / DT;
        a.shank += 0.13 * (reaction - a.shank);
        self.pull = loads.bridge;
        self.pins.force += loads.bridge;
        self.capo.force += loads.bearing;
        loads.duplex = cap;
        // Axial pull rocks less of the panel at the stiff treble
        // end. Only change its radiation, leaving the pitch response
        // to tension and the transverse bridge feedback intact.
        loads.tension *= 1. - 0.70 * self.treble;
        loads.key = key;
        loads.bridge += tail;
        loads.bearing += cap;
        // The front punching and backcheck drive the key frame.
        // The rear rail sees the shank through the compliant flange.
        // Compression of the joint depends on their relative motion.
        // Feeding the raw string reaction here bypasses both members
        // and makes the rail sound like a separate, percussive strike.
        let stop = 2.18 * a.impact * (a.stop_rate / 0.053) + 1.25 * a.catch_load;
        a.flange += 0.15 * (a.shank - a.flange);
        let rail = 0.015 * a.flange + 0.13 * (a.shank - a.flange) + 0.031 * flex;
        loads.rails = [stop, (1. + 1.4 * a.mount) * rail];
        // The case also receives some of the slower shank motion.
        // Leave the front stop and returning key on their own path.
        let shank = 0.013 * a.shank + 0.039 * flex;
        loads.action = self.scale.knock * 0.58 * (stop + (1. + 4.6 * a.mount) * shank);
        loads
    }
}

#[cfg(test)]
mod action_tests {
    use super::{Contact, DT, Felt, keyboard};
    use crate::{A0, Make};

    #[test]
    fn shared_pad_redistributes_load_and_cannot_pull_a_wire() {
        let felt = Felt {
            fibre: 0.,
            nap: 0.05,
            surface: 12.,
            quadratic: 28.,
            cubic: 120.,
            quartic: 700.,
            depth: 0.28,
            inner: 19000.,
        };
        let shared = 0.0003;
        let make = |gap| Contact {
            gap,
            inv_mass: 550.,
            compression: gap,
            ..Contact::default()
        };
        let mut single = [make(0.5)];
        let mut group = [make(0.5), make(0.4), make(0.01)];
        felt.solve(&mut single, &[0.; 3], shared);
        felt.solve(&mut group, &[0.; 3], shared);
        assert!(group[0].force < single[0].force);
        assert!(group[1].force > 0.);
        assert_eq!(group[2].force, 0.);
        let pad = shared * group.iter().map(|c| c.force).sum::<f32>();
        for c in group {
            let deflection = 250. * DT * DT * c.inv_mass * c.force;
            assert!((c.compression - (c.gap - pad - deflection).max(0.)).abs() < 1e-6);
            assert!((felt.load(c.compression).0 - c.force).abs() < 0.001);
        }
    }

    #[test]
    fn surface_load_develops_gradually_and_matches_the_contact_tangent() {
        let contact = super::fibre_contact;
        assert_eq!(contact(0.), (0., 0.));
        // In the first 20 microns only a small fraction of the groove
        // can support the blow. Beyond it the section progressively fills.
        assert!(contact(0.02).1 < 0.06);
        assert!(contact(0.5).1 > 0.75);
        let h = 0.0001;
        for x in [0.004, 0.02, 0.08, 0.23, 0.4, 0.7] {
            let slope = (contact(x + h).0 - contact(x - h).0) / (2. * h);
            assert!((slope - contact(x).1).abs() < 0.001);
        }
    }

    #[test]
    fn the_flange_attenuates_the_shank_pulse_at_the_rail() {
        let mut keys = keyboard(440., Make::Yamaha);
        for (note, velocity) in [(36, 90), (60, 48), (64, 82), (72, 112), (83, 92)] {
            let key = &mut keys[(note - A0) as usize];
            key.press(velocity, false);
            let (mut peak, mut rail) = (0_f32, 0_f32);
            for _ in 0..720 {
                let loads = key.step([0.; 3], 0., 1.);
                peak = peak.max(key.action.shank);
                rail = rail.max(loads.rails[1].abs());
            }
            assert!(
                (0.005..0.08).contains(&(rail / peak)),
                "{note}: {rail}/{peak}"
            );
        }
    }

    #[test]
    fn surface_fibres_resist_loading_then_relax_at_fixed_depth() {
        let mut keys = keyboard(440., Make::Yamaha);
        let key = &mut keys[(72 - A0) as usize];
        let mut face = Felt {
            fibre: key.scale.fibre_stiffness / 3.,
            nap: 0.05,
            surface: 2.,
            quadratic: 20.,
            cubic: 150.,
            quartic: 800.,
            depth: 0.4,
            inner: 22000.,
        };
        let force = |face: &Felt, gap: f32, history: f32| {
            let mut pad = [Contact {
                gap,
                compression: gap,
                ..Contact::default()
            }];
            face.solve(&mut pad, &[face.fibre * history, 0., 0.], 0.);
            pad[0].force
        };
        let x = 0.04;
        let first = force(&face, x, 0.);
        let mut history = 0.;
        for _ in 0..32 {
            history += super::fibre_rate() * (super::fibre_contact(x).0 - history);
        }
        let settled = force(&face, x, history);
        assert!(first > settled && settled > 0.);
        assert_eq!(force(&face, 0.001, history), 0.);
        face.fibre = 0.;
        assert!((settled - force(&face, x, 0.)).abs() < 1e-5);
    }

    #[test]
    fn felt_contact_shortens_with_touch_and_register() {
        let mut keys = keyboard(440., Make::Yamaha);
        let mut contact_ms = |note: u8, velocity| {
            let key = &mut keys[(note - A0) as usize];
            key.clear();
            key.press(velocity, false);
            let mut first = None;
            let mut last = 0;
            // Include brief separations as reflected waves cross the hammer.
            for i in 0..720 {
                key.step([0.; 3], 0., 1.);
                if key.action.contact_area.iter().any(|&area| area > 0.01) {
                    first.get_or_insert(i);
                    last = i;
                }
            }
            (last + 1 - first.unwrap()) as f32 * DT * 1000.
        };
        let [soft, medium, hard] = [45, 75, 120].map(|v| contact_ms(60, v));
        assert!(soft > medium && medium > hard);
        assert!((1.6..2.6).contains(&medium));
        assert!(contact_ms(36, 75) > medium);
        assert!(contact_ms(84, 75) < 0.6 * medium);
    }

    #[test]
    fn underfelt_recovers_more_slowly_and_resets_with_the_action() {
        let mut keys = keyboard(440., Make::Yamaha);
        let key = &mut keys[(69 - A0) as usize];
        key.press(95, false);
        for _ in 0..1200 {
            key.step([0.; 3], 0., 1.);
            if !key.action.active {
                break;
            }
        }
        assert!(!key.action.active);
        assert!(key.action.backing[0] > key.action.stress[0]);
        let last = key.action.backing[0];
        for _ in 0..48 {
            key.step([0.; 3], 0., 1.);
        }
        assert!((0.3..0.4).contains(&(key.action.backing[0] / last)));
        key.clear();
        assert_eq!(key.action.backing, [0.; 3]);
    }

    #[test]
    fn a_hard_blow_widens_the_patch_and_changes_its_effective_mass() {
        let mut keys = keyboard(440., Make::Yamaha);
        let key = &mut keys[(69 - A0) as usize];
        let [soft, hard] = [35, 120].map(|velocity| {
            key.clear();
            key.press(velocity, false);
            let mut area = 0_f32;
            for _ in 0..600 {
                key.step([0.; 3], 0., 1.);
                area = area.max(key.action.contact_area[0]);
            }
            area
        });
        assert!(hard > soft && soft > 0.);
        let wire = &mut key.wires[0];
        let narrow = wire.at_hammer(soft).2;
        let wide = wire.at_hammer(hard).2;
        assert!(wide < narrow);
    }

    #[test]
    fn partial_return_rearms_the_jack_and_preserves_shank_motion() {
        let mut keys = keyboard(440., Make::Yamaha);
        let key = &mut keys[(69 - A0) as usize];
        key.press(120, false);
        let initial = key.action.travel;
        for _ in 0..2400 {
            key.step([0.; 3], 0., 1.);
        }
        assert!(key.action.checked);
        assert_eq!(key.action.jack, 0.);
        key.release(64);
        for _ in 0..900 {
            key.step([0.; 3], 0., 1.);
        }
        assert!(!key.action.checked);
        assert!(key.action.jack > 0.9 && key.action.key_x > 0.);
        let flex = key.action.bending[0].v;
        assert_ne!(flex, 0.);
        key.press(120, false);
        assert_eq!(key.action.bending[0].v, flex);
        assert!(key.action.travel < initial);
        for _ in 0..2400 {
            key.step([0.; 3], 0., 1.);
        }
        assert!(key.action.checked);
    }
}

#[cfg(test)]
mod tests {
    use crate::{A0, Piano, RATE};

    #[test]
    fn pedal_lifts_preserve_prior_damping_but_a_new_strike_resets_it() {
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let key = &mut keys[(60 - A0) as usize];
        key.press(86, false);
        key.release(64);
        for _ in 0..RATE / 2 {
            key.step([0.; 3], 0., 1.);
        }
        let contact = key.seated_steps;
        assert!(contact > 0 && key.full);
        for _ in 0..RATE / 4 {
            key.step([0.; 3], 1., 1.);
        }
        assert_eq!(key.seated_steps, contact);
        assert_eq!(key.quiet_steps, 0);
        // A lift just before the loss threshold must leave a real tail.
        key.seated_steps = (21. / (key.mute * key.damper.shear)) as u32;
        for _ in 0..RATE / 8 {
            key.step([0.; 3], 0., 1.);
        }
        assert!(key.full);
        key.press(70, false);
        assert_eq!((key.seated_steps, key.quiet_steps), (0, 0));
    }

    #[test]
    fn tension_follows_energy_and_returns_to_nominal_pitch() {
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let wire = &mut keys[7].wires[0];
        let nominal = wire.modes[0].sin;
        wire.modes[0].v[0] = 1.;
        wire.retune();
        let hard = wire.modes[0].sin[0];
        wire.modes[0].v[0] = 0.5;
        wire.retune();
        let soft = wire.modes[0].sin[0];
        assert!(hard > soft && soft > nominal[0]);
        wire.clear();
        assert_eq!(wire.modes[0].sin, nominal);
    }

    #[test]
    fn contact_cannot_supply_more_energy_than_the_hammer() {
        // Isolate the action and strings from all external work at the
        // bridge. Include the actual potential energy as the hammer
        // rebounds to the moving lever or the 15 mm backcheck.
        for mut course in super::keyboard(440., crate::Make::Yamaha) {
            course.pins = super::Bearing::default();
            course.capo = super::Bearing::default();
            for (velocity, felt) in [(20, 0.21), (80, 1.), (127, 2.4)] {
                course.clear();
                course.press(velocity, false);
                let mass = course.scale.hammer_g * 0.001;
                let start_x = course.action.hammer_x;
                let initial = mass * 0.5 * course.action.speed.powi(2);
                for frame in 0..1200 {
                    course.step([0.; 3], 0., felt);
                    if frame % 8 != 0 {
                        continue;
                    }
                    let energy: f32 = course
                        .wires
                        .iter()
                        .map(|wire| {
                            wire.modes
                                .iter()
                                .map(|m| {
                                    (0..4).map(|i| m.q[i].powi(2) + m.v[i].powi(2)).sum::<f32>()
                                })
                                .sum::<f32>()
                                / (2. * wire.inv_mass)
                        })
                        .sum();
                    let hammer = mass
                        * (0.5 * course.action.speed.powi(2)
                            + 9.81 * (course.action.hammer_x - start_x));
                    let bending = course
                        .action
                        .bending
                        .iter()
                        .map(|b| (b.v * b.v + b.q * b.q) / (2. * b.inv_mass))
                        .sum::<f32>();
                    assert!(
                        energy + hammer + bending <= initial * 1.0001,
                        "{} Hz at {velocity}",
                        course.scale.hz
                    );
                }
            }
        }
    }

    #[test]
    fn sideways_flexure_separates_partials_without_detuning_the_unison() {
        let keys = super::keyboard(440., crate::Make::Yamaha);
        for key in keys {
            for wire in key.wires {
                let vertical = &wire.modes[0];
                let lateral = &wire.modes[wire.vertical_groups];
                let mut last = 0.;
                for j in 0..4 {
                    if lateral.inverse_omega[j] == 0. {
                        break;
                    }
                    let difference = vertical.inverse_omega[j] / lateral.inverse_omega[j] - 1.;
                    assert!(difference > last && difference < 0.005);
                    if j == 0 {
                        assert!(difference < 0.0004);
                    }
                    last = difference;
                }
            }
        }
    }

    #[test]
    fn scale_and_end_reactions_are_consistent() {
        let keys = super::keyboard(440., crate::Make::Yamaha);
        assert_eq!(keys.iter().map(|c| c.wires.len()).sum::<usize>(), 243);
        for c in &keys {
            let scale = &c.scale;
            let speed = 2. * scale.length * scale.hz / (1. + scale.inharmonicity()).sqrt();
            let density = scale.tension / speed.powi(2);
            let steel = 7860. * super::PI * (scale.core_mm * 0.0005).powi(2);
            if scale.wound {
                assert!(density > steel);
            } else {
                assert!((density / steel - 1.).abs() < 1e-5);
            }
        }
        let mut wire = super::Wire::new(&keys[40].scale, 0., 0.);
        for i in 0..4 {
            wire.clear();
            wire.modes[0].q[i] = 0.001;
            let [bridge, bearing, _, _] = wire.advance::<false>([0.; 3], [0.; 2], 0., false);
            assert_eq!(bridge.signum() == bearing.signum(), i % 2 == 0);
        }
    }

    #[test]
    fn short_segments_respond_to_their_own_end_even_with_the_damper_down() {
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let key = &mut keys[(79 - A0) as usize];
        assert_eq!(key.duplex.len(), 3);
        for side in 0..2 {
            key.clear();
            let mut speed = [0., 0.];
            speed[side] = 0.001;
            key.step([speed[0], speed[1], 0.], 0., 1.);
            for segment in &key.duplex {
                assert_ne!(segment[side].q[0], 0.);
                assert_ne!(segment[side].q[1], 0.);
                assert_eq!(segment[1 - side].q, [0.; 4]);
            }
            let load = key.step([0.; 3], 0., 1.);
            assert_ne!([load.bridge, load.bearing][side], 0.);
            key.clear();
            assert_eq!(key.step([0.; 3], 0., 1.), super::Loads::default());
        }
    }

    #[test]
    fn bridge_pins_release_their_stored_displacement_after_unloading() {
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let key = &mut keys[(69 - A0) as usize];
        let pin = &mut key.pins;
        pin.force = 1.;
        let mut distance = 0.;
        for _ in 0..48 {
            distance += (pin.velocity() - pin.mobility) * super::DT;
        }
        assert!((distance / (3e-8 * key.scale.length / 0.405) - 1.).abs() < 1e-5);
        pin.force = 0.;
        for _ in 0..48 {
            distance += pin.velocity() * super::DT;
        }
        assert!(distance.abs() < 1e-12);
        pin.force = 1.;
        pin.velocity();
        pin.clear();
        assert_eq!(pin.velocity(), 0.);
    }

    #[test]
    fn a_flexible_front_bearing_transfers_a_blow_to_the_short_segments() {
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let key = &mut keys[(79 - A0) as usize];
        let [flexible, rigid] = [key.capo.flex, 0.].map(|flex| {
            key.clear();
            key.capo.flex = flex;
            key.press(100, false);
            let mut energy = 0.;
            for _ in 0..4800 {
                energy += key.step([0.; 3], 0., 1.).duplex.powi(2);
            }
            energy
        });
        assert!(flexible > 2. * rigid && rigid > 0.);
    }

    #[test]
    fn axial_force_includes_pairs_across_modal_groups() {
        // Put the two slopes on opposite sides of a four-lane boundary.
        // The difference term then excites exactly the selected mode.
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let wire = &mut keys[0].wires[0];
        assert_eq!(wire.longitudinal.len(), 4);
        for distance in 1..=4 {
            wire.clear();
            wire.modes[0].q[3] = 0.4;
            wire.modes[1].q[distance - 1] = -0.3;
            let x = 0.4 * wire.slopes[0][3];
            let y = -0.3 * wire.slopes[1][distance - 1];
            // Isolate the one-way projection from internal resonance.
            for mode in &mut wire.longitudinal {
                mode.pair = None;
            }
            let mode = &wire.longitudinal[distance - 1];
            let expected =
                wire.axial_gain * (x * x + y * y) + mode.pickup * mode.cos * (0.5 * x * y);
            let actual = wire.extension_force();
            assert!(
                (actual - expected).abs() < 1e-5 * expected.abs(),
                "distance {distance}"
            );
        }
    }

    #[test]
    fn adjacent_partials_excite_the_first_axial_mode() {
        let mut keys = super::keyboard(440., crate::Make::Yamaha);
        let wire = &mut keys[0].wires[0];
        wire.modes[0].q[0] = 1.;
        wire.extension_force();
        assert_eq!(wire.longitudinal[0].velocity, 0.);
        assert_ne!(wire.longitudinal[1].velocity, 0.);
        wire.modes[0].q[1] = 1.;
        wire.extension_force();
        assert_ne!(wire.longitudinal[0].velocity, 0.);
        wire.modes[0].q = [0.; 4];
        assert_ne!(wire.extension_force(), 0.);
        wire.clear();
        assert_eq!(wire.extension_force(), 0.);
    }

    #[test]
    fn the_scale_follows_equal_temperament_and_lowers_the_bass_slightly() {
        for a4 in [415., 440., 466.] {
            let keys = super::keyboard(a4, crate::Make::Yamaha);
            for (note, key) in (A0..).zip(&keys) {
                let hz = a4 * ((note as f32 - 69.) / 12.).exp2();
                let cents = 1200. * (key.scale.hz / hz).log2();
                if note >= 62 {
                    assert!(cents.abs() < 0.01);
                } else {
                    assert!((-9.01..0.).contains(&cents), "{note}: {cents}");
                }
            }
        }
    }

    #[test]
    fn retuning_glides_a_ringing_string_and_keeps_the_key_down() {
        let mut piano = Piano::new();
        piano.note_on(57, 90);
        let mut before = vec![[0.; 2]; RATE / 2];
        piano.render(&mut before);
        let mut strings = crate::Strings::tuned(466., crate::Make::Yamaha);
        piano.restring(&mut strings);
        assert!(piano.courses[(57 - A0) as usize].held);
        let mut after = vec![[0.; 2]; RATE / 2];
        piano.render(&mut after);
        let step = |x: &[[f32; 2]]| {
            x.windows(2)
                .map(|w| (w[1][0] - w[0][0]).abs())
                .fold(0., f32::max)
        };
        // Neither a click nor a gap at the transition.
        assert!(step(&after[..200]) < 2. * step(&before[RATE / 4..]));
        let power = |x: &[[f32; 2]]| x.iter().map(|s| s[0] * s[0]).sum::<f32>();
        let ratio = power(&after[..RATE / 10]) / power(&before[RATE * 4 / 10..]);
        assert!((0.3..1.5).contains(&ratio), "{ratio}");
        let tone = |hz: f32| {
            let (mut re, mut im) = (0., 0.);
            for (i, s) in after.iter().enumerate() {
                let (b, a) = (std::f32::consts::TAU * hz * i as f32 * crate::DT).sin_cos();
                re += s[0] * a;
                im += s[0] * b;
            }
            re * re + im * im
        };
        assert!(tone(233.) > 10. * tone(220.));
    }

    #[test]
    fn unstruck_open_strings_pick_up_energy_through_the_bridge() {
        let mut piano = Piano::new();
        piano.pedal(64, 127);
        piano.note_on(48, 92);
        piano.render(&mut vec![[0.; 2]; RATE / 4]);
        let energy = |note: u8| {
            let course = &piano.courses[(note - A0) as usize];
            assert!(!course.held && !course.full);
            course
                .wires
                .iter()
                .map(|w| {
                    let m = &w.modes[0];
                    (m.q[0] * m.q[0] + m.v[0] * m.v[0]) / (2. * w.inv_mass)
                })
                .sum::<f32>()
        };
        // C4 resonates with the second partial of C3 more than its neighbor.
        assert!(energy(60) > 1e-10);
        assert!(energy(60) > 10. * energy(61));
    }
}
