//! Vibration of the individual wooden lever, separate from the motion
//! transmitted to the shared keybed through the punching and balance rail.
use super::Bend;

// 114 dB of decay even for the least damped mode.
const TAIL: u32 = (crate::RATE / 8) as u32;

pub(super) struct Key {
    modes: [Bend; 5],
    remaining: u32,
}

impl Key {
    pub fn new(note: u8) -> Self {
        // Flexural frequencies vary approximately as 1 / length². A
        // raised key has a shorter front arm. Account for the change in
        // balance weights along the keyboard with a small mass gradient.
        let raised = matches!(note % 12, 1 | 3 | 6 | 8 | 10);
        let length: f32 = if raised { 0.936 } else { 1. };
        let mass = 1.14 - 0.26 * (note as f32 - 21.) / 87.;
        let bend = 1. / (length * length * mass.sqrt());
        // First bending and twisting modes, second bending mode, and
        // two estimates for the upper flexural modes of a tapered beam.
        Self {
            modes: [
                Bend::new(290. * bend, 1., 105.),
                Bend::new(445. / (length * mass.sqrt()), 1., 148.),
                Bend::new(914. * bend, 1., 158.),
                Bend::new(1800. * bend, 1., 273.),
                Bend::new(2960. * bend, 1., 453.),
            ],
            remaining: 0,
        }
    }

    pub fn clear(&mut self) {
        for mode in &mut self.modes {
            mode.q = 0.;
            mode.v = 0.;
        }
        self.remaining = 0;
    }

    pub fn accelerate(&mut self, speed: f32) {
        // At escapement the key is already moving. Carry the low-order
        // vibration left from the finger accelerating the free lever.
        self.modes[0].v += 0.36 * speed;
        self.modes[1].v -= 0.21 * speed;
        self.remaining = TAIL;
    }

    pub fn step(&mut self, stop: f32, catch: f32, checked: bool) -> f32 {
        if stop.abs() + catch.abs() > 1e-6 {
            self.remaining = TAIL;
        }
        if self.remaining == 0 {
            return 0.;
        }
        self.remaining -= 1;
        // Change in key velocity transferred at the front punching
        // and the reaction at the backcheck have different moment arms.
        // On the way up the back rail arrests the tail close to its
        // support, with a smaller coupling to the front of the lever.
        let stop = stop.max(0.) + 0.52 * stop.min(0.);
        let drive = [
            stop - 0.6 * catch,
            -0.51 * stop - 0.77 * catch,
            stop + 0.42 * catch,
            -0.82 * stop + 0.64 * catch,
            0.76 * stop + 0.27 * catch,
        ];
        // The short lobes of the upper modes partly cancel over the
        // radiating face. Keep the lower bending and twisting modes.
        let mut pressure = 0.;
        for ((mode, force), gain) in self
            .modes
            .iter_mut()
            .zip(drive)
            .zip([4.1, 6.0, 14.8, 13.7, 12.3])
        {
            // Catching the hammer restrains the rear of the key.
            if checked {
                mode.v *= 0.994;
                mode.q *= 0.994;
            }
            mode.step(force);
            pressure += gain * mode.q;
        }
        if self.remaining == 0 {
            self.clear();
        }
        pressure
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_and_catch_excite_the_wood_and_checking_shortens_the_ring() {
        let response = |stop, catch, checked| {
            let mut key = Key::new(60);
            let first = key.step(stop, catch, false);
            let mut late = 0.;
            for i in 1..TAIL {
                let x = key.step(0., 0., checked);
                if i >= 480 {
                    late += x * x;
                }
            }
            assert_eq!(key.step(0., 0., false), 0.);
            (first, late)
        };
        let (onset, ring) = response(0.1, 0., false);
        assert!(onset.abs() > 1e-3 && ring > 1e-4);
        assert!(response(0., -0.05, false).1 > 0.);
        assert!(response(0.1, 0., true).1 < 0.01 * ring);
        assert!(response(-0.1, 0., false).1 < 0.4 * ring);
    }

    #[test]
    fn clearing_a_moving_key_discards_its_motion_before_the_next_blow() {
        let mut key = Key::new(61);
        key.accelerate(0.4);
        assert_ne!(key.step(0., 0., false), 0.);
        key.clear();
        let mut fresh = Key::new(61);
        for k in [&mut key, &mut fresh] {
            k.accelerate(0.25);
        }
        for _ in 0..240 {
            assert_eq!(key.step(0., 0., false), fresh.step(0., 0., false));
        }
    }
}
