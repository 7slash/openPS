//! Coupling at a sum frequency close to a longitudinal resonance.
//! For mode k, the contributing transverse orders differ by k. At a
//! close match one-way forcing can ring much louder than the two modes
//! driving it. Resolve that pair in both directions.
use super::{DT, Modes, PI, TAU};

pub(super) struct ResonantPair {
    indices: [usize; 2],
    slope: [f32; 2],
    coupling: [f32; 2],
    inverse_speed: f32,
    // Longitudinal strain times wave speed, and longitudinal velocity.
    // Both use the same energy normalization as transverse q and v.
    strain_speed: f32,
    speed: f32,
}

impl ResonantPair {
    pub fn find(
        k: usize,
        frequency: f32,
        length: f32,
        modes: &[Modes],
        slopes: &[[f32; 4]],
    ) -> Option<Self> {
        let hz = |i: usize| 1. / (TAU * modes[i / 4].inverse_omega[i % 4]);
        let coefficient = |i: usize| slopes[i / 4][i % 4];
        let target = k as f32 * frequency;
        // A narrow window around the resting resonance allows for
        // pitch changes on loud strokes. Adjacent sums are at least
        // two fundamentals apart, so the pair is unique.
        let window = (0.5 * hz(0)).min(45.);
        for right in k..4 * slopes.len() {
            let left = right - k;
            if coefficient(right) == 0. {
                break;
            }
            let detuning = hz(left) + hz(right) - target;
            if detuning > window {
                break;
            }
            if detuning.abs() <= window {
                let indices = [left, right];
                // Gradient of half the product of two slope amplitudes
                // multiplied by longitudinal speed and step duration.
                // c * pi / (2 L) = pi * longitudinal fundamental.
                return Some(Self {
                    indices,
                    slope: indices.map(coefficient),
                    coupling: indices.map(|i| (i + 1) as f32 * PI * frequency * DT),
                    inverse_speed: 1. / (2. * length * frequency),
                    strain_speed: 0.,
                    speed: 0.,
                });
            }
        }
        None
    }

    pub fn clear(&mut self) {
        self.strain_speed = 0.;
        self.speed = 0.;
    }

    // Return the static extension to remove from the one-way driver
    // and the strain to include in the force at the end of the wire.
    pub fn step(&mut self, modes: &mut [Modes], cos: f32, sin: f32) -> (f32, f32) {
        let [i, j] = self.indices;
        let x = self.slope[0] * modes[i / 4].q[i % 4];
        let y = self.slope[1] * modes[j / 4].q[j % 4];
        let a = self.coupling[0] * y;
        let b = self.coupling[1] * x;
        // Implicit midpoint for dz = a*vi + b*vj, dvi = -a*z,
        // dvj = -b*z. This preserves z² + vi² + vj² for any a and b.
        let drive = a * modes[i / 4].v[i % 4] + b * modes[j / 4].v[j % 4];
        let mid = (self.strain_speed + 0.5 * drive) / (1. + 0.25 * (a * a + b * b));
        modes[i / 4].v[i % 4] -= a * mid;
        modes[j / 4].v[j % 4] -= b * mid;
        let z = 2. * mid - self.strain_speed;
        self.strain_speed = cos * z + sin * self.speed;
        self.speed = cos * self.speed - sin * z;
        (0.5 * x * y, self.strain_speed * self.inverse_speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings::{Scale, Wire};

    #[test]
    fn exchange_on_the_wound_strings_preserves_energy_before_material_losses() {
        // G1 has a close match at its third longitudinal mode.
        let mut wire = Wire::new(&Scale::new(31, crate::Make::Yamaha.traits()), 0., 0.);
        let pair = wire.longitudinal[2].pair.as_mut().unwrap();
        let [i, j] = pair.indices;
        assert_eq!(j - i, 3);
        let modes = &mut wire.modes;
        modes[i / 4].q[i % 4] = 0.85;
        modes[j / 4].q[j % 4] = 1.25;
        modes[i / 4].v[i % 4] = 1.;
        modes[j / 4].v[j % 4] = 0.5;
        let (sin, cos) = (TAU * 2000. * DT).sin_cos();
        let mut peak = 0_f32;
        for _ in 0..1200 {
            pair.step(modes, cos, sin);
            let stored = pair.strain_speed.powi(2) + pair.speed.powi(2);
            let kinetic = modes[i / 4].v[i % 4].powi(2) + modes[j / 4].v[j % 4].powi(2);
            peak = peak.max(stored);
            assert!((kinetic + stored - 1.25).abs() < 1e-4);
        }
        assert!(peak > 1e-5);
        wire.clear();
        assert_eq!(wire.extension_force(), 0.);
    }

    #[test]
    fn only_products_present_in_the_slope_projection_are_coupled() {
        let mut count = 0;
        for key in crate::strings::keyboard(440., crate::Make::Yamaha) {
            for wire in &key.wires {
                for (k, mode) in wire.longitudinal.iter().enumerate() {
                    if let Some(pair) = &mode.pair {
                        let [i, j] = pair.indices;
                        assert_eq!(j - i, k + 1);
                        assert!(j < 32 && pair.slope.into_iter().all(|s| s > 0.));
                        count += 1;
                    }
                }
            }
        }
        assert!(count > 0);
    }
}
