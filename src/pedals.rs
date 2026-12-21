//! Pedal linkage motion. MIDI gives position requests, not impact forces.
//! Travel is normalized. Velocities are in full strokes per second.
use crate::{DT, Pedals};

#[derive(Default)]
struct Link {
    x: f32,
    speed: f32,
    stop: f32,
    force: f32,
}

impl Link {
    fn step(&mut self, target: f32, omega: f32) -> f32 {
        // A driven inertia, return spring and friction. Stop the linkage
        // at either felt bumper, transferring the remaining momentum.
        let old = self.speed;
        self.speed += omega * DT * (omega * (target - self.x) - 1.08 * old);
        self.x += self.speed * DT;
        if self.x >= 1. || self.x <= 0. {
            self.x = self.x.clamp(0., 1.);
            self.stop += self.speed;
            self.speed = 0.;
        } else if (target - self.x).abs() < 1e-6 && self.speed.abs() < 1e-4 {
            self.x = target;
            self.speed = 0.;
        }
        // Flex in the rod and compression of the felt spread the load.
        let transfer = self.stop * 0.034;
        self.stop -= transfer;
        self.force += 0.034 * (transfer - self.force);
        0.14 * self.force + 0.012 * (self.speed - old)
    }
}

#[derive(Default)]
pub(super) struct Trapwork {
    links: [Link; 3],
}

impl Trapwork {
    pub fn settle(&mut self, pedals: Pedals) {
        *self = Self::default();
        self.links[0].x = pedals.sustain;
        self.links[1].x = pedals.sostenuto as u8 as f32;
        self.links[2].x = pedals.soft as u8 as f32;
    }

    pub fn step(&mut self, pedals: Pedals) -> (f32, [f32; 3]) {
        let damper = self.links[0].step(pedals.sustain, 98.);
        let latch = self.links[1].step(pedals.sostenuto as u8 as f32, 126.);
        let shift = self.links[2].step(pedals.soft as u8 as f32, 75.);
        (self.links[0].x, [damper, 0.43 * latch, 0.78 * shift])
    }
}
