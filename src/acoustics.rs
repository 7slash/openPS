//! Shared bridge mobility, plate modes and acoustic radiation.
mod keybed;
mod surface;

use super::{DT, Make, Position, RATE};
use std::f32::consts::{PI, TAU};
use surface::Surface;

// Coordinates on an effective 1.31 x 1.90 m vibrating panel, in metres
// from its centre. +x points towards the treble, +y towards the tail.
// The short bridge crosses over the lower end of the long bridge.
const BRIDGE: [[f32; 2]; 8] = [
    [-0.22, 0.72],
    [-0.04, 0.33],
    [-0.48, 0.46],
    [-0.28, 0.06],
    [-0.04, -0.28],
    [0.18, -0.48],
    [0.38, -0.60],
    [0.54, -0.69],
];
pub(super) type Field = [f32; BRIDGE.len()];

// The interpolation is its own transpose on the way back. Power
// F*velocity at the string equals the sum of powers at the two ports.
pub(super) struct Contact {
    first: usize,
    weights: [f32; 2],
}

impl Contact {
    pub fn new(note: u8, low: u8, leverage: f32) -> Self {
        let x = if note <= 40 {
            (note - low) as f32 / (40 - low) as f32
        } else {
            2. + 5. * (note - 41) as f32 / 67.
        };
        let first = if note <= 40 { 0 } else { (x as usize).min(6) };
        let t = x - first as f32;
        Self {
            first,
            weights: [leverage * (1. - t), leverage * t],
        }
    }

    pub fn sample(&self, field: &Field) -> f32 {
        let [a, b] = self.weights;
        a * field[self.first] + b * field[self.first + 1]
    }

    pub fn drive(&self, field: &mut Field, force: f32) {
        field[self.first] += self.weights[0] * force;
        field[self.first + 1] += self.weights[1] * force;
    }
}

struct Resonance<const N: usize> {
    q: f32,
    v: f32,
    cos: f32,
    sin: f32,
    drive: f32,
    shape: [f32; N],
    radiation: [f32; 2],
}

impl<const N: usize> Resonance<N> {
    fn step(&mut self, radiation: &mut [f32; 2]) {
        let (q, v) = (self.q, self.v);
        self.v = self.cos * v - self.sin * q;
        self.q = self.cos * q + self.sin * v;
        radiation[0] += self.radiation[0] * self.v;
        radiation[1] += self.radiation[1] * self.v;
    }
}

const CASE_MODES: usize = 32;

pub(super) struct Radiation {
    panel: [f32; 2],
    regions: Field,
    pub(super) case: [f32; 2],
    frame: [f32; 2],
}

// Velocity response of a damped mass on a spring, discretized with
// the bilinear transform. Unit peak admittance, zero at DC and Nyquist.
struct Band<const N: usize = 2> {
    b: f32,
    a1: f32,
    a2: f32,
    z1: [f32; N],
    z2: [f32; N],
}

impl<const N: usize> Band<N> {
    fn new(hz: f32, q: f32) -> Self {
        let k = (PI * hz * DT).tan();
        let norm = 1. / (1. + k / q + k * k);
        Self {
            b: k / q * norm,
            a1: 2. * (k * k - 1.) * norm,
            a2: (1. - k / q + k * k) * norm,
            z1: [0.; N],
            z2: [0.; N],
        }
    }

    fn step(&mut self, i: usize, force: f32) -> f32 {
        let v = self.b * force + self.z1[i];
        self.z1[i] = self.z2[i] - self.a1 * v;
        self.z2[i] = -self.b * force - self.a2 * v;
        v
    }
}

// A wave confined between two ribs can still travel along them and
// reflect at the rim. Resolve the first transverse family into standing
// waves along that strip. The drive and return have identical signs at
// the bridge, even when the radiating part of the strip moves in reverse.
struct RibMode {
    velocity: Band<1>,
    bridge: f32,
    radiation: f32,
}

impl RibMode {
    fn new([x, y]: [f32; 2], cutoff: f32, order: usize, project: impl Fn(f32) -> f32) -> Self {
        // Approximate the narrowing of the board towards each end.
        // As in the global plate, the two bending terms combine with
        // a mixed term from twisting the wood.
        let length = 1.29 - 0.32 * y.abs();
        let n = order as f32;
        let along = 44. * (n / length).powi(2);
        let hz = (cutoff * cutoff + 0.98 * cutoff * along + along * along).sqrt();
        let phase = PI * n;
        let bridge = (phase * (0.5 + x / 1.31)).sin();
        // Sample both local motion and a patch closer to the middle.
        // Average over a finite area as the lobes get shorter.
        let inner = (phase * (0.5 + 0.67 * x / 1.31)).sin();
        Self {
            velocity: Band::new(hz, 54. / (1. + hz / 4100.)),
            bridge,
            radiation: project(hz) * (0.75 * bridge + 0.45 * inner) / (1. + (hz / 4800.).powi(2)),
        }
    }
}

// Broad bending bands shared by the bridge response and radiation.
const CROWN_HZ: f32 = 286.;
const BODY_HZ: f32 = 655.;
const MID_HZ: f32 = 1770.;
const HIGH_HZ: f32 = 4550.;

// Above the plate's transition region bending concentrates between
// adjacent ribs. Closer spacing raises the cutoff as inverse spacing
// squared. Two broad bands account for unresolved and leaking modes.
struct Bay {
    mobility: [f32; 2],
    projection: [f32; 5],
    bending: [Band<1>; 2],
    modes: [RibMode; 10],
    strip: surface::Strip,
    exposure: f32,
    pan: [f32; 2],
}

impl Bay {
    fn new(i: usize) -> Self {
        let span: f32 = [0.148, 0.139, 0.145, 0.132, 0.128, 0.122, 0.116, 0.111][i];
        let f = 1220. * (0.13 / span).powi(2);
        // Effective width seen along the radiation path. The crossed
        // strings screen the bass bridge. The short treble end of the
        // long bridge is confined by the rim.
        let across = [0.35, 0.35, 0.58, 0.67, 0.67, 0.67, 0.49, 0.25][i];
        // The central bays yield most freely. Less of the wide,
        // low-frequency motion is exposed as the bridge nears the rim.
        let (yielding, area) = match i {
            4 => (0.70, 1.),
            5 => (1., 0.25),
            _ => (0., 0.),
        };
        // The exposed middle of the long bridge also launches a
        // broad patch along the ribs. Integrate a Gaussian distribution
        // of path lengths at each mode's frequency. Long waves add
        // over the larger area. At short wavelengths only the compact
        // source under the bridge remains coherent.
        let along = |hz: f32| {
            if yielding > 0. {
                let phase = TAU * hz * (0.38 * span) / 343.;
                0.24 + 1.26 * (-0.5 * phase * phase).exp()
            } else {
                1.
            }
        };
        let angle = [0.30_f32, 0.46, 0.53, 0.66, 0.86, 1.02, 1.17, 1.30][i];
        Self {
            // Load the low bending bands where all the wires share
            // the same displacement. Residues in m/s per newton.
            mobility: [
                0.000_026 + 0.000_60 * yielding,
                0.000_048 + 0.000_40 * yielding,
            ],
            bending: [Band::new(f, 3.7), Band::new(f * 3.64, 2.3)],
            // A wider moving area projects both low bands. Including
            // the body with the crown keeps a distinct pitch above the
            // low thump on quiet strikes. Average the same share of the
            // transition band and keep the first transverse wave local.
            projection: [
                0.42 * area * along(CROWN_HZ),
                (1. + 0.20 * area) * along(BODY_HZ),
                1. + area * (along(MID_HZ) - 1.),
                along(HIGH_HZ),
                along(f * 3.64),
            ],
            modes: std::array::from_fn(|j| RibMode::new(BRIDGE[i], f, j + 1, along)),
            strip: surface::Strip::new(span * across),
            // The crossing bass strings and plate screen the far patches.
            exposure: (0.48 - 0.86 * BRIDGE[i][1]).clamp(0., 1.),
            pan: [angle.cos(), angle.sin()],
        }
    }

    fn resolve(&mut self, force: f32) -> (f32, f32) {
        let (mut motion, mut sound) = (0., 0.);
        for mode in &mut self.modes {
            let velocity = mode.velocity.step(0, mode.bridge * force);
            motion += velocity * mode.bridge;
            sound += velocity * mode.radiation;
        }
        (motion, sound)
    }
}

pub(super) struct Board {
    keybed: keybed::Keybed,
    local: [Band<8>; 5],
    bays: [Bay; 8],
    frame: [Band; 2],
    rocking: [Band; 3],
    shear: [Band; 3],
    pub side: [f32; 2],
    modes: Vec<Resonance<8>>,
    surface: Surface,
    pub front: [f32; 2],
    pub velocity: Field,
    case: Vec<Resonance<0>>,
    case_force: [f32; CASE_MODES],
    key_shapes: Vec<[f32; CASE_MODES]>,
}

impl Board {
    pub fn new(make: Make) -> Self {
        let traits = make.traits();
        let mut modes = Vec::new();
        let mut surface = Surface::new();
        // Orthotropic plate approximation. The effective spans are shorter
        // than the case. These bending coefficients and losses are estimates.
        let [a, b] = traits.panel;
        for m in 1..=24 {
            for n in 1..=20 {
                let x = m as f32 / a;
                let y = n as f32 / b;
                // Bending, effective in-plane tension from the crown
                // and a low-frequency restoring term from the rim.
                let f = traits.pitch
                    * ((40.32 * x * x).powi(2)
                        + (24.48 * y * y).powi(2)
                        + (42.84 * x * y).powi(2)
                        + 25.6_f32.powi(2) * (x * x + y * y)
                        + 50_f32.powi(2))
                    .sqrt();
                if f > 4550. {
                    continue;
                }
                let loss = traits.damping * (6.3 + 0.037 * f);
                let decay = (-loss * DT).exp();
                let (s, c) = (TAU * f * DT).sin_cos();
                let sample = |u: f32, v: f32| (PI * m as f32 * u).sin() * (PI * n as f32 * v).sin();
                let shape = BRIDGE.map(|[x, y]| sample(0.5 + y / a, 0.5 + x / b));
                // The listening positions sample other parts of the panel
                // than the bridge. Resolve a mix of local and spatially
                // averaged motion, with greater efficiency at short wavelengths.
                // Integrating the signed mode over a finite emitting
                // patch cancels adjacent lobes at short wavelengths.
                // Gaussian spatial average plus a smaller local term.
                let aperture = (-0.5 * (PI * 0.19).powi(2) * (x * x + y * y)).exp();
                let efficiency = 2.4 * (3100. + 8900. * f / (f + 690.)) * (0.34 + 0.66 * aperture);
                let radiation = [
                    efficiency * (0.27 * shape[2] + 0.73 * sample(0.63, 0.34)),
                    efficiency * (0.27 * shape[5] + 0.73 * sample(0.31, 0.67)),
                ];
                // Give each mode a mass independently of its decay rate.
                // The bridge spreads the load over a progressively
                // larger fraction of a wavelength at high frequency.
                let inverse_mass = 0.018 / (1. + (f / 850.).powf(1.68));
                surface.project(modes.len(), m, n, f, [a, b]);
                modes.push(Resonance {
                    q: 0.,
                    v: 0.,
                    cos: decay * c,
                    sin: decay * s,
                    drive: DT * inverse_mass,
                    shape,
                    radiation,
                });
            }
        }
        // Rim and case modes excited by the action. Effective masses,
        // resonances and pickups are estimates for a braced wood case.
        let mut case = Vec::new();
        for i in 1..=CASE_MODES {
            let k = i as f32;
            let f = 61. + 31. * k + 1.8 * k * k;
            let (s, c) = (TAU * f * DT).sin_cos();
            let loss = 43. + 0.07 * f;
            let decay = (-loss * DT).exp();
            let shape = [];
            let radiation = [(k * 1.77).sin(), (k * 1.86).sin()];
            case.push(Resonance {
                q: 0.,
                v: 0.,
                cos: c * decay,
                sin: s * decay,
                drive: 5016. * DT / (1. + (f / 690.).powi(2)),
                shape,
                radiation,
            });
        }
        // Project each key at its own position on the rail. Otherwise
        // simultaneous notes excite all cabinet modes in phase.
        let count = make.keys();
        let key_shapes = (0..count)
            .map(|key| {
                let x = 0.08 + 0.84 * (key as f32 + 0.5) / count as f32;
                std::array::from_fn(|i| (PI * x * (i + 1) as f32).sin())
            })
            .collect();
        Self {
            keybed: keybed::Keybed::new(count),
            bays: std::array::from_fn(Bay::new),
            local: [
                Band::new(CROWN_HZ, 1.24),
                Band::new(128., 1.075),
                Band::new(BODY_HZ, 1.05),
                Band::new(MID_HZ, 0.98),
                Band::new(HIGH_HZ, 0.96),
            ],
            shear: [
                Band::new(264., 1.4),
                Band::new(842., 0.9),
                Band::new(2860., 1.16),
            ],
            side: [0.; 2],
            rocking: [
                Band::new(485., 0.9),
                Band::new(1820., 0.82),
                Band::new(4120., 1.32),
            ],
            frame: [Band::new(1300., 1.1), Band::new(3420., 1.4)],
            key_shapes,
            case_force: [0.; CASE_MODES],
            case,
            modes,
            surface,
            front: [0.; 2],
            velocity: [0.; 8],
        }
    }

    pub fn clear(&mut self) {
        self.case_force.fill(0.);
        self.keybed.clear();
        self.surface.clear();
        self.velocity = [0.; 8];
        self.front = [0.; 2];
        self.side = [0.; 2];
        for b in &mut self.local {
            b.z1 = [0.; 8];
            b.z2 = [0.; 8];
        }
        for bay in &mut self.bays {
            bay.strip.clear();
            for mode in &mut bay.modes {
                mode.velocity.z1 = [0.];
                mode.velocity.z2 = [0.];
            }
            for b in &mut bay.bending {
                b.z1 = [0.];
                b.z2 = [0.];
            }
        }
        for b in self
            .frame
            .iter_mut()
            .chain(&mut self.shear)
            .chain(&mut self.rocking)
        {
            b.z1 = [0.; 2];
            b.z2 = [0.; 2];
        }
        for mode in &mut self.modes {
            mode.q = 0.;
            mode.v = 0.;
        }
        for mode in &mut self.case {
            mode.q = 0.;
            mode.v = 0.;
        }
    }

    pub fn excite_keybed(&mut self, key: usize, rails: [f32; 2]) {
        self.keybed.drive(key, rails);
    }

    pub fn excite_case(&mut self, key: usize, force: f32) {
        // Accumulate in a contiguous array. The modal mass only needs
        // to be applied once to the combined force for this frame.
        for (total, weight) in self.case_force.iter_mut().zip(&self.key_shapes[key]) {
            *total += force * weight;
        }
    }

    pub fn respond(
        &mut self,
        force: Field,
        knock: Field,
        bearing: [f32; 2],
        tension: [f32; 2],
        lateral: [f32; 2],
        duplex: [f32; 2],
    ) -> Radiation {
        // The residual conductance represents the many unresolved modes.
        // Sending velocity back through the same shape functions that
        // projected force couples unisons and different keys in both directions.
        let mut response = [0.; 8];
        let mut radiation = [0.; 2];
        let total: Field = std::array::from_fn(|i| force[i] + 0.85 * knock[i]);
        for m in &mut self.modes {
            let drive = m.shape.iter().zip(total).map(|(a, b)| a * b).sum::<f32>();
            m.v += m.drive * drive;
            m.step(&mut radiation);
            for (v, shape) in response.iter_mut().zip(m.shape) {
                *v += shape * m.v;
            }
        }
        // Blend the delayed whole-board pressure with local radiation.
        // The scale converts pascals to the relative pickup units here.
        for (out, pressure) in radiation.iter_mut().zip(self.surface.radiate(&self.modes)) {
            *out = 1.26 * (*out + 32. * pressure);
        }
        let mut case = self.keybed.radiate();
        let mut frame = [0.; 2];
        let mut regions = [0.; 8];
        let mut strips = [0.; 2];
        for (m, force) in self.case.iter_mut().zip(&mut self.case_force) {
            m.v += m.drive * std::mem::take(force);
            m.step(&mut case);
        }
        for (i, bay) in self.bays.iter_mut().enumerate() {
            let [crown, low, body, mid, high] = self.local.each_mut().map(|b| b.step(i, force[i]));
            let [first, second] = bay.bending.each_mut().map(|b| b.step(0, force[i]));
            let (motion, sound) = bay.resolve(force[i]);
            // All residues in the driving-point response are positive.
            // A rib resonance changes the load on the wire as well as
            // the sound projected towards the microphones. Transfer a
            // larger share of the load through the common plate, where
            // it can reach other courses, and less into a local loss.
            self.velocity[i] = 1.33 * response[i]
                + bay.mobility[0] * crown
                + 0.000_046 * force[i]
                + 0.000_090 * low
                + bay.mobility[1] * body
                + 0.000_040 * mid
                + 0.000_038 * high
                + 0.000_020 * first
                + 0.000_018 * second
                + 0.000_014 * motion;
            let open = bay.exposure;
            let rib = |overtone| 0.32 * first + 0.20 * overtone + (0.74 + 2.02 * open) * sound;
            // Inside the rim, the pickup also sees the concentrated
            // motion under the pins, before the wave spreads out.
            let driven = rib(second) + 3780. * response[i];
            let local = 1.10 * low
                + 0.69 * crown
                + 1.10 * body
                + 0.93 * mid
                + 1.07 * high
                + open * (0.51 * mid + 0.79 * high - 0.27 * body);
            let [wide, area, transition, short, overtone] = bay.projection;
            let (body, mid, high) = (area * body, transition * mid, short * high);
            let rib = rib(overtone * second);
            let diffuse = wide * crown
                + 1.50 * low
                + 0.78 * body
                + 1.02 * mid
                + 0.85 * high
                + open * (0.26 * mid + 0.59 * high - 0.08 * body);
            let [diffuse, local] = bay
                .strip
                .radiate([diffuse + 0.88 * rib, local + 0.88 * driven]);
            // Effective radiating aperture as seen from inside. The
            // bass bridge is set back under the crossing strings and
            // iron plate. The short treble end faces the open side.
            let aperture = [0.70, 0.48, 0.58, 0.84, 1., 1.12, 1.31, 1.40][i];
            regions[i] = 0.74 * aperture * (local + 0.12 * driven);
            for (out, pan) in strips.iter_mut().zip(bay.pan) {
                *out += 0.87 * pan * (diffuse + 0.12 * rib);
            }
        }
        for ch in 0..2 {
            // In-plane bending has smaller admittance and a different
            // radiation pattern from normal motion. Give the two sides
            // opposite polarity with some overlap across the panel.
            let [bass, center, top] = self.shear.each_mut().map(|b| b.step(ch, lateral[ch]));
            self.side[ch] = 0.000_028 * bass + 0.000_030 * center + 0.000_035 * top;
            let direct = 1.35 * (0.68 * bass + 0.84 * center + 0.94 * top);
            radiation[ch] += direct * if ch == 0 { 0.68 } else { -0.58 };
            radiation[1 - ch] += direct * 0.5;
            // Tension pulls along the strings and rocks the bridge.
            // Approximate the resulting radiation separately so it
            // cannot feed back as vertical motion at the string ends.
            let [twist, rib, cap] = self.rocking.each_mut().map(|b| b.step(ch, tension[ch]));
            radiation[ch] += 0.168 * twist + 0.546 * rib + 0.692 * cap;
            // Frame motion excites the front duplex and the speaking wire.
            let [crossbar, capo] = self.frame.each_mut().map(|b| b.step(ch, bearing[ch]));
            self.front[ch] = 0.000_037 * crossbar + 0.000_025 * capo;
            // The short spans also radiate near the capo. Use their
            // reaction as a separate acoustic source. Its gain affects
            // neither bearing mobility nor the speaking string.
            frame[ch] = 0.064 * crossbar + 0.032 * capo + 4.0 * duplex[ch];
        }
        let plate = self.surface.align(radiation);
        Radiation {
            panel: [plate[0] + strips[0], plate[1] + strips[1]],
            regions,
            case,
            frame,
        }
    }
}

#[cfg(test)]
mod bridge_tests {
    use super::*;

    #[test]
    fn bridge_interpolation_preserves_work_and_the_scale_break() {
        let velocity = [0.7, -0.2, 0.8, -0.5, 0.1, 0.9, -0.4, 0.3];
        for n in 21..=crate::HIGH {
            let pin = Contact::new(n, 21, 0.83);
            let force = -1.21;
            let mut field = [0.; 8];
            pin.drive(&mut field, force);
            if n <= 40 {
                assert_eq!(field[2..], [0.; 6]);
            } else {
                assert_eq!(field[..2], [0.; 2]);
            }
            let power = field.iter().zip(velocity).map(|(f, v)| f * v).sum::<f32>();
            assert!((force * pin.sample(&velocity) - power).abs() < 2e-7);
        }
    }

    #[test]
    fn rib_motion_absorbs_work_and_the_unforced_strips_decay() {
        for (i, _) in BRIDGE.iter().enumerate() {
            let mut bay = Bay::new(i);
            let mut work = 0.;
            let mut ring = 0.;
            let mut tail = 0.;
            for j in 0..RATE / 4 {
                let force = if j < 480 {
                    (TAU * (900. + 3. * j as f32) * j as f32 * DT).sin()
                } else {
                    0.
                };
                let (motion, sound) = bay.resolve(force);
                work += motion * force;
                if (480..960).contains(&j) {
                    ring += sound * sound;
                }
                if j >= RATE / 4 - 480 {
                    tail += sound * sound;
                }
            }
            assert!(work > 0. && ring > 1e-5, "missing response in bay {i}");
            assert!(tail < ring * 1e-8, "undamped resonance in bay {i}");
        }
    }

    #[test]
    fn an_impulse_propagates_reciprocally_between_bridges() {
        let impulse = |from: usize, to: usize| {
            let mut board = Board::new(crate::Make::Yamaha);
            let mut f = [0.; 8];
            f[from] = 1.;
            let mut out = Vec::new();
            for _ in 0..2048 {
                board.respond(f, [0.; 8], [0.; 2], [0.; 2], [0.; 2], [0.; 2]);
                out.push(board.velocity[to]);
                f[from] = 0.;
            }
            board.clear();
            board.respond(f, [0.; 8], [0.; 2], [0.; 2], [0.; 2], [0.; 2]);
            assert_eq!(board.velocity, [0.; 8]);
            out
        };
        let forward = impulse(1, 4);
        let reverse = impulse(4, 1);
        assert!(forward.iter().any(|v| v.abs() > 1e-8));
        assert!(
            forward
                .iter()
                .zip(reverse)
                .all(|(a, b)| (a - b).abs() < 1e-10)
        );
        assert_ne!(impulse(3, 3), impulse(5, 5));
    }
}

struct Delay {
    data: Vec<f32>,
    cursor: usize,
}

impl Delay {
    fn new(samples: usize) -> Self {
        Self {
            data: vec![0.; samples],
            cursor: 0,
        }
    }

    fn push(&mut self, x: f32) {
        self.data[self.cursor] = x;
        self.cursor += 1;
        if self.cursor == self.data.len() {
            self.cursor = 0;
        }
    }

    fn tap(&self, samples: usize) -> f32 {
        let offset = if self.cursor < samples {
            self.cursor + self.data.len()
        } else {
            self.cursor
        };
        self.data[offset - samples]
    }

    fn path(&self, metres: f32) -> f32 {
        let delay = metres * (RATE as f32 / 343.);
        let i = delay as usize;
        let u = delay - i as f32;
        self.tap(i) * (1. - u) + self.tap(i + 1) * u
    }

    // Fade between stationary images at the three lid positions so a
    // fast control change doesn't sweep the delay and bend the pitch.
    fn lid_image(&self, lid: f32, closed: f32, travel: f32) -> f32 {
        let middle = self.path(closed + 0.5 * travel);
        let end = self.path(if lid < 0.5 { closed } else { closed + travel });
        let blend = (2. * lid - 1.).abs();
        (1. - blend) * middle + blend * end
    }
}

// The direct paths belong to the instrument. Image sources approximate
// the six first reflections of a rectangular recital room. The late
// field has its own travel times and no feedback into the piano.
struct Image {
    source: usize,
    metres: f32,
    gain: f32,
}

// Half-spacing, distance along the piano and height above the floor.
const PLAYER: [f32; 3] = [0.09, -0.92, 1.27];
const STRINGS: [f32; 3] = [0.37, -0.11, 1.16];
const HALL: [f32; 3] = [0.11, -4.14, 1.4];
pub(super) const START: [f32; 2] = [0.9, -1.7];

fn panel_distances([x, y, z]: [f32; 3]) -> [f32; 2] {
    // Two broad emitting areas, centered about 42 cm either side of
    // the panel's midline. Their depths are averaged for direct sound.
    let depth = y.hypot(z - 0.91);
    [(0.42 - x).hypot(depth), (0.42 + x).hypot(depth)]
}

// Two halves of the key frame, below and in front of the soundboard.
// Effective source centres in metres. The fallboard screens the action
// from the bench. The inside pair has a more direct view of the rail.
struct ActionPickup {
    distance: [f32; 2],
    gain: [f32; 2],
}

impl ActionPickup {
    fn new([x, y, z]: [f32; 3], aperture: f32, cross: f32) -> Self {
        let depth = (y + 0.54).hypot(z - 0.79);
        let distance = [(0.32 - x).hypot(depth), (0.32 + x).hypot(depth)];
        Self {
            distance,
            gain: [
                aperture * (1. - cross) / distance[0],
                aperture * cross / distance[1],
            ],
        }
    }

    fn listen(&self, near: &Delay, far: &Delay) -> f32 {
        self.gain[0] * near.path(self.distance[0]) + self.gain[1] * far.path(self.distance[1])
    }
}

/// Limits of the free listening position in metres: across the piano, and
/// from the audience to beyond the tail. The keys are at about -0.6.
pub const ACROSS: [f32; 2] = [-4., 4.];
pub const ALONG: [f32; 2] = [-6., 3.];
// Ears of a seated listener.
const EARS: f32 = 0.09;
const EAR_HEIGHT: f32 = 1.27;

/// Two ears at any point of the room. The head faces the same way as the
/// player, so the bass stays on the left at the bench.
struct Ears {
    // Distance and gain of both halves of the panel and of the action.
    panel: [[(f32, f32); 2]; 2],
    action: [[(f32, f32); 2]; 2],
    distance: f32,
    spreading: f32,
    // Share of the field close to the strings.
    inside: f32,
    shadow: [f32; 2],
    state: [f32; 2],
}

impl Ears {
    fn new([x, y]: [f32; 2]) -> Self {
        let ear = |ch: usize| [x + if ch == 0 { -EARS } else { EARS }, y, EAR_HEIGHT];
        let from = |[a, b, c]: [f32; 3], [u, v, w]: [f32; 3]| (a - u).hypot(b - v).hypot(c - w);
        let head = [x, y, EAR_HEIGHT];
        // The open air spreads sound as 1/r. Part of the loss returns as
        // reflections from the floor and the lid.
        let spread = |r: f32| (1.04 / r.max(0.5)).powf(0.7);
        // The head shades the far ear. The ratio of the ears fits the
        // fixed pickups at the bench and in the hall.
        let paths = |source: [f32; 3], level: f32| {
            let side = (source[0] - x) / from(head, source);
            let turn = 3.2 * 0.35 * (side / 0.35).tanh();
            std::array::from_fn::<_, 2, _>(|ch| {
                let sign = if ch == 0 { -1. } else { 1. };
                let share = (sign * turn).exp() / (2. * turn.cosh());
                let metres = from(ear(ch), source).min(7.);
                (metres, level * share * spread(metres))
            })
        };
        let sources = |x: f32, y: f32, z: f32, level: f32| {
            let [bass, treble] = [paths([-x, y, z], level), paths([x, y, z], level)];
            // Own side first, as for the fixed pickups.
            [[bass[0], treble[0]], [treble[1], bass[1]]]
        };
        let distance = from(head, [0., 0., 0.91]).min(7.);
        // How far the head is from the strings, seen from above.
        let beside = (x.abs() - 0.62).max(0.);
        let beyond = (-0.3 - y).max(y - 1.5).max(0.);
        let inside = (-(beside.hypot(beyond) / 0.3).powi(2)).exp();
        // The raised lid stands on the bass side and screens it. From
        // behind the tail the rim covers a part of the board.
        let screen = ((-0.55 - x) / 0.9).clamp(0., 1.);
        let tail = 0.35 * ((y - 1.7) / 0.8).clamp(0., 1.);
        Self {
            panel: sources(0.42, 0., 0.91, 0.74),
            action: sources(0.32, -0.54, 0.79, 0.13),
            distance,
            spreading: spread(distance),
            inside,
            shadow: [screen, tail],
            state: [0.; 2],
        }
    }
}

fn images(receiver: [f32; 3]) -> [Image; 12] {
    std::array::from_fn(|i| {
        let source = i % 2;
        let mut point = [[-0.42, 0.035, 0.91], [0.42, -0.05, 0.91]][source];
        // (normal axis, plane in metres, signed pressure reflection)
        // The underside of the panel radiates with opposite polarity.
        let (axis, plane, reflection) = [
            (0, -5.6, 0.74),
            (0, 5.1, 0.78),
            (1, -8.3, 0.67),
            (1, 6.2, 0.72),
            (2, 0., -0.38),
            (2, 5.5, 0.69),
        ][i / 2];
        point[axis] = 2. * plane - point[axis];
        let metres = (0..3)
            .map(|k| (point[k] - receiver[k]).powi(2))
            .sum::<f32>()
            .sqrt();
        Image {
            source,
            metres,
            gain: 0.74 * reflection / metres,
        }
    })
}

const PATHS: [usize; 16] = [
    1601, 1789, 1867, 1999, 2131, 2269, 2341, 2473, 2579, 2689, 2851, 2971, 3089, 3253, 3319, 3469,
];

struct Wall {
    path: Delay,
    gain: f32,
    pole: f32,
    state: f32,
}

impl Wall {
    fn new(n: usize) -> Self {
        // Amplitude falls 60 dB in T seconds, independently of path
        // length. Match the one-pole loss at DC and at 6 kHz.
        let decay = |seconds: f32| 0.001_f32.powf(n as f32 * DT / seconds);
        let gain = decay(1.33);
        let ratio = decay(0.64) / gain;
        let h = (ratio.recip().powi(2) - 1.) / (2. * (1. - (TAU * 6000. * DT).cos()));
        let pole = 2. * h / (1. + 2. * h + (1. + 4. * h).sqrt());
        Self {
            path: Delay::new(n),
            gain,
            pole,
            state: 0.,
        }
    }
}

struct Room {
    // Bench, strings, hall, and two free places for a crossfade.
    images: [[[Image; 12]; 2]; 5],
    sources: [Delay; 2],
    walls: [Wall; 16],
}

impl Room {
    fn new() -> Self {
        let images = [PLAYER, STRINGS, HALL, PLAYER, PLAYER]
            .map(|[x, y, z]| [images([-x, y, z]), images([x, y, z])]);
        Self {
            images,
            sources: std::array::from_fn(|_| Delay::new(3072)),
            walls: PATHS.map(Wall::new),
        }
    }

    fn clear(&mut self) {
        for d in &mut self.sources {
            d.data.fill(0.);
        }
        for wall in &mut self.walls {
            wall.state = 0.;
            wall.path.data.fill(0.);
        }
    }

    fn scatter(x: &mut [f32; 16]) {
        // Normalized Hadamard junction. Each returning wave contributes
        // equally to every outgoing direction. Scattering conserves energy.
        for stride in [1, 2, 4, 8] {
            for pair in x.chunks_exact_mut(stride * 2) {
                for i in 0..stride {
                    let (a, b) = (pair[i], pair[i + stride]);
                    pair[i] = a + b;
                    pair[i + stride] = a - b;
                }
            }
        }
        for a in x {
            *a *= 0.25;
        }
    }

    fn step(&mut self, input: [f32; 2], mix: [f32; 5]) -> [f32; 2] {
        for (d, x) in self.sources.iter_mut().zip(input) {
            d.push(x);
        }
        let mut waves = [0.; 16];
        let mut late = [0.; 2];
        for (i, wall) in self.walls.iter_mut().enumerate() {
            let arrival = wall.path.data[wall.path.cursor];
            wall.state = wall.pole * wall.state + (1. - wall.pole) * arrival;
            waves[i] = wall.state * wall.gain;
            late[(i >> 1) & 1] += if i & 4 == 0 { wall.state } else { -wall.state };
        }
        Self::scatter(&mut waves);
        for (i, wall) in self.walls.iter_mut().enumerate() {
            let sign = if (i & 8) == 0 { 1. } else { -1. };
            wall.path.push(waves[i] + sign * input[i & 1] * 0.35355338);
        }

        let mut out = [0.; 2];
        for (p, weight) in mix.into_iter().enumerate() {
            if weight == 0. {
                continue;
            }
            for (ch, paths) in self.images[p].iter().enumerate() {
                let early = paths
                    .iter()
                    .map(|ray| self.sources[ray.source].path(ray.metres) * ray.gain)
                    .sum::<f32>();
                let diffuse = if p == 2 {
                    0.85 * late[ch] + 0.23 * late[1 - ch]
                } else {
                    late[ch]
                };
                out[ch] += weight * [1., 0.42, 1.85, 1.2, 1.2][p] * (early + 0.37 * diffuse);
            }
        }
        out
    }
}

// Bending waves reach remote parts of the panel with group delay
// approximately proportional to 1/sqrt(f). Approximate this smooth
// dispersion with first-order allpasses, avoiding periodic delay echoes.
struct PanelPath {
    poles: [f32; 24],
    memory: [f32; 24],
}

impl PanelPath {
    fn new(length: f32) -> Self {
        let poles = std::array::from_fn(|i| {
            let samples = length * (1.2 + 780. / (i as f32 + 1.9).powi(2));
            (samples - 1.) / (samples + 1.)
        });
        Self {
            poles,
            memory: [0.; 24],
        }
    }

    fn step(&mut self, mut wave: f32) -> f32 {
        for (&pole, memory) in self.poles.iter().zip(&mut self.memory) {
            let next = *memory - pole * wave;
            *memory = wave + pole * next;
            wave = next;
        }
        wave
    }
}

// Short bending-wave paths across the board and back from the ribs
// and rim. Resolve the delayed radiation of the plate independently
// of the exterior acoustic paths. The bridge load is in Board.
struct Span {
    travel: Delay,
    bending: PanelPath,
    loss: f32,
    pole: f32,
    state: f32,
    slow: f32,
}
struct Ribs([Span; 8]);

impl Ribs {
    fn new() -> Self {
        Self([90, 125, 185, 193, 276, 265, 309, 419].map(|samples| {
            let t = samples as f32 * DT;
            Span {
                travel: Delay::new(samples),
                bending: PanelPath::new(0.55 + 130. * t),
                loss: (-23. * t).exp(),
                pole: (-TAU * 4450. * DT * (0.005 / t).sqrt()).exp(),
                state: 0.,
                slow: 0.,
            }
        }))
    }
    fn clear(&mut self) {
        for path in &mut self.0 {
            path.travel.data.fill(0.);
            path.bending.memory.fill(0.);
            path.state = 0.;
            path.slow = 0.;
        }
    }
    fn step(&mut self, source: &Radiation) -> [f32; 2] {
        let mut waves = [0.; 8];
        for (span, w) in self.0.iter_mut().zip(&mut waves) {
            let arrival = span.bending.step(span.travel.data[span.travel.cursor]);
            span.state += (1. - span.pole) * (arrival - span.state);
            // Long wavelengths travel more slowly through the bending
            // path. Include their extra dissipation on the return trip.
            span.slow += 0.004 * (span.state - span.slow);
            *w = span.loss * (span.state - 0.36 * span.slow);
        }
        // Subtract twice the mean (Householder reflection), permute
        // the returns and reverse alternate edge groups. These operations
        // conserve energy. Only the path losses attenuate each circuit.
        let mean2 = 0.25 * waves.iter().sum::<f32>();
        let mut result = [0.; 2];
        for (i, span) in self.0.iter_mut().enumerate() {
            let edge = if i & 4 == 0 { 1. } else { -1. };
            let direction = if i & 2 == 0 { 1. } else { -1. };
            // Each rib sees its own bridge patch as well as the broad
            // panel motion. An impact on the case also reaches the panel
            // at its edge. Only the returning waves circulate again.
            let ch = i % 2;
            let patch = 0.45 * source.regions[i];
            let common = 0.395 * source.panel[ch] + 0.26 * source.case[ch];
            span.travel
                .push(edge * (waves[(i + 3) % 8] - mean2 + patch) + direction * common);
            result[i % 2] += edge * waves[i];
        }
        result
    }
}

// Two receivers above the board inside the closed lid. Coordinates share
// the bridge frame (metres). Effective opening angles and cavity dimensions
// are estimates, including the clearance between board and strings.
const INSIDE: [[f32; 3]; 2] = [[-0.24, 0.24, 0.16], [0.24, -0.41, 0.16]];
const LID_ANGLES: [f32; 3] = [0., 0.17, 0.58];
const HINGE: f32 = -0.72;
const CLEARANCE: f32 = 0.23;

struct Pickup {
    direct: f32,
    gain: f32,
    plane: f32,
    pole: f32,
    incident: f32,
    reflected: [(f32, f32); 3],
    edge: f32,
    shadow: f32,
}

impl Pickup {
    fn new([x, y]: [f32; 2], [u, v, h]: [f32; 3]) -> Self {
        let distance = |dx: f32, dz: f32| dx.hypot(v - y).hypot(dz);
        let direct = distance(u - x, h);
        // A radiating area spreads less rapidly than a point source in
        // the near field. Offset the inverse-distance law by the effective
        // aperture. High frequencies become directional off the normal.
        let spreading = |r: f32| 0.55 / r.hypot(0.37);
        let oblique = (u - x).hypot(v - y) / direct;
        let pole = (-TAU * DT * 2100. / oblique.max(0.1)).exp();
        // Mirror the emitting patch in the lid plane about the bass hinge.
        // Crossfade the three fixed paths when moving the lid so a held
        // note doesn't pitch-bend with the moving reflection.
        let reflected = LID_ANGLES.map(|angle| {
            let (s, c) = angle.sin_cos();
            let d = (x - HINGE) * s + CLEARANCE * c;
            let r = distance(u - (x - 2. * d * s), h - 2. * d * c);
            (r, 0.29 * spreading(r))
        });
        // Opposite-polarity radiation from below the panel bends around
        // the nearest edge. Minimize the broken path along each rim edge
        // by unfolding the receiver into the plane of the panel.
        let edge = |a: f32, b: f32, along: f32, end: f32| {
            along.hypot((a - end).abs() + (b - end).hypot(h))
        };
        let edge = edge(x, u, v - y, -0.68)
            .min(edge(x, u, v - y, 0.68))
            .min(edge(y, v, u - x, -0.96))
            .min(edge(y, v, u - x, 0.96));
        Self {
            direct,
            gain: spreading(direct),
            plane: spreading(direct).sqrt(),
            pole,
            incident: 0.,
            reflected,
            edge,
            shadow: 0.,
        }
    }

    fn receive(&mut self, wave: &Delay, index: usize, fade: f32) -> f32 {
        let direct = wave.path(self.direct);
        self.incident += (1. - self.pole) * (direct - self.incident);
        self.shadow += 0.055 * (wave.path(self.edge) - self.shadow);
        let image = |(d, g)| wave.path(d) * g;
        let a = image(self.reflected[index]);
        let b = image(self.reflected[index + 1]);
        self.gain * (0.65 * direct + 0.35 * self.incident) + a + fade * (b - a) - 0.16 * self.shadow
    }
}

// Low-order standing pressure waves in the shallow air volume. Approximate
// the wedge by a leaky box of mean height. A rigid boundary gives a pressure
// antinode, hence cosine shapes on both excitation and reception.
struct AirMode {
    drive: Field,
    listen: [f32; 2],
    states: [[f32; 4]; 3],
    p: f32,
    v: f32,
}

impl AirMode {
    fn new([nx, ny, nz]: [u8; 3]) -> Self {
        let kx = nx as f32 * PI / 1.36;
        let ky = ny as f32 * PI / 1.92;
        let shape = |[x, y]: [f32; 2]| (kx * (x + 0.68)).cos() * (ky * (y + 0.96)).cos();
        let states = LID_ANGLES.map(|angle| {
            let height = CLEARANCE - HINGE * angle.tan();
            let kz = nz as f32 * PI / height;
            let omega = 343. * kx.hypot(ky).hypot(kz);
            let (s, c) = (omega * DT).sin_cos();
            // Radiation through the aperture increases loss as it opens.
            let decay = (-(98. + 0.046 * omega + 1250. * angle.sin()) * DT).exp();
            // Normalize the cosine field by its squared integral.
            // Pressure = sqrt(air bulk modulus / modal volume) * p.
            let nodes = i32::from(nx != 0) + i32::from(ny != 0) + i32::from(nz != 0);
            let volume = height * 1.36 * 1.92 * 0.5_f32.powi(nodes);
            let scale = (1.20 * 343. * 343. / volume).sqrt();
            [c * decay, s * decay, scale, (kz * INSIDE[0][2]).cos()]
        });
        Self {
            drive: BRIDGE.map(shape),
            listen: INSIDE.map(|[x, y, _]| shape([x, y])),
            states,
            p: 0.,
            v: 0.,
        }
    }

    fn step(&mut self, velocity: &Field, load: &mut Field, index: usize, fade: f32) -> f32 {
        // Interpolate damped rotations. Their convex combination is also
        // contractive, including during fast changes of the lid control.
        let a = self.states[index];
        let b = self.states[index + 1];
        let [c, s, scale, output] = std::array::from_fn(|i| a[i] + fade * (b[i] - a[i]));
        // Only a fraction of each patch moves coherently with its bridge.
        // Use the same effective area to convert motion to volume flow
        // and acoustic pressure back to a reaction force in newtons.
        const AREA: f32 = 0.065;
        let flow = AREA
            * self
                .drive
                .iter()
                .zip(velocity)
                .map(|(x, y)| x * y)
                .sum::<f32>();
        let p = self.p;
        self.p = c * p + s * self.v + DT * scale * flow;
        self.v = c * self.v - s * p;
        let pressure = self.p * scale;
        for (f, shape) in load.iter_mut().zip(self.drive) {
            *f -= shape * (AREA * pressure);
        }
        output * pressure
    }
}

// Waves that return to the panel after reflection from the lid, rim and
// plate struts. The first image is handled by Pickup. These longer paths
// break up the specular reflection, particularly for short wavelengths.
// Feed each path from its own bridge region so notes illuminate the cavity
// differently even when the two microphones hear the same total power.
struct Scatter {
    path: [Delay; 8],
    low: Field,
    reflected: Field,
}

impl Scatter {
    fn new() -> Self {
        // Estimated broken paths in metres, including the trip to a mic.
        let lengths: Field = [2.83, 2.19, 3.32, 1.61, 2.57, 1.93, 1.39, 2.39];
        Self {
            path: lengths.map(|d| Delay::new((d * RATE as f32 / 343.).round() as usize)),
            low: [0.; 8],
            reflected: [0.; 8],
        }
    }

    fn clear(&mut self) {
        for path in &mut self.path {
            path.data.fill(0.);
        }
        self.low.fill(0.);
        self.reflected.fill(0.);
    }

    fn step(&mut self, regions: Field, lid: f32) -> [f32; 2] {
        let mut returning = [0.; 8];
        // A raised lid lets more sound escape at each bounce. Smooth
        // the high end once per pass to model absorption by the case.
        let reflect = 0.81 - 0.23 * lid;
        for (i, path) in self.path.iter().enumerate() {
            let pressure = path.data[path.cursor];
            self.reflected[i] += 0.64 * (pressure - self.reflected[i]);
            returning[i] = reflect * self.reflected[i];
        }
        // Lossless eight-way junction, followed by circulation to a
        // different part of the rim. The low modes already model the
        // coherent pressure field below the scattering region.
        let mean2 = 0.25 * returning.iter().sum::<f32>();
        let mut out = [0.; 2];
        for (i, path) in self.path.iter_mut().enumerate() {
            self.low[i] += 0.045 * (regions[i] - self.low[i]);
            let source = regions[i] - self.low[i];
            let next = returning[(i + 3) % 8] - mean2;
            path.push(source + next);
            // Each receiver favors waves from its side. The difference
            // component approximates the directional pickup pattern.
            out[i % 2] += returning[i] - 0.34 * returning[(i + 1) % 8];
        }
        out
    }
}

struct Interior {
    scatter: Scatter,
    patches: [(Delay, [Pickup; 2]); BRIDGE.len()],
    modes: [AirMode; 8],
    diffuse: [Delay; 2],
    pressure: [f32; 2],
}

impl Interior {
    fn new() -> Self {
        Self {
            scatter: Scatter::new(),
            patches: BRIDGE.map(|xy| {
                let mut pair = INSIDE.map(|mic| Pickup::new(xy, mic));
                // Sound directly above a broad moving panel approaches
                // a plane wave. Average over the aperture with gentler
                // spreading than the individual patch rays. Normalize
                // the receiver weights to avoid favoring one register.
                let norm = pair[0].plane.hypot(pair[1].plane);
                for mic in &mut pair {
                    mic.plane /= norm;
                }
                (Delay::new(512), pair)
            }),
            modes: [
                [1, 0, 0],
                [0, 1, 0],
                [1, 1, 0],
                [0, 2, 0],
                [2, 0, 0],
                [2, 1, 0],
                [0, 0, 1],
                [1, 0, 1],
            ]
            .map(AirMode::new),
            diffuse: std::array::from_fn(|_| Delay::new(256)),
            pressure: [0.; 2],
        }
    }

    fn clear(&mut self) {
        self.scatter.clear();
        self.pressure = [0.; 2];
        for (wave, pair) in &mut self.patches {
            wave.data.fill(0.);
            for receiver in pair {
                receiver.incident = 0.;
                receiver.shadow = 0.;
            }
        }
        for mode in &mut self.modes {
            mode.p = 0.;
            mode.v = 0.;
        }
        for d in &mut self.diffuse {
            d.data.fill(0.);
        }
    }

    fn couple(&mut self, velocity: &Field, load: &mut Field, lid: f32) {
        let index = usize::from(lid >= 0.5);
        let fade = 2. * lid - index as f32;
        self.pressure = [0.; 2];
        for mode in &mut self.modes {
            let x = mode.step(velocity, load, index, fade);
            for (p, gain) in self.pressure.iter_mut().zip(mode.listen) {
                *p += x * gain;
            }
        }
    }

    fn step(&mut self, regions: Field, lid: f32) -> ([f32; 2], [f32; 2]) {
        let index = usize::from(lid >= 0.5);
        let fade = 2. * lid - index as f32;
        let mut pressure = self.scatter.step(regions, lid).map(|x| 1.2 * x);
        let mut plane = [0.; 2];
        for ((wave, pair), x) in self.patches.iter_mut().zip(regions) {
            wave.push(x);
            for (ch, mic) in pair.iter_mut().enumerate() {
                pressure[ch] += mic.receive(wave, index, fade);
                plane[ch] += mic.plane * x;
            }
        }
        // Delay the modal field by one panel crossing. The direct rays
        // above account for the first arrivals at each pickup.
        for ch in 0..2 {
            self.diffuse[ch].push(self.pressure[ch]);
            pressure[ch] += 0.85 * self.diffuse[ch].path(1.58);
        }
        (pressure, plane)
    }
}

pub(super) struct Air {
    interior: Interior,
    ribs: Ribs,
    panel: [PanelPath; 2],
    close_panel: [PanelPath; 2],
    player_paths: [f32; 2],
    hall_paths: [f32; 2],
    body: [Delay; 2],
    local: [Delay; 2],
    frame: [Delay; 2],
    action: [Delay; 2],
    action_low: [f32; 2],
    action_pickups: [ActionPickup; 3],
    mix: [f32; 4],
    target: [f32; 4],
    // The free pickup moves by crossfading from one place to the next.
    ears: [Ears; 2],
    spot: [f32; 2],
    goal: [f32; 2],
    moved: f32,
    room: Room,
    room_active: bool,
    shaded: [f32; 2],
    air: [f32; 2],
    low: [f32; 2],
    slow: [f32; 2],
}

impl Air {
    pub fn couple(&mut self, velocity: &Field, load: &mut Field, lid: f32) {
        self.interior.couple(velocity, load, lid);
    }

    pub fn new() -> Self {
        Self {
            interior: Interior::new(),
            // Both broad areas move on the same plate. A large arbitrary
            // delay difference here cancels middle notes in the mono sum.
            panel: [1.32, 1.30].map(PanelPath::new),
            // Shorter spread to the close pair keeps the broad wave
            // from cancelling the local rays around the top of octave 5.
            close_panel: [0.57, 0.58].map(PanelPath::new),
            player_paths: panel_distances(PLAYER),
            hall_paths: panel_distances(HALL),
            ribs: Ribs::new(),
            body: std::array::from_fn(|_| Delay::new(2048)),
            local: std::array::from_fn(|_| Delay::new(2048)),
            frame: std::array::from_fn(|_| Delay::new(1024)),
            action: std::array::from_fn(|_| Delay::new(1024)),
            action_low: [0.; 2],
            action_pickups: [
                ActionPickup::new(PLAYER, 0.116, 0.26),
                ActionPickup::new(STRINGS, 0.205, 0.12),
                ActionPickup::new(HALL, 0.17, 0.44),
            ],
            mix: [1., 0., 0., 0.],
            target: [1., 0., 0., 0.],
            ears: [Ears::new(START), Ears::new(START)],
            spot: START,
            goal: START,
            moved: 1.,
            room: Room::new(),
            room_active: false,
            shaded: [0.; 2],
            air: [0.; 2],
            low: [0.; 2],
            slow: [0.; 2],
        }
    }

    pub fn clear(&mut self) {
        for delay in self
            .body
            .iter_mut()
            .chain(&mut self.local)
            .chain(&mut self.frame)
            .chain(&mut self.action)
        {
            delay.data.fill(0.);
        }
        self.mix = self.target;
        self.interior.clear();
        self.room.clear();
        self.room_active = false;
        self.ribs.clear();
        for path in self.panel.iter_mut().chain(&mut self.close_panel) {
            path.memory.fill(0.);
        }
        self.shaded = [0.; 2];
        self.action_low = [0.; 2];
        self.air = [0.; 2];
        self.low = [0.; 2];
        self.slow = [0.; 2];
    }

    pub fn listen(&mut self, position: Position, idle: bool) {
        self.target = match position {
            Position::Player => [1., 0., 0., 0.],
            Position::Strings => [0., 1., 0., 0.],
            Position::Hall => [0., 0., 1., 0.],
            Position::Free => [0., 0., 0., 1.],
        };
        if idle {
            self.mix = self.target;
        }
    }

    /// Move the free pickup. A sliding delay would bend the pitch, so fade
    /// between two fixed places within 25 ms and then take the next one.
    pub fn place(&mut self, [x, y]: [f32; 2]) {
        if x.is_finite() && y.is_finite() {
            self.goal = [x.clamp(ACROSS[0], ACROSS[1]), y.clamp(ALONG[0], ALONG[1])];
        }
        if self.moved >= 1. && self.goal != self.spot {
            self.spot = self.goal;
            let [x, y] = self.spot;
            self.ears.swap(0, 1);
            self.room.images.swap(3, 4);
            self.ears[1] = Ears::new(self.spot);
            self.ears[1].state = self.ears[0].state;
            self.room.images[4] = [-EARS, EARS].map(|side| images([x + side, y, EAR_HEIGHT]));
            self.moved = 0.;
        }
    }

    /// Share of the player's position in the current pickup. The free ears
    /// get a part of its width.
    pub fn bench(&self) -> f32 {
        self.mix[0] + 0.5 * self.mix[3]
    }

    pub fn radiate(&mut self, source: Radiation, lid: f32, room: f32) -> [f32; 2] {
        let mut stereo = [0.; 2];
        // Crossfade complete pickups. Moving a single delay tap while a
        // note rings would produce a glissando. Keep all paths warm.
        for (gain, target) in self.mix.iter_mut().zip(self.target) {
            *gain += (target - *gain) * 0.0016;
            if (*gain - target).abs() < 0.00002 {
                *gain = target;
            }
        }
        let [player, strings, hall, free] = self.mix;
        self.moved = (self.moved + 40. * DT).min(1.);
        let places = [free * (1. - self.moved), free * self.moved];
        let (inside, plane) = self.interior.step(source.regions, lid);
        let scattered = self.ribs.step(&source);
        for (ch, direct) in source.panel.into_iter().enumerate() {
            let x = 0.725 * direct + 0.27 * scattered[ch];
            // The lid screens the iron frame. The smaller wooden
            // action radiates inefficiently at long wavelengths, where
            // air from opposite faces can flow around its edges. Keep
            // this estimate out of the strings and the plate return.
            self.frame[ch].push((0.24 + 0.76 * lid) * source.frame[ch]);
            let wood = source.case[ch];
            self.action_low[ch] += 0.06 * (wood - self.action_low[ch]);
            self.action[ch].push(wood - 0.77 * self.action_low[ch]);
            // Radiation falls off below the first few bending modes.
            self.low[ch] += 0.011 * (x - self.low[ch]);
            let velocity = x - self.low[ch];
            self.slow[ch] += 0.19 * (velocity - self.slow[ch]);
            // Finite radiator: a velocity term and a band-limited
            // acceleration term model direct and far-field pressure.
            let pressure = 0.87 * velocity + 0.08 * (velocity - self.slow[ch]);
            // The interior pressure reaching the aperture also contributes
            // to the external pickups, filtered by the lid and the rim.
            let outgoing = 0.96 * pressure + (0.035 + 0.055 * lid) * inside[ch];
            // The lid shades the upper face. Some sound still escapes
            // from underneath and around the rim at every frequency.
            self.shaded[ch] += 0.083 * (outgoing - self.shaded[ch]);
            let transmitted = self.shaded[ch] * (0.76 + 0.24 * lid)
                + (outgoing - self.shaded[ch]) * (0.28 + 0.72 * lid);
            // The broad wavefront builds as bending spreads out from
            // the bridge. Local air rays and rim returns already carry
            // their own propagation delays. Keep those paths separate.
            let broad = self.close_panel[ch].step(0.83 * plane[ch] + 0.28 * pressure);
            self.local[ch].push(broad + 0.26 * scattered[ch]);
            // The finite emitting area softens the upper spectrum at a
            // distance. Keep its half-power point around 4 kHz so the
            // lid, hammer contact and string losses still set the attack.
            self.air[ch] += 0.40 * (transmitted - self.air[ch]);
            self.body[ch].push(self.panel[ch].step(self.air[ch]));
        }
        let mut room_drive = [0.; 2];
        for ch in 0..2 {
            let near = &self.body[ch];
            let far = &self.body[1 - ch];
            let frame = &self.frame[ch];
            let wood =
                |pickup: &ActionPickup| pickup.listen(&self.action[ch], &self.action[1 - ch]);
            let [bench_keys, inside_keys, hall_keys] = self.action_pickups.each_ref().map(wood);
            let side = ch as f32;
            // Effective path lengths in metres, including a lid image
            // source. Gains include aperture, distance and mic sensitivity.
            let panel = near.path(self.player_paths[0]);
            let lid_wave = near.lid_image(lid, 1.31, 0.56 - 0.13 * side);
            // The bridge also radiates around the rim toward the player.
            // Let the broad bridge wave arrive behind the direct panel
            // instead of concentrating that energy in a single lid image.
            // The length also decides where the two waves cancel. Here the
            // notches fall between the pitches of the top octave.
            let rim = self.local[ch].path(1.20);
            let bench = 0.64 * panel
                + (0.068 + 0.052 * lid) * rim
                + (0.045 + 0.015 * lid) * lid_wave
                + 0.08 * far.path(self.player_paths[1])
                + 0.56 * frame.path(0.72 + 0.04 * side)
                + bench_keys;
            // The interior field already includes travel times from each
            // bridge patch. Delay only the broader panel and case arrivals.
            // Both capsules are level above the broad plane. Putting
            // this coherent arrival at two different heights creates
            // comb filtering in mono. Patch rays retain their own delays.
            let distance = 0.17;
            let close = 0.126 * inside[ch]
                + 0.567 * self.local[ch].path(distance)
                + 0.038 * self.local[1 - ch].path(0.96)
                + 0.135 * near.path(0.63 + 0.046 * side)
                + 0.325 * frame.path(0.46)
                + inside_keys;
            // In the hall, the two ears receive nearly the same panel
            // wavefronts, with smaller interaural delays and more room.
            let distant = 0.47 * near.path(self.hall_paths[0])
                + 0.31 * far.path(self.hall_paths[1])
                + (0.065 + 0.11 * lid) * near.lid_image(lid, 4.52, 0.62 - 0.17 * side)
                + 0.16 * frame.path(4.63)
                + hall_keys;
            stereo[ch] = player * bench + strings * close + hall * distant;
            for (ears, weight) in self.ears.iter_mut().zip(places) {
                if weight == 0. {
                    continue;
                }
                let [own, other] = ears.panel[ch];
                let air = own.1 * near.path(own.0)
                    + other.1 * far.path(other.0)
                    + ears.spreading
                        * ((0.068 + 0.052 * lid) * self.local[ch].path(ears.distance + 0.16)
                            + (0.045 + 0.03 * lid)
                                * near.lid_image(lid, ears.distance + 0.27, 0.56 - 0.13 * side)
                            + 0.45 * frame.path(ears.distance));
                // Screened sound still bends around the edge at long
                // wavelengths, but loses its brilliance.
                let state = &mut ears.state[ch];
                *state += 0.13 * (air - *state);
                let shadow = (ears.shadow[0] * lid + ears.shadow[1]).min(1.);
                let air = air + 0.75 * shadow * (0.85 * *state - air);
                let [own, other] = ears.action[ch];
                let keys = own.1 * self.action[ch].path(own.0)
                    + other.1 * self.action[1 - ch].path(other.0);
                stereo[ch] += weight * ((1. - ears.inside) * (air + keys) + ears.inside * close);
            }
            // The room is excited by the instrument independent of the
            // pickup. Switching positions cannot erase or re-excite a tail.
            room_drive[ch] =
                self.body[ch].tap(1) + 0.31 * self.frame[ch].tap(1) + 0.18 * self.action[ch].tap(1);
        }
        if room == 0. {
            if self.room_active {
                self.room.clear();
                self.room_active = false;
            }
            return stereo;
        }
        self.room_active = true;
        let mix = [player, strings, hall, places[0], places[1]];
        let reflections = self.room.step(room_drive, mix);
        for ch in 0..2 {
            stereo[ch] += room * reflections[ch];
        }
        stereo
    }
}

#[cfg(test)]
mod interior_tests {
    use super::*;

    #[test]
    fn internal_returns_follow_direct_sound_and_escape_through_the_lid() {
        let mut scatter = Scatter::new();
        let [closed, open] = [0., 1.].map(|lid| {
            scatter.clear();
            let mut energy = [0.; 3];
            for i in 0..RATE / 2 {
                let mut drive = [0.; 8];
                if i == 0 {
                    drive[3] = 1.;
                }
                let signal = scatter.step(drive, lid);
                let bin = if i < RATE / 300 {
                    0
                } else if i < RATE / 4 {
                    1
                } else {
                    2
                };
                energy[bin] += signal.iter().map(|x| x * x).sum::<f32>();
            }
            energy
        });
        assert_eq!(closed[0], 0.);
        assert!(closed[1] > open[1] && open[1] > 0.);
        assert!(closed[2] < 1e-6 * closed[1]);
        scatter.step([1.; 8], 0.);
        scatter.clear();
        for _ in 0..1024 {
            assert_eq!(scatter.step([0.; 8], 0.), [0.; 2]);
        }
    }

    #[test]
    fn midrange_pressure_survives_a_mono_sum() {
        let mut air = Air::new();
        for position in [Position::Player, Position::Hall] {
            air.listen(position, true);
            for hz in [330., 440., 660.] {
                air.clear();
                let (mut mono, mut stereo) = (0., 0.);
                for i in 0..RATE / 8 {
                    let source = Radiation {
                        panel: [(TAU * hz * i as f32 * DT).sin(); 2],
                        regions: [0.; BRIDGE.len()],
                        case: [0.; 2],
                        frame: [0.; 2],
                    };
                    let [l, r] = air.radiate(source, 1., 0.);
                    if i >= RATE / 16 {
                        mono += ((l + r) * 0.5).powi(2);
                        stereo += (l * l + r * r) * 0.5;
                    }
                }
                assert!(mono > 0.5 * stereo, "{position:?} at {hz} Hz");
            }
        }
    }

    #[test]
    fn patch_arrivals_follow_distance_and_stereo_orientation() {
        let mut field = Interior::new();
        for (i, [x, y]) in BRIDGE.into_iter().enumerate() {
            field.clear();
            let mut first = [usize::MAX; 2];
            let mut source = [0.; BRIDGE.len()];
            source[i] = 1.;
            let (_, plane) = field.step(source, 1.);
            assert!((plane[0].hypot(plane[1]) - 1.).abs() < 1e-6);
            for sample in 1..256 {
                let (wave, _) = field.step([0.; BRIDGE.len()], 1.);
                for ch in 0..2 {
                    if wave[ch] != 0. {
                        first[ch] = first[ch].min(sample);
                    }
                }
            }
            for (ch, [u, v, h]) in INSIDE.into_iter().enumerate() {
                let path = (x - u).hypot(y - v).hypot(h);
                let seconds = (first[ch] + 1) as f32 * DT;
                assert!((seconds - path / 343.).abs() <= DT);
            }
            assert_eq!(first[0] < first[1], plane[0] > plane[1]);
        }
    }

    #[test]
    fn lid_changes_reflected_arrival_without_moving_the_direct_wave() {
        let mut field = Interior::new();
        let response = [0., 0.5, 1.].map(|lid| {
            field.clear();
            let mut samples = [0.; 384];
            for (n, sample) in samples.iter_mut().enumerate() {
                let mut source = [0.; BRIDGE.len()];
                source[5] = if n == 0 { 1. } else { 0. };
                *sample = field.step(source, lid).0[1];
            }
            samples
        });
        let [closed, half, open] = response;
        assert!(closed[..36].iter().any(|x| x.abs() > 0.25));
        assert_eq!(closed[..36], open[..36]);
        let first_difference = |a: &[f32], b: &[f32]| {
            a.iter()
                .zip(b)
                .position(|(x, y)| (x - y).abs() > 0.01)
                .unwrap()
        };
        assert!(first_difference(&closed, &open) < first_difference(&half, &open));
    }

    #[test]
    fn cavity_loses_energy_throughout_lid_travel_and_resets() {
        let mut field = Interior::new();
        // Check while the mode energies are above f32 subnormal range.
        let mut previous = f32::MAX;
        for i in 0..RATE / 16 {
            let lid = ((i % 271) as f32 / 135. - 1.).abs();
            let mut source = [0.; BRIDGE.len()];
            if i == 0 {
                source[3] = 1.;
            }
            let mut reaction = [0.; BRIDGE.len()];
            field.couple(&source, &mut reaction, lid);
            let energy: f32 = field.modes.iter().map(|m| m.p * m.p + m.v * m.v).sum();
            assert!(energy <= previous, "frame {i}: {previous} to {energy}");
            if i == 0 {
                assert!(energy > 0.);
                assert!(reaction[3] < 0.);
            }
            previous = energy;
        }
        assert!(previous < 1e-16);
        field.step([1.; BRIDGE.len()], 0.);
        field.clear();
        for _ in 0..512 {
            assert_eq!(field.step([0.; BRIDGE.len()], 0.), ([0.; 2], [0.; 2]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wooden_action_has_its_own_distance_and_stereo_width() {
        let mut air = Air::new();
        let silent = || Radiation {
            regions: [0.; 8],
            panel: [0.; 2],
            case: [0.; 2],
            frame: [0.; 2],
        };
        let [inside, bench, hall] =
            [Position::Strings, Position::Player, Position::Hall].map(|position| {
                air.listen(position, true);
                let mut first = [usize::MAX; 2];
                let mut peak = 0_f32;
                for i in 0..800 {
                    let mut source = silent();
                    if i == 0 {
                        source.case[0] = 1.;
                    }
                    for (ch, sample) in air.radiate(source, 0., 0.).into_iter().enumerate() {
                        if sample.abs() > 1e-5 {
                            first[ch] = first[ch].min(i);
                        }
                        peak = peak.max(sample.abs());
                    }
                }
                assert!(
                    first[0] < first[1] && first[1] < 800,
                    "{position:?} {first:?}"
                );
                air.clear();
                for _ in 0..800 {
                    assert_eq!(air.radiate(silent(), 0., 0.), [0.; 2]);
                }
                (first[0], peak, first[1] - first[0])
            });
        assert!(inside.0 < bench.0 && bench.0 < hall.0);
        assert!(inside.1 > bench.1 && bench.1 > hall.1);
        assert!(inside.2 > bench.2 && bench.2 > hall.2);
    }

    #[test]
    fn plate_paths_arrive_after_local_motion_and_die_away() {
        let mut ribs = Ribs::new();
        let mut bins = [0.; 10];
        for i in 0..RATE {
            let impulse = if i == 0 { 1. } else { 0. };
            let [l, r] = ribs.step(&Radiation {
                panel: [impulse, 0.],
                regions: [0.; 8],
                case: [0.; 2],
                frame: [0.; 2],
            });
            if i < 90 {
                assert_eq!([l, r], [0., 0.]);
            }
            bins[i / (RATE / 10)] += l * l + r * r;
        }
        assert!(bins[0] > 0.01 && bins[1] > 0.);
        // The final 100 ms should be at least 90 dB below the first.
        assert!(bins[9] < bins[0] * 1e-9, "{bins:?}");
    }

    #[test]
    fn a_single_bridge_patch_and_the_case_have_distinct_returns() {
        let mut ribs = Ribs::new();
        let mut wave = Radiation {
            panel: [0.; 2],
            regions: [0.; 8],
            case: [0.; 2],
            frame: [0.; 2],
        };
        // With no common wave, the patch return uses only its own span
        // until the first wave reaches the scattering junction.
        for index in [0, 3, 7] {
            let samples = ribs.0[index].travel.data.len();
            wave.regions[index] = 1.;
            assert_eq!(ribs.step(&wave), [0.; 2]);
            wave.regions[index] = 0.;
            for _ in 1..samples {
                assert_eq!(ribs.step(&wave), [0.; 2]);
            }
            let y = ribs.step(&wave);
            assert_ne!(y[index % 2], 0.);
            assert_eq!(y[1 - index % 2], 0.);
            ribs.clear();
        }
        wave.case[0] = 1.;
        ribs.step(&wave);
        wave.case[0] = 0.;
        assert!((0..400).any(|_| ribs.step(&wave)[0].abs() > 1e-5));
        ribs.clear();
        for _ in 0..500 {
            assert_eq!(ribs.step(&wave), [0.; 2]);
        }
    }

    #[test]
    fn dry_room_sleeps_and_does_not_replay_an_old_tail() {
        assert_eq!(crate::Settings::default().room, 0.);
        let mut air = Air::new();
        let silent = || Radiation {
            regions: [0.; 8],
            panel: [0.; 2],
            case: [0.; 2],
            frame: [0.; 2],
        };
        air.radiate(silent(), 1., 0.);
        assert_eq!(air.room.sources[0].cursor, 0);
        air.radiate(silent(), 1., 1.);
        air.room.step([1., 1.], [1., 0., 0., 0., 0.]);
        air.radiate(silent(), 1., 0.);
        for _ in 0..RATE / 5 {
            assert_eq!(air.radiate(silent(), 1., 1.), [0.; 2]);
        }
    }

    #[test]
    fn room_scattering_preserves_energy_and_all_paths_are_lossy() {
        for input in 0..16 {
            let mut x = [0.; 16];
            x[input] = 1.;
            Room::scatter(&mut x);
            assert_eq!(x.iter().map(|v| v * v).sum::<f32>(), 1.);
            Room::scatter(&mut x);
            assert_eq!(x[input], 1.);
        }
        for wall in Room::new().walls {
            let t = wall.path.data.len() as f32 * DT;
            assert!(wall.pole > 0. && wall.pole < 1.);
            for (hz, target) in [(0., 1.33), (6000., 0.64)] {
                let p = wall.pole;
                let response =
                    wall.gain * (1. - p) / (1. + p * p - 2. * p * (TAU * hz * DT).cos()).sqrt();
                let seconds = -3. * t / response.log10();
                assert!((seconds - target).abs() < 0.001);
            }
        }
    }

    #[test]
    fn free_ears_follow_the_head_around_the_room() {
        let listen = |spot: [f32; 2], lid: f32| {
            let mut air = Air::new();
            air.listen(Position::Free, true);
            air.place(spot);
            air.moved = 1.;
            let (mut power, mut first) = ([0.; 2], None);
            for i in 0..RATE / 4 {
                let mut source = Radiation {
                    panel: [0.; 2],
                    regions: [0.; 8],
                    case: [0.; 2],
                    frame: [0.; 2],
                };
                if i == 0 {
                    source.panel = [1.; 2];
                    source.frame = [0.3; 2];
                }
                let out = air.radiate(source, lid, 0.);
                if i > 0 && out[0].abs().max(out[1].abs()) > 1e-4 {
                    first.get_or_insert(i);
                }
                for (p, x) in power.iter_mut().zip(out) {
                    *p += x * x;
                }
            }
            (power, first.unwrap())
        };
        let db = |a: f32, b: f32| 10. * (a / b).log10();
        let sum = |p: [f32; 2]| p[0] + p[1];
        let (near, early) = listen([0., -1.2], 1.);
        let (far, late) = listen([0., -5.5], 1.);
        assert!((6.0..15.).contains(&db(sum(near), sum(far))));
        let travel = (late - early) as f32 / RATE as f32 * 343.;
        assert!((3.7..4.8).contains(&travel), "{travel} m");
        // In front of the keys both ears are alike. To either side, the
        // ear that faces the piano hears more.
        assert!(db(near[0], near[1]).abs() < 1.5);
        let (treble, _) = listen([2.5, 0.], 1.);
        let (bass, _) = listen([-2.5, 0.], 1.);
        assert!(db(treble[0], treble[1]) > 5.);
        assert!(db(bass[1], bass[0]) > 5.);
        // The raised lid throws the sound to the treble side.
        assert!(db(sum(treble), sum(bass)) > 1.5);
        // Out of range or not a number, the head stays in the room.
        let mut air = Air::new();
        air.place([90., -90.]);
        assert_eq!(air.spot, [ACROSS[1], ALONG[0]]);
        air.moved = 1.;
        air.place([f32::NAN; 2]);
        assert!(air.spot.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn room_impulse_arrives_after_direct_sound_and_decays() {
        for (mix, metres) in [
            ([1., 0., 0., 0., 0.], 1.08),
            ([0., 1., 0., 0., 0.], 0.36),
            ([0., 0., 1., 0., 0.], 4.28),
        ] {
            let mut r = Room::new();
            let mut energy = [0.; 20];
            let mut first = None;
            for i in 0..2 * RATE {
                let [l, r] = r.step(if i == 0 { [1., 0.] } else { [0.; 2] }, mix);
                let power = l * l + r * r;
                if power > 0. {
                    first.get_or_insert(i);
                }
                energy[i / (RATE / 10)] += power;
            }
            assert!(first.unwrap() as f32 > metres * RATE as f32 / 343.);
            assert!(energy[0] > 0.001 && energy[3] > 0.);
            let rt = 60. * 0.7 / (10. * (energy[2] / energy[9]).log10());
            eprintln!("Estimated room decay {rt:.2} s");
            assert!((0.9..1.45).contains(&rt));
            assert!(energy[19] < energy[0] * 1e-8);
        }
    }

    #[test]
    fn dry_pickup_cannot_hear_the_room_delay_lines() {
        let mut a = Air::new();
        let mut b = Air::new();
        for i in 0..RATE / 4 {
            if i == 0 {
                a.room.step([1., 1.], [1., 0., 0., 0., 0.]);
            }
            let source = || Radiation {
                regions: [0.; 8],
                panel: if i == 0 { [1., 0.] } else { [0.; 2] },
                case: [0.; 2],
                frame: [0.; 2],
            };
            assert_eq!(a.radiate(source(), 1., 0.), b.radiate(source(), 1., 0.));
        }
    }
}
