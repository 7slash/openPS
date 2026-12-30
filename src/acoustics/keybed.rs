//! Short structural transients from the wooden bed under the action.
//! The key stops and hammer rail load the board at different depths.
use super::{DT, PI, Resonance, TAU};

const ACROSS: usize = 14;
const DEPTH: usize = 5;
const MODES: usize = ACROSS * DEPTH;

pub(super) struct Keybed {
    modes: Vec<Resonance<2>>,
    across: Vec<[f32; ACROSS]>,
    front: [f32; ACROSS],
    rear: [f32; ACROSS],
}

impl Keybed {
    pub fn new(count: usize) -> Self {
        // The rectangular bending shape separates into a function of
        // key position and a function of the depth of the loaded rail.
        let across = (0..count)
            .map(|index| {
                let index = index as f32 * 88. / count as f32;
                let u = 0.066 + 0.868 * (index + 0.5) / 88.;
                // Stiffer support towards the treble cheek.
                let mobility = 1. - 0.60 * ((index - 50.) / 21.).clamp(0., 1.);
                std::array::from_fn(|i| mobility * (PI * (i + 1) as f32 * u).sin())
            })
            .collect();
        let mut modes = Vec::with_capacity(MODES);
        for j in 0..MODES {
            let m = 1. + (j % ACROSS) as f32;
            let n = 1. + (j / ACROSS) as f32;
            // Orthotropic bending with an elastic foundation. These are
            // estimates for the wide, shallow panel under the action.
            let x = 18.9 * m * m;
            let y = 65. * n * n;
            let hz = (x * x + 1.05 * x * y + y * y + 52. * 52.).sqrt();
            let (sin, cos) = (TAU * hz * DT).sin_cos();
            let loss = 28. + 0.034 * hz;
            let decay = (-loss * DT).exp();
            let shape = |u: f32, v: f32| (PI * m * u).sin() * (PI * n * v).sin();
            // Each pickup sees the front edge as well as the panel.
            let radiation = [-1., 1.].map(|side| {
                let u = 0.51 + 0.074 * side;
                shape(u, 0.43) + 0.62 * shape(u - 0.058 * side, 0.19)
            });
            let drive = 2900. * DT / (1. + (hz / 2400.).powf(1.55));
            modes.push(Resonance {
                q: 0.,
                v: 0.,
                cos: cos * decay,
                sin: sin * decay,
                drive,
                shape: [0.193, 0.764].map(|v| (PI * n * v).sin()),
                radiation,
            });
        }
        Self {
            modes,
            across,
            front: [0.; ACROSS],
            rear: [0.; ACROSS],
        }
    }

    pub fn drive(&mut self, index: usize, [front, rear]: [f32; 2]) {
        // The front punching bears directly on the key frame. Only a
        // fraction of the shank reaction reaches the bed through the
        // rail brackets and action stack. Keep the two loads distinct.
        let rear = 0.54 * rear;
        // Sum simultaneous keys along each rail first. Each note now
        // drives fourteen orders, independent of the number of rows.
        for (i, x) in self.across[index].iter().enumerate() {
            self.front[i] += x * front;
            self.rear[i] += x * rear;
        }
    }

    pub fn radiate(&mut self) -> [f32; 2] {
        let mut out = [0.; 2];
        for row in self.modes.as_chunks_mut::<ACROSS>().0 {
            for (i, mode) in row.iter_mut().enumerate() {
                let [a, b] = mode.shape;
                mode.v += mode.drive * (a * self.front[i] + b * self.rear[i]);
                mode.step(&mut out);
            }
        }
        self.front.fill(0.);
        self.rear.fill(0.);
        out
    }

    pub fn clear(&mut self) {
        self.front.fill(0.);
        self.rear.fill(0.);
        for mode in &mut self.modes {
            mode.q = 0.;
            mode.v = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_keys_add_and_clearing_discards_pending_forces() {
        let mut bed = Keybed::new(88);
        let [a, b, both] = [(true, false), (false, true), (true, true)].map(|(low, high)| {
            bed.clear();
            if low {
                bed.drive(17, [0.35, 0.15]);
            }
            if high {
                bed.drive(62, [-0.17, 0.41]);
            }
            std::array::from_fn::<_, 120, _>(|_| bed.radiate())
        });
        for ((x, y), z) in a
            .into_iter()
            .flatten()
            .zip(b.into_iter().flatten())
            .zip(both.into_iter().flatten())
        {
            assert!((x + y - z).abs() < 2e-6);
        }
        bed.drive(32, [1., 1.]);
        bed.clear();
        assert_eq!(bed.radiate(), [0.; 2]);
    }

    #[test]
    fn key_and_hammer_rails_excite_different_bending_shapes() {
        let mut bed = Keybed::new(88);
        let responses = [(39, [1., 0.]), (39, [0., 1.]), (53, [1., 0.])].map(|(index, load)| {
            bed.clear();
            assert_eq!(bed.radiate(), [0.; 2]);
            bed.drive(index, load);
            let mut energy = [0.; 2];
            for i in 0..crate::RATE / 4 {
                let [l, r] = bed.radiate();
                energy[usize::from(i >= crate::RATE / 8)] += l * l + r * r;
            }
            assert!(energy[0] > 0. && energy[1] < 0.001 * energy[0]);
            energy[0]
        });
        assert_ne!(responses[0], responses[1]);
        assert_ne!(responses[0], responses[2]);
    }
}
