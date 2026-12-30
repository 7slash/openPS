//! Tonal balance of the finished instrument. The panel model radiates the
//! upper partials of a string far too weakly, which leaves the treble close
//! to a sine wave and the bass without definition. A bright concert grand
//! projects this range. Three shelves restore it at every position.

use super::{DT, Make};
use std::f32::consts::{SQRT_2, TAU};

/// Second-order shelf for two channels, transposed direct form II.
struct Shelf {
    b: [f32; 3],
    a: [f32; 2],
    memory: [[f32; 2]; 2],
}

impl Shelf {
    // Bilinear design after Robert Bristow-Johnson's audio EQ cookbook. A
    // low shelf is the mirror image of a high shelf about a quarter of the
    // sample rate, which flips the sign of every odd term.
    fn new(hz: f32, db: f32, high: bool) -> Self {
        let side = if high { 1. } else { -1. };
        let gain = 10_f32.powf(db / 40.);
        let (s, c) = (TAU * hz * DT).sin_cos();
        let c = side * c;
        // Slightly broader than Butterworth, without an overshoot.
        let slope = 0.8 * SQRT_2 * gain.sqrt() * s;
        let (up, down) = (gain + 1., gain - 1.);
        let norm = (up - down * c + slope).recip();
        Self {
            b: [
                gain * (up + down * c + slope) * norm,
                -2. * side * gain * (down + up * c) * norm,
                gain * (up + down * c - slope) * norm,
            ],
            a: [
                2. * side * (down - up * c) * norm,
                (up - down * c - slope) * norm,
            ],
            memory: [[0.; 2]; 2],
        }
    }

    fn step(&mut self, channel: usize, x: f32) -> f32 {
        let [first, second] = &mut self.memory[channel];
        let y = self.b[0] * x + *first;
        *first = self.b[1] * x - self.a[0] * y + *second;
        *second = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// A broad bell of gain around one frequency.
fn bell(hz: f32, db: f32, octaves: f32) -> Shelf {
    let gain = 10_f32.powf(db / 40.);
    let (s, c) = (TAU * hz * DT).sin_cos();
    let width = s * (0.5 * 2_f32.ln() * octaves * TAU * hz * DT / s).sinh();
    let norm = (1. + width / gain).recip();
    Shelf {
        b: [
            (1. + width * gain) * norm,
            -2. * c * norm,
            (1. - width * gain) * norm,
        ],
        a: [-2. * c * norm, (1. - width / gain) * norm],
        memory: [[0.; 2]; 2],
    }
}

pub(super) struct Voicing([Shelf; 5]);

impl Voicing {
    pub fn new(make: Make) -> Self {
        let traits = make.traits();
        let [weight, presence, air, width] = traits.voice;
        let [hz, db, octaves] = traits.body;
        Self([
            Shelf::new(150., weight, false),   // the weight of a long bass bridge
            Shelf::new(1000., presence, true), // presence, in proportion to the felt
            Shelf::new(5000., air, true),      // air and the edge of the attack
            Shelf::new(400., width, true),     // on the difference of the channels
            bell(hz, db, octaves),
        ])
    }

    pub fn clear(&mut self) {
        for shelf in &mut self.0 {
            shelf.memory = [[0.; 2]; 2];
        }
    }

    /// The felt control sweeps the presence range from 0 dB with the
    /// softest hammers through +6 dB to +8 dB with the hardest.
    pub fn step(&mut self, stereo: [f32; 2], felt: f32, bench: f32) -> [f32; 2] {
        let amount = felt * (1. - 0.15 * felt);
        let [weight, presence, air, width, body] = &mut self.0;
        let mut channel = 0;
        let [left, right] = stereo.map(|x| {
            let x = weight.step(channel, x);
            // The shelf leaves the range below it untouched, so mixing it
            // with its input only scales its gain.
            let x = x + amount * (presence.step(channel, x) - x);
            let x = body.step(channel, air.step(channel, x));
            channel += 1;
            x
        });
        // At the bench, two microphones over the strings hear the middle and treble far
        // less alike than this model does. The sum, and with it the sound
        // on a mono speaker, stays as it is.
        let middle = 0.5 * (left + right);
        let side = 0.5 * (left - right);
        let side = side + bench * (width.step(0, side) - side);
        [middle + side, middle - side]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelves_reach_their_gain_and_leave_the_other_side_flat() {
        let level = |high, hz: f32| {
            let mut shelf = Shelf::new(1500., 8., high);
            let mut power = 0.;
            for i in 0..9600 {
                let y = shelf.step(0, (TAU * hz * DT * i as f32).sin());
                if i >= 4800 {
                    power += y * y / 2400.;
                }
            }
            10. * power.log10()
        };
        assert!(level(true, 60.).abs() < 0.1);
        assert!((level(true, 15_000.) - 8.).abs() < 0.2);
        assert!((level(false, 60.) - 8.).abs() < 0.2);
        assert!(level(false, 15_000.).abs() < 0.1);
    }
}
