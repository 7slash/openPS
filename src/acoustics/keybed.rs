//! Short structural transients from the wooden bed under the action.
//! The key stops and hammer rail load the board at different depths.
use super::{DT, PI, Resonance, TAU};

const ACROSS: usize = 14;
const DEPTH: usize = 5;
const MODES: usize = ACROSS * DEPTH;

pub(super) struct Keybed {
    modes: Vec<Resonance<0>>,
    // Front and rear driving shapes, including input mobility. Keep
    // each key's projection contiguous for infrequent, short impulses.
    rails: Vec<[[f32; 2]; MODES]>,
}

impl Keybed {
    pub fn new() -> Self {
        let mut modes = Vec::with_capacity(MODES);
        let mut rails = vec![[[0.; 2]; MODES]; 88];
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
                shape: [],
                radiation,
            });
            for (index, key) in rails.iter_mut().enumerate() {
                let u = 0.066 + 0.868 * (index as f32 + 0.5) / 88.;
                // Stiffer support towards the treble cheek.
                let mobility = 1. - 0.60 * ((index as f32 - 50.) / 21.).clamp(0., 1.);
                key[j] = [0.193, 0.764].map(|v| drive * mobility * shape(u, v));
            }
        }
        Self { modes, rails }
    }

    pub fn drive(&mut self, index: usize, [front, rear]: [f32; 2]) {
        for (mode, [a, b]) in self.modes.iter_mut().zip(&self.rails[index]) {
            mode.v += a * front + b * rear;
        }
    }

    pub fn radiate(&mut self) -> [f32; 2] {
        let mut out = [0.; 2];
        for mode in &mut self.modes {
            mode.step(&mut out);
        }
        out
    }

    pub fn clear(&mut self) {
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
    fn key_and_hammer_rails_excite_different_bending_shapes() {
        let mut bed = Keybed::new();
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
