//! Low and middle frequencies radiated by the whole vibrating board.
//! Integrate signed acceleration over the plate, with travel time from
//! each area element. The rib bays take over as waves become more local.
use super::{DT, PI, Resonance, TAU};

const TAPS: usize = 24;
const STEP: usize = 8;
const FRAMES: usize = STEP * TAPS;
const RHO: f32 = 1.2;

// One row of the Rayleigh integral. Accumulate areas at similar distances
// into delay taps, so the audio loop never visits the quadrature grid.
struct Emission {
    index: usize,
    weights: [f32; TAPS],
}

pub(super) struct Surface {
    symmetric: Vec<Emission>,
    antisymmetric: Vec<Emission>,
    arrivals: [[f32; 2]; FRAMES],
    cursor: usize,
    previous: [f32; 2],
    pressure: [f32; 2],
}

impl Surface {
    pub fn new() -> Self {
        Self {
            symmetric: Vec::new(),
            antisymmetric: Vec::new(),
            arrivals: [[0.; 2]; FRAMES],
            cursor: 0,
            previous: [0.; 2],
            pressure: [0.; 2],
        }
    }

    pub fn project(&mut self, index: usize, m: usize, n: usize, hz: f32, spans: [f32; 2]) {
        if hz >= 1280. {
            return;
        }
        let [length, width] = spans;
        let mut weights = [0.; TAPS];
        // Mirror the two effective sources across the board centerline.
        // Air already accounts for the subsequent distance to each ear.
        let [u, v, h] = [0.335_f32, -0.135, 0.36];
        let loss = ((1280. - hz) / 475.).min(1.);
        const X: usize = 32;
        const Y: usize = 44;
        let area = width * length / (X * Y) as f32;
        for j in 0..Y {
            let b = (j as f32 + 0.5) / Y as f32;
            let y = (b - 0.5) * length;
            let wy = (PI * m as f32 * b).sin();
            for i in 0..X {
                let a = (i as f32 + 0.5) / X as f32;
                let x = (a - 0.5) * width;
                let wx = (PI * n as f32 * a).sin();
                let r = ((x - u).powi(2) + (y - v).powi(2) + h * h).sqrt();
                // Relative delay from the point directly below the source.
                let t = (r - h) / (343. * DT * STEP as f32);
                let k = t as usize;
                let f = t - k as f32;
                let w = (RHO / TAU) * area * loss * wx * wy / r;
                weights[k] += (1. - f) * w;
                weights[k + 1] += f * w;
            }
        }
        let group = if n % 2 == 1 {
            &mut self.symmetric
        } else {
            &mut self.antisymmetric
        };
        group.push(Emission { index, weights });
    }

    pub fn clear(&mut self) {
        self.arrivals.fill([0.; 2]);
        self.cursor = 0;
        self.previous = [0.; 2];
        self.pressure = [0.; 2];
    }

    pub fn radiate(&mut self, modes: &[Resonance<8>]) -> [f32; 2] {
        for (ch, group) in [&self.symmetric, &self.antisymmetric]
            .into_iter()
            .enumerate()
        {
            let mut wave = [0.; TAPS];
            for ray in group {
                let v = modes[ray.index].v;
                for (x, w) in wave.iter_mut().zip(&ray.weights) {
                    *x += v * w;
                }
            }
            let mut j = self.cursor;
            for x in wave {
                self.arrivals[j][ch] += x;
                j += STEP;
                if j >= FRAMES {
                    j -= FRAMES;
                }
            }
        }
        let [mid, side] = std::mem::take(&mut self.arrivals[self.cursor]);
        self.cursor = (self.cursor + 1) % FRAMES;
        // Differentiation commutes with the integral. Limit the bandwidth
        // of this backward difference at the shortest simulated wavelengths.
        for (i, x) in [mid - side, mid + side].into_iter().enumerate() {
            let p = (x - self.previous[i]) / DT;
            self.pressure[i] += 0.26 * (p - self.pressure[i]);
            self.previous[i] = x;
        }
        self.pressure
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflected_lobes_keep_their_sign_and_travel_time() {
        for (n, sign) in [(1, 1.), (2, -1.)] {
            let mut plate = Surface::new();
            plate.project(0, 1, n, 140., [1.90, 1.31]);
            let mut modes = [Resonance {
                v: 1.,
                q: 0.,
                sin: 0.,
                cos: 1.,
                drive: 0.,
                shape: [0.; 8],
                radiation: [0.; 2],
            }];
            let mut energy = [0.; 2];
            for i in 0..FRAMES {
                let [left, right] = plate.radiate(&modes);
                modes[0].v = 0.;
                assert_eq!(left, sign * right);
                energy[usize::from(i >= 4 * STEP)] += right * right;
            }
            assert!(energy.iter().all(|&e| e > 0.));
            modes[0].v = 1.;
            plate.radiate(&modes);
            plate.clear();
            modes[0].v = 0.;
            for _ in 0..FRAMES {
                assert_eq!(plate.radiate(&modes), [0.; 2]);
            }
        }
    }
}
