//! Modal solution of a stiff string. SI units throughout, except that the
//! felt law is expressed in millimetres to keep its coefficients readable.
use super::{DT, Pedals};
use std::f32::consts::{PI, TAU};

/// Approximate concert-grand scale. Interpolate physical dimensions in log
/// space so the unwound speaking lengths roughly halve with each octave.
struct Scale {
    hz: f32,
    length: f32,
    tension: f32,
    core_mm: f32,
    count: usize,
    hammer_g: f32,
    stiffness: f32,
    strike: f32,
}

fn curve(note: u8, knots: &[(u8, f32)]) -> f32 {
    for pair in knots.windows(2) {
        let [(lo, a), (hi, b)] = [pair[0], pair[1]];
        if note <= hi {
            return a * (b / a).powf((note - lo) as f32 / (hi - lo) as f32);
        }
    }
    knots.last().unwrap().1
}

impl Scale {
    fn new(note: u8) -> Self {
        let n = note as f32 - 69.0;
        let cents = if n < 0.0 {
            17.0 * (n / 48.0).powi(3)
        } else {
            31.0 * (n / 39.0).powi(3)
        };
        Self {
            hz: 440.0 * (n / 12.0 + cents / 1200.0).exp2(),
            length: curve(
                note,
                &[
                    (21, 2.04),
                    (32, 1.71),
                    (43, 1.31),
                    (48, 1.14),
                    (60, 0.64),
                    (72, 0.337),
                    (84, 0.178),
                    (96, 0.094),
                    (108, 0.050),
                ],
            ),
            tension: curve(
                note,
                &[
                    (21, 1210.),
                    (31, 1010.),
                    (43, 790.),
                    (60, 730.),
                    (96, 765.),
                    (108, 705.),
                ],
            ),
            core_mm: curve(
                note,
                &[
                    (21, 1.44),
                    (31, 1.21),
                    (43, 1.07),
                    (60, 1.00),
                    (84, 0.89),
                    (108, 0.77),
                ],
            ),
            count: match note {
                21..=29 => 1,
                30..=43 => 2,
                _ => 3,
            },
            hammer_g: curve(
                note,
                &[(21, 11.8), (48, 9.7), (69, 7.7), (90, 5.4), (108, 3.9)],
            ),
            // Total normal force in N at 1 mm compression.
            stiffness: curve(
                note,
                &[
                    (21, 24.),
                    (42, 72.),
                    (60, 270.),
                    (78, 1100.),
                    (96, 7200.),
                    (108, 27500.),
                ],
            ),
            strike: curve(
                note,
                &[
                    (21, 0.126),
                    (48, 0.116),
                    (72, 0.133),
                    (90, 0.107),
                    (108, 0.082),
                ],
            ),
        }
    }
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
    displacement: [f32; 4],
}

struct Wire {
    modes: Vec<Modes>,
    inv_mass: f32,
    contact_inv_mass: f32,
    axial: [f32; 4],
}

impl Wire {
    fn new(scale: &Scale, cents: f32) -> Self {
        let hz = scale.hz * (cents / 1200.).exp2();
        let young = 2.0e11;
        let bending = young * PI * (scale.core_mm * 0.001).powi(4) / 64.;
        let b = PI * PI * bending / (scale.tension * scale.length.powi(2));
        let speed = 2. * hz * scale.length / (1. + b).sqrt();
        let density = scale.tension / speed.powi(2); // effective kg/m, including winding
        let inv_mass = 2. / (density * scale.length);
        let mut modes = Vec::new();
        let mut contact_inv_mass = 0.;
        let mut lateral = Modes::default();
        let mut axial = [0.; 4];
        let area = PI * (scale.core_mm * 0.0005).powi(2);
        for i in 0..96 {
            let n = (i + 1) as f32;
            let dispersion = (1. + b * n * n).sqrt();
            let freq = hz * n * dispersion / (1. + b).sqrt();
            if freq > 15_000. {
                break;
            }
            let omega = TAU * freq;
            let patch = 0.0028 * (scale.hammer_g / 10.).sqrt();
            let contact = (PI * n * scale.strike).sin()
                * (-0.5 * (n * PI * patch / scale.length).powi(2)).exp();
            // Frequency-dependent losses in addition to energy leaving via the bridge.
            let loss = 0.15
                + 0.00032 * hz
                + 0.00020 * freq
                + 1.7e-7 * freq * freq
                + 0.012 * (n - 1.).powf(1.3);
            let decay = (-loss * DT).exp();
            let (s, c) = (omega * DT).sin_cos();
            let j = i % 4;
            if j == 0 {
                modes.push(Modes::default());
            }
            let m = &mut modes[i / 4];
            m.sin[j] = s * decay;
            m.cos[j] = c * decay;
            m.contact[j] = contact;
            m.displacement[j] = contact / omega;
            contact_inv_mass += inv_mass * contact * contact;
            // Transverse force at the far end is -T du/dx. Opposite
            // polarities for even and odd modes give the correct travel time.
            let sign = if i % 2 == 0 { 1. } else { -1. };
            m.port[j] = sign * scale.tension / (speed * dispersion);
            if i < 4 {
                // The second polarization is weakly excited by a slightly
                // oblique strike. Reduced bridge motion lets it ring on.
                let ratio = 1. + 0.00052 * (1. + 0.24 * cents);
                let (s, c) = (omega * DT * ratio).sin_cos();
                lateral.sin[j] = s * decay;
                lateral.cos[j] = c * decay;
                lateral.port[j] = 0.26 * m.port[j];
                lateral.contact[j] = -0.14 * contact;
                lateral.displacement[j] = lateral.contact[j] / (omega * ratio);
                contact_inv_mass += inv_mass * lateral.contact[j].powi(2);
                // Quasi-static extension from the integral of squared slope.
                // Retain low modes only, below half Nyquist before squaring.
                if freq < 11_500. {
                    axial[j] = 0.10 * young * area / (4. * (speed * dispersion).powi(2));
                }
            }
        }
        modes.push(lateral);
        Self {
            modes,
            inv_mass,
            contact_inv_mass,
            axial,
        }
    }

    fn at_hammer(&self) -> (f32, f32) {
        let (mut x, mut v) = (0., 0.);
        for m in &self.modes {
            for j in 0..4 {
                x += m.displacement[j] * m.q[j];
                v += m.contact[j] * m.v[j];
            }
        }
        (x, v)
    }

    #[inline]
    fn advance<const HIT: bool>(
        &mut self,
        velocity: f32,
        damping: f32,
        impulse: f32,
        full: bool,
    ) -> f32 {
        let back = velocity * self.inv_mass * DT;
        let dv = impulse * self.inv_mass;
        let mut force = [0.; 4];
        let len = if full { self.modes.len() } else { 1 };
        for m in &mut self.modes[..len] {
            for (j, f) in force.iter_mut().enumerate() {
                let q = m.q[j] - back * m.port[j];
                let v = if HIT {
                    m.v[j] + dv * m.contact[j]
                } else {
                    m.v[j]
                };
                m.q[j] = damping * (m.cos[j] * q + m.sin[j] * v);
                m.v[j] = damping * (m.cos[j] * v - m.sin[j] * q);
                *f += m.port[j] * m.q[j];
            }
        }
        let mut total = force.iter().sum::<f32>();
        for j in 0..4 {
            total += self.axial[j] * self.modes[0].q[j].powi(2);
        }
        total
    }

    fn clear(&mut self) {
        for m in &mut self.modes {
            m.q = [0.; 4];
            m.v = [0.; 4];
        }
    }
}

#[derive(Default)]
struct Action {
    hammer_x: f32,
    speed: f32,
    felt_energy: f32,
    travel: f32,
    active: bool,
    impact: f32,
    key_x: f32,
    key_speed: f32,
    shifted: bool,
}

pub(super) struct Course {
    wires: Vec<Wire>,
    scale: Scale,
    action: Action,
    pub held: bool,
    pub captured: bool,
    pub weights: [f32; 2],
    undamped: bool,
    damper: f32,
    mute: f32,
    full: bool,
    quiet_steps: u32,
}

impl Course {
    pub fn new(note: u8) -> Self {
        let scale = Scale::new(note);
        let spread = curve(
            note,
            &[(21, 1.6), (51, 1.2), (69, 0.9), (93, 0.43), (108, 0.31)],
        ) * (1. + 0.17 * (note as f32 * 4.1).sin());
        let offsets: &[f32] = match scale.count {
            1 => &[0.],
            2 => &[-0.66, 0.66],
            _ => &[-1., 0.09, 0.91],
        };
        let wires = offsets
            .iter()
            .map(|d| Wire::new(&scale, d * spread))
            .collect();
        let angle = 0.26 + 1.05 * (note - 21) as f32 / 87.;
        Self {
            wires,
            scale,
            action: Action::default(),
            held: false,
            captured: false,
            weights: [angle.cos(), angle.sin()],
            undamped: note >= 89,
            damper: 1.,
            mute: curve(note, &[(21, 23.), (45, 40.), (72, 67.), (88, 88.)]) * DT,
            full: false,
            quiet_steps: 0,
        }
    }

    pub fn press(&mut self, velocity: u8, soft: bool) {
        self.held = true;
        self.full = true;
        self.quiet_steps = 0;
        let speed = 0.24 + 4.9 * (velocity as f32 / 127.).powf(1.55);
        // Input arrives near escapement. Simulate the last fraction of key
        // dip, not the whole stroke a MIDI player has already performed.
        self.action = Action {
            speed: if soft { speed * 0.79 } else { speed },
            hammer_x: -0.00145,
            travel: 0.00085,
            key_x: 0.0091,
            key_speed: speed * 0.18,
            active: true,
            shifted: soft,
            ..Default::default()
        };
        self.damper = 0.;
    }

    pub fn release(&mut self) {
        if self.held {
            self.held = false;
            self.action.key_speed = -0.23;
        }
    }

    pub fn clear(&mut self) {
        for wire in &mut self.wires {
            wire.clear();
        }
        self.held = false;
        self.captured = false;
        self.action = Action::default();
        self.full = false;
        self.damper = 1.;
        self.quiet_steps = 0;
    }

    // Individual unilateral contacts share the same moving hammer. Estimate
    // compression at mid-step, accounting for displacement during the impulse.
    fn strike(&mut self, felt: f32) -> [f32; 3] {
        let mut impulses = [0.; 3];
        let (mut work, mut kinetic) = (0., 0.);
        let a = &mut self.action;
        let inv_h = 1000. / self.scale.hammer_g;
        let count = self.scale.count;
        let stiffness =
            self.scale.stiffness / count as f32 * felt * if a.shifted { 0.69 } else { 1. };
        for (i, wire) in self.wires.iter().enumerate() {
            if a.shifted && count > 1 && i == count - 1 {
                continue;
            }
            let (x, v) = wire.at_hammer();
            let relative = a.speed - v;
            let gap = (a.hammer_x - x + relative * DT * 0.5) * 1000.;
            if gap <= 0. {
                continue;
            }
            // Viscoelastic loss: unloading exerts less force than loading.
            let k = stiffness * (1. + 0.075 * relative).clamp(0.55, 1.55);
            let compliance = count as f32 / 3000.
                + 250. * DT * DT * (wire.contact_inv_mass + inv_h * count as f32);
            let mut compression = gap.min((gap / (compliance * k)).cbrt());
            for _ in 0..4 {
                let slope = compliance * k * compression * compression;
                compression = (gap + 2. * slope * compression) / (1. + 3. * slope);
            }
            // Bound roundoff in the solve by the available deflection.
            impulses[i] = DT * (k * compression.powi(3)).min(gap / compliance);
            work += impulses[i] * relative;
            kinetic += 0.5 * wire.contact_inv_mass * impulses[i].powi(2);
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
        let prev = a.speed;
        a.speed -= inv_h * impulses.iter().sum::<f32>() + 9.81 * DT;
        a.hammer_x += 0.5 * (a.speed + prev) * DT;
        if a.hammer_x < -0.002 && a.speed < 0. {
            a.active = false; // caught by backcheck
        }
        impulses
    }

    pub fn step(&mut self, bridge: f32, pedals: Pedals, felt: f32) -> (f32, f32) {
        let lift = if self.held || self.captured || self.undamped {
            1.
        } else {
            pedals.sustain
        };
        if !self.full && lift <= 0. && self.damper == 1. {
            return (0., 0.);
        }
        let target = (1. - lift).powi(3);
        self.damper += (target - self.damper) * 0.004;
        let damping = 1. - self.mute * self.damper;
        // Stop traversing the entire spectrum once a closed damper has
        // attenuated it by at least 100 dB. Open idle courses retain their
        // first four partials for sympathetic motion.
        if target > 0.97 {
            self.quiet_steps += 1;
            if self.quiet_steps as f32 * self.mute > 13. {
                self.clear();
                return (0., 0.);
            }
        } else {
            self.quiet_steps = 0;
        }

        let a = &mut self.action;
        if a.key_speed != 0. {
            a.key_x += a.key_speed * DT;
            if a.key_x >= 0.010 || a.key_x <= 0. {
                a.key_x = a.key_x.clamp(0., 0.01);
                a.impact += a.key_speed;
                a.key_speed = 0.;
            }
        }
        let knock = a.impact;
        a.impact *= 0.92;
        if a.travel > 0. {
            a.travel -= a.speed * DT;
            if a.travel <= 0. {
                // Never insert a new hammer inside an already vibrating
                // wire. On a restrike the excursion can exceed let-off.
                for wire in &self.wires {
                    a.hammer_x = a.hammer_x.min(wire.at_hammer().0);
                }
            }
        }
        let mut force = 0.;
        if a.active && a.travel <= 0. {
            let impulses = self.strike(felt);
            for (i, wire) in self.wires.iter_mut().enumerate() {
                force += wire.advance::<true>(bridge, damping, impulses[i], true);
            }
        } else {
            for wire in &mut self.wires {
                force += wire.advance::<false>(bridge, damping, 0., self.full);
            }
        }
        (force, knock)
    }
}

#[cfg(test)]
mod tests {
    use crate::{LOW, Piano, RATE};

    #[test]
    fn unstruck_open_strings_pick_up_energy_through_the_bridge() {
        let mut piano = Piano::new();
        piano.pedal(64, 127);
        piano.note_on(48, 92);
        piano.render(&mut vec![[0.; 2]; RATE / 4]);
        let energy = |note: u8| {
            let course = &piano.courses[(note - LOW) as usize];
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
