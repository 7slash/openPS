//! An individual damper head rides on the higher of the tray and key tail.
//! It can leave both supports, touch a subset of the wires, then lift clear
//! again as their vibration dies away. All lengths and speeds are in SI units.
use super::{DT, Wire};

const GRAVITY: f32 = 9.81;
// Estimated compression when the strings support the full head weight.
const SEATED: f32 = 0.00038;

pub(super) struct Damper {
    height: f32,
    speed: f32,
    inv_mass: f32,
    spring: f32,
    drag: f32,
    regulation: f32,
    pub(super) shear: f32,
    load: [f32; 3],
    sleeping: bool,
}

impl Damper {
    pub(super) fn new(note: u8, count: usize) -> Self {
        // Effective head/lever inertia and felt compliance are estimates.
        // Bass heads have longer, heavier felts. The combined contact
        // force at SEATED balances gravity regardless of string count.
        let rank = (note as f32 - 21.).max(0.) / 67.;
        // Only the part of the head moving with the contact patches
        // loads the wire modes. Estimate less participating mass as the
        // long wedges give way to shallow pads on much lighter wires.
        // Scale stiffness and drag with that mass below, so free fall,
        // resting compression and the pedal clearance stay the same.
        let participation = super::curve(
            note,
            &[(21, 1.), (55, 1.), (64, 0.19), (82, 0.122), (88, 0.06)],
        );
        let mass = (0.016 - 0.008 * rank.min(1.)) * participation;
        let share = 1. / count as f32;
        let spring = mass * GRAVITY / SEATED;
        Self {
            height: -SEATED,
            speed: 0.,
            inv_mass: mass.recip(),
            spring: spring * share,
            drag: 0.84 * (mass * spring).sqrt() * share,
            regulation: 0.49 + 0.025 * rank + 0.018 * (2.39 * note as f32).sin(),
            // Wedges between bass strings grip the sides more firmly
            // than flatter pads in the upper register.
            shear: super::curve(note, &[(21, 0.79), (40, 0.69), (58, 0.38), (88, 0.31)]),
            load: [1.; 3],
            sleeping: true,
        }
    }

    pub(super) fn settle(&mut self, lift: f32) {
        self.height = self.support(lift).max(-SEATED);
        self.speed = 0.;
        self.load = [(-self.height / SEATED).clamp(0., 1.); 3];
        self.sleeping = self.height <= -SEATED;
    }

    /// Height above the strings relative to a fully lifted head.
    pub(super) fn travel(&self) -> f32 {
        (self.height / self.support(1.)).clamp(0., 1.)
    }

    pub(super) fn can_rest(&self, lift: f32) -> bool {
        self.support(lift) <= -SEATED
    }

    // The controller is normalized. Give the central region finer travel
    // around the point where a stationary wire just clears the felt.
    fn support(&self, lift: f32) -> f32 {
        let t = lift - self.regulation;
        t * (0.0014 + 0.020 * t * t)
    }

    pub(super) fn raise(&mut self) {
        // A key-down event arrives near escapement, after damper lift.
        self.height = self.support(1.);
        self.speed = 0.;
        self.load = [0.; 3];
        self.sleeping = false;
    }

    // Unilateral viscoelastic felt. Both terms vanish at separation.
    // The area grows with compression until the whole patch bears load.
    fn pressure(&self, compression: f32, speed: f32) -> f32 {
        let area = (compression / SEATED).clamp(0., 1.);
        area * (self.spring * compression + self.drag * speed).max(0.)
    }

    // The wire can slide across the surface when the head is barely
    // grazing it. Deeper contact wraps the fibres around its sides.
    pub(super) fn loss(&self, area: f32, mute: f32) -> [f32; 2] {
        let normal = area * mute;
        [normal, normal * self.shear * (0.18 + 0.82 * area)]
    }

    // None means the resting head and its wires can remain asleep.
    pub(super) fn step(&mut self, lift: f32, wires: &mut [Wire], full: bool) -> Option<[f32; 3]> {
        let floor = self.support(lift);
        if self.sleeping && floor <= -SEATED {
            return None;
        }
        self.sleeping = false;
        if lift >= 1. {
            self.raise();
            return Some(self.load);
        }

        let mut reaction = 0.;
        // The wire coordinates exclude the slowly changing static sag
        // under the head. Subtract the load on a stationary wire and
        // transmit a small part of the seating velocity through the felt.
        const SEATING_TRANSFER: f32 = 0.002;
        let rest = self.pressure(-self.height, -(1. - SEATING_TRANSFER) * self.speed);
        let prior = self.height;
        for (i, w) in wires.iter_mut().enumerate() {
            // Average displacement under the pad, projecting both ways
            // through the same transverse modes. Use up to 12 partials
            // on played strings, four on sympathetic ones. Distributed
            // felt loss in Wire::advance acts on the entire spectrum.
            let groups = if full { w.vertical_groups.min(3) } else { 1 };
            let modes = &mut w.modes[..groups];
            // Sample both faces before applying either impulse. Each
            // carries half the stiffness and drag. Their combined
            // force supports the same mass as a continuous flat pad.
            let mut area = 0.;
            let dv = w.damper_shape.each_ref().map(|pad| {
                let (mut x, mut v) = (0., 0.);
                for (m, shapes) in modes.iter().zip(pad) {
                    for (j, shape) in shapes.iter().enumerate() {
                        x += shape * m.q[j] * m.inverse_omega[j];
                        v += shape * m.v[j];
                    }
                }
                let depth = x - self.height;
                let force = self.pressure(depth, v - self.speed);
                reaction += 0.5 * force;
                area += 0.5 * (depth / SEATED).clamp(0., 1.);
                0.5 * (rest - force) * DT * w.inv_mass
            });
            // Give the compressed area on each wire about a millisecond
            // to settle, even when one side has just lost contact.
            self.load[i] += 0.018 * (area - self.load[i]);
            if self.load[i] < 1e-8 {
                self.load[i] = 0.;
            }
            let [front, rear] = &w.damper_shape;
            for ((m, f), r) in modes.iter_mut().zip(front).zip(rear) {
                for j in 0..4 {
                    m.v[j] += f[j] * dv[0] + r[j] * dv[1];
                }
            }
        }

        // Semi-implicit free fall. A support can lift the head or arrest
        // its fall but cannot pull it down onto the strings.
        self.speed += DT * (reaction * self.inv_mass - GRAVITY - 9. * self.speed);
        self.height += self.speed * DT;
        if self.height < floor {
            self.height = floor;
            self.speed = 0.;
        }
        if prior < 0. && self.height >= 0. {
            // A little adhesion as the last compressed fibres let go.
            let impulse = 0.000009 * ((self.height - prior) / DT).min(0.12);
            for w in wires {
                let dv = impulse * w.inv_mass;
                for pad in &w.damper_shape {
                    for (u, shape) in w.modes[0].v.iter_mut().zip(pad[0]) {
                        *u += shape * (0.5 * dv);
                    }
                }
            }
        }
        Some(self.load)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Make;
    use crate::strings::{Course, Scale};

    fn course(note: u8) -> Course {
        Course::new(note, Scale::new(note, Make::Yamaha.traits()), Make::Yamaha)
    }

    #[test]
    fn a_node_under_the_middle_of_the_pad_still_makes_contact() {
        let mut c = course(60);
        let lift = 0.57;
        c.settle_damper(lift);
        let wire = &mut c.wires[0];
        // Opposite, equally large excursions under the two faces
        // would cancel if averaged before the unilateral contact.
        wire.damper_shape[0][0][0] = 0.5;
        wire.damper_shape[1][0][0] = -0.5;
        wire.modes[0].q[0] = 2. * (c.damper.height + SEATED) / wire.modes[0].inverse_omega[0];
        let load = c.damper.step(lift, &mut c.wires, true).unwrap();
        assert!((load[0] - 0.009).abs() < 1e-6);
        assert!(c.wires[0].modes[0].v[0] < 0.);
    }

    #[test]
    fn partial_lift_frees_sideways_motion_first() {
        let head = Damper::new(72, 3);
        let [normal, side] = head.loss(1., 1.);
        let [grazing, slip] = head.loss(0.25, 1.);
        assert!(slip > 0. && slip / grazing < side / normal);
        assert!(side < Damper::new(32, 2).loss(1., 1.)[1]);
        assert_eq!(head.loss(0., 1.), [0.; 2]);
    }

    #[test]
    fn a_large_excursion_moves_the_head_and_excites_other_partials() {
        let mut c = course(52);
        let lift = 0.57;
        c.settle_damper(lift);
        let floor = c.damper.height;
        assert!(floor > 0.);
        // Displace only the fundamental through a fraction of the gap.
        let x = c.wires[0].damper_shape[0][0][0] * c.wires[0].modes[0].inverse_omega[0];
        c.wires[0].modes[0].q[0] = 0.5 * floor / x;
        assert_eq!(c.damper.step(lift, &mut c.wires, true), Some([0.; 3]));
        assert_eq!(c.wires[0].modes[0].v, [0.; 4]);
        // The same pad now sees enough compression to lift the mass.
        c.wires[0].modes[0].q[0] = (floor + 4. * SEATED) / x;
        let [a, b, d] = c.damper.step(lift, &mut c.wires, true).unwrap();
        assert!(a > 0. && b == 0. && d == 0.);
        assert!(c.damper.height > floor && c.damper.speed > 0.);
        assert!(c.wires[0].modes[0].v[0] < 0.);
        assert_ne!(c.wires[0].modes[1].v, [0.; 4]);
    }

    #[test]
    fn release_velocity_changes_the_time_of_seating() {
        let times = [0, 64, 127].map(|velocity| {
            let mut c = course(60);
            c.press(60, false);
            for _ in 0..4800 {
                c.step([0.; 3], 0., 1.);
            }
            c.release(velocity);
            (0..6000)
                .find(|_| {
                    c.step([0.; 3], 0., 1.);
                    c.damper.height < 0.
                })
                .unwrap()
        });
        assert!(times[0] > times[1] && times[1] > times[2], "{times:?}");
    }

    #[test]
    fn a_partly_lifted_damper_clears_the_ring_after_initial_contact() {
        let mut c = course(52);
        c.press(100, false);
        for _ in 0..4800 {
            c.step([0.; 3], 0., 1.);
        }
        c.release(64);
        let mut peak = 0_f32;
        for _ in 0..48000 {
            c.step([0.; 3], 0.57, 1.);
            peak = peak.max(c.damper.load[0]);
        }
        assert!(
            peak > 0.01 && c.damper.load == [0.; 3],
            "{peak} {:?}",
            c.damper.load
        );
        assert!(c.full && c.wires.iter().any(|w| w.modes[0].q[0] != 0.));
    }
}
