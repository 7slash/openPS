//! Shared bridge mobility, plate modes and acoustic radiation.
use super::{DT, RATE};
use std::f32::consts::{PI, TAU};

struct Resonance {
    q: f32,
    v: f32,
    cos: f32,
    sin: f32,
    drive: f32,
    shape: [f32; 2],
    radiation: [f32; 2],
}

impl Resonance {
    fn step(&mut self, radiation: &mut [f32; 2]) {
        let (q, v) = (self.q, self.v);
        self.v = self.cos * v - self.sin * q;
        self.q = self.cos * q + self.sin * v;
        radiation[0] += self.radiation[0] * self.v;
        radiation[1] += self.radiation[1] * self.v;
    }
}

const CASE_MODES: usize = 32;

pub(super) struct Board {
    modes: Vec<Resonance>,
    pub velocity: [f32; 2],
    case: Vec<Resonance>,
    key_shapes: Vec<[f32; CASE_MODES]>,
}

impl Board {
    pub fn new() -> Self {
        let mut modes = Vec::new();
        // Orthotropic plate approximation. The effective spans are shorter
        // than the case. These bending coefficients and losses are estimates.
        let (a, b) = (2.75 - 0.85, 1.60 - 0.29);
        for m in 1..=11 {
            for n in 1..=8 {
                let x = m as f32 / a;
                let y = n as f32 / b;
                let f = ((112. * x * x).powi(2) + (68. * y * y).powi(2) + (119. * x * y).powi(2))
                    .sqrt();
                if f > 3200. {
                    continue;
                }
                let loss = 17. + f * 0.079;
                let decay = (-loss * DT).exp();
                let (s, c) = (TAU * f * DT).sin_cos();
                let sample = |u: f32, v: f32| (PI * m as f32 * u).sin() * (PI * n as f32 * v).sin();
                let shape = [sample(0.38, 0.42), sample(0.71, 0.54)];
                // The listening positions sample other parts of the panel
                // than the bridge. Resolve a mix of local and spatially
                // averaged motion, with greater efficiency at short wavelengths.
                let efficiency = 2400. + 5100. * f / (f + 950.);
                let radiation = [
                    efficiency * (0.48 * shape[0] + 0.52 * sample(0.28, 0.54)),
                    efficiency * (0.48 * shape[1] + 0.52 * sample(0.63, 0.39)),
                ];
                let mobility = 0.00068 / (1. + (f / 440.).powf(1.45));
                modes.push(Resonance {
                    q: 0.,
                    v: 0.,
                    cos: decay * c,
                    sin: decay * s,
                    drive: 2. * loss * DT * mobility,
                    shape,
                    radiation,
                });
            }
        }
        // Keybed and rim modes excited by the action. Effective masses,
        // resonances and pickups are estimates for a braced wood case.
        let mut case = Vec::new();
        for i in 1..=CASE_MODES {
            let k = i as f32;
            let f = 61. + 31. * k + 1.8 * k * k;
            let (s, c) = (TAU * f * DT).sin_cos();
            let loss = 44. + 0.074 * f;
            let decay = (-loss * DT).exp();
            let shape = [0.; 2];
            let radiation = [(k * 1.77).sin(), (k * 1.86).sin()];
            case.push(Resonance {
                q: 0.,
                v: 0.,
                cos: c * decay,
                sin: s * decay,
                drive: 6250. * DT / (1. + (f / 690.).powi(2)),
                shape,
                radiation,
            });
        }
        // Project each key at its own position on the rail. Otherwise
        // simultaneous notes excite all cabinet modes in phase.
        let key_shapes = (0..88)
            .map(|key| {
                let x = 0.08 + 0.84 * (key as f32 + 0.5) / 88.;
                std::array::from_fn(|i| (PI * x * (i + 1) as f32).sin())
            })
            .collect();
        Self {
            key_shapes,
            case,
            modes,
            velocity: [0.; 2],
        }
    }

    pub fn clear(&mut self) {
        self.velocity = [0.; 2];
        for mode in self.modes.iter_mut().chain(&mut self.case) {
            mode.q = 0.;
            mode.v = 0.;
        }
    }

    pub fn excite_case(&mut self, key: usize, force: f32) {
        for (m, weight) in self.case.iter_mut().zip(&self.key_shapes[key]) {
            m.v += m.drive * force * weight;
        }
    }

    pub fn respond(&mut self, force: [f32; 2], knock: [f32; 2]) -> [f32; 2] {
        // The residual conductance represents the many unresolved modes.
        // Sending velocity back through the same shape functions that
        // projected force couples unisons and different keys in both directions.
        let mut response = [0.; 2];
        let mut radiation = [0.; 2];
        for m in &mut self.modes {
            let drive =
                m.shape[0] * (force[0] + 1.4 * knock[0]) + m.shape[1] * (force[1] + 1.4 * knock[1]);
            m.v += m.drive * drive;
            m.step(&mut radiation);
            response[0] += m.shape[0] * m.v;
            response[1] += m.shape[1] * m.v;
        }
        for m in &mut self.case {
            m.step(&mut radiation);
        }
        for ch in 0..2 {
            self.velocity[ch] = 0.000_173 * force[ch] + response[ch];
            radiation[ch] += 0.91 * force[ch];
        }
        radiation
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
}

// Eight diffuse room paths with orthogonal scattering and wall absorption.
// Unequal, mutually prime transit lengths reduce coincident reflections.
const LENGTHS: [usize; 8] = [1151, 1327, 1543, 1747, 1999, 2237, 2539, 2801];

pub(super) struct Air {
    body: [Delay; 2],
    walls: [Delay; 8],
    scatter: [[Delay; 4]; 2],
    loss: [f32; 8],
    gain: [f32; 8],
    shaded: [f32; 2],
    air: [f32; 2],
    low: [f32; 2],
    slow: [f32; 2],
}

impl Air {
    pub fn new() -> Self {
        Self {
            body: std::array::from_fn(|_| Delay::new(2048)),
            walls: LENGTHS.map(Delay::new),
            scatter: [[31, 73, 103, 173], [31, 73, 109, 179]].map(|ns| ns.map(Delay::new)),
            loss: [0.; 8],
            // Low-frequency reverberation time about 1.55 s.
            gain: LENGTHS.map(|n| (-6.908 * n as f32 * DT / 1.55).exp()),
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
            .chain(&mut self.walls)
            .chain(self.scatter.iter_mut().flatten())
        {
            delay.data.fill(0.);
        }
        self.loss = [0.; 8];
        self.shaded = [0.; 2];
        self.air = [0.; 2];
        self.low = [0.; 2];
        self.slow = [0.; 2];
    }

    pub fn radiate(&mut self, source: [f32; 2], lid: f32, room: f32) -> [f32; 2] {
        let mut stereo = [0.; 2];
        let mut reflections = [0.; 2];
        for (ch, x) in source.into_iter().enumerate() {
            // Radiation falls off below the first few bending modes.
            self.low[ch] += 0.009 * (x - self.low[ch]);
            let velocity = x - self.low[ch];
            self.slow[ch] += 0.19 * (velocity - self.slow[ch]);
            // Finite radiator: a velocity term and a band-limited
            // acceleration term model direct and far-field pressure.
            let pressure = 0.87 * velocity + 0.08 * (velocity - self.slow[ch]);
            // Upper harmonics lose energy through the covered case.
            self.shaded[ch] += 0.062 * (pressure - self.shaded[ch]);
            let transmitted = self.shaded[ch] * (0.76 + 0.24 * lid)
                + (pressure - self.shaded[ch]) * (0.036 + 0.964 * lid);
            self.air[ch] += 0.32 * (transmitted - self.air[ch]);
            // Short lossless scattering junctions represent the spread
            // in arrival times over the panel. Each junction splits energy
            // between the outgoing path and a reflection back across a rib.
            let mut wave = self.air[ch];
            for path in &mut self.scatter[ch] {
                let back = path.data[path.cursor];
                let reflected = wave - 0.57 * back;
                path.push(reflected);
                wave = back + 0.57 * reflected;
            }
            self.body[ch].push(wave);
        }
        for ch in 0..2 {
            let near = &self.body[ch];
            let far = &self.body[1 - ch];
            let side = ch as f32;
            let direct = near.path(0.72 + 0.05 * side);
            let bounce = near.path(1.03 + lid * (0.65 - 0.15 * side));
            stereo[ch] =
                0.70 * direct + (0.09 + 0.10 * lid) * bounce + 0.17 * far.path(1.28 - 0.07 * side);
            reflections[ch] = 0.31 * near.path(3.8 + 0.74 * side)
                + 0.24 * far.path(6.46 - 0.59 * side)
                - 0.17 * near.path(7.35 + 1.19 * side);
        }
        let mut sum = 0.;
        for (i, wall) in self.walls.iter().enumerate() {
            let echo = wall.data[wall.cursor];
            self.loss[i] += 0.57 * (echo - self.loss[i]);
            sum += self.loss[i];
        }
        // Householder reflection, then a lossy round trip.
        for i in 0..8 {
            let ch = i & 1;
            let polarity = if (i & 2) == 0 { 1. } else { -1. };
            let drive = stereo[ch] * 0.56 * polarity;
            self.walls[i].push(drive + self.gain[i] * (0.25 * sum - self.loss[i]));
            reflections[ch] += self.loss[i] * if i < 4 { 0.51 } else { -0.51 };
        }
        for i in 0..2 {
            stereo[i] += room * reflections[i];
        }
        stereo
    }
}
