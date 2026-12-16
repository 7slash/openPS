//! Sample-free, fixed-rate concert grand. A host owns one Piano and applies
//! events between render calls. No allocation or locking in the audio path.
#![forbid(unsafe_code)]

mod acoustics;
mod strings;

use acoustics::{Air, Board};
use strings::Course;

pub const RATE: usize = 48_000;
const DT: f32 = 1. / RATE as f32;
pub const LOW: u8 = 21;
pub const HIGH: u8 = 108;

#[derive(Clone, Copy, Default)]
struct Pedals {
    sustain: f32,
    sostenuto: bool,
    soft: bool,
}

/// Each control is normalized to 0..=1.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub lid: f32,
    pub felt: f32,
    pub room: f32,
    pub volume: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lid: 1.,
            felt: 0.5,
            room: 0.46,
            volume: 0.72,
        }
    }
}

pub struct Piano {
    courses: Vec<Course>,
    pedals: Pedals,
    board: Board,
    air: Air,
    target: Settings,
    now: Settings,
    idle: bool,
    quiet: usize,
}

impl Default for Piano {
    fn default() -> Self {
        Self::new()
    }
}

impl Piano {
    pub fn new() -> Self {
        Self {
            courses: strings::keyboard(),
            pedals: Pedals::default(),
            board: Board::new(),
            air: Air::new(),
            now: Settings::default(),
            target: Settings::default(),
            idle: true,
            quiet: 0,
        }
    }

    pub fn configure(&mut self, settings: Settings) {
        let norm = |x: f32| if x.is_finite() { x.clamp(0., 1.) } else { 0. };
        self.target = Settings {
            lid: norm(settings.lid),
            felt: norm(settings.felt),
            room: norm(settings.room),
            volume: norm(settings.volume),
        };
        if self.idle {
            self.now = self.target;
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        if (LOW..=HIGH).contains(&note) {
            self.courses[(note - LOW) as usize].press(velocity.min(127), self.pedals.soft);
            self.idle = false;
            self.quiet = 0;
        }
    }

    pub fn note_off(&mut self, note: u8) {
        if (LOW..=HIGH).contains(&note) {
            self.courses[(note - LOW) as usize].release();
        }
    }

    /// MIDI damper (64), sostenuto (66), soft (67) and reset messages.
    pub fn pedal(&mut self, cc: u8, value: u8) {
        match cc {
            64 => self.pedals.sustain = value.min(127) as f32 / 127.,
            66 => {
                let pressed = value >= 64;
                if pressed != self.pedals.sostenuto {
                    for course in &mut self.courses {
                        course.captured = pressed && course.held;
                    }
                    self.pedals.sostenuto = pressed;
                }
            }
            67 => self.pedals.soft = value >= 64,
            120 => self.silence(),
            121 => {
                self.pedals = Pedals::default();
                for c in &mut self.courses {
                    c.captured = false;
                }
            }
            123 => {
                for c in &mut self.courses {
                    c.release();
                }
            }
            _ => {}
        }
    }

    pub fn silence(&mut self) {
        self.pedals = Pedals::default();
        for course in &mut self.courses {
            course.clear();
        }
        self.board.clear();
        self.air.clear();
        self.idle = true;
        self.quiet = 0;
    }

    pub fn render(&mut self, buffer: &mut [[f32; 2]]) {
        if self.idle {
            buffer.fill([0.; 2]);
            return;
        }
        for output in buffer.iter_mut() {
            let s = &mut self.now;
            s.lid += 0.00032 * (self.target.lid - s.lid);
            s.room += 0.002 * (self.target.room - s.room);
            s.felt += 0.002 * (self.target.felt - s.felt);
            s.volume += 0.002 * (self.target.volume - s.volume);
            let stiffness = (0.45 + s.felt * 1.1).powi(2);
            let mut force = [0.; 2];
            let mut action = [0.; 2];
            let [l, r] = self.board.velocity;
            for (index, course) in self.courses.iter_mut().enumerate() {
                let [a, b] = course.weights;
                let (f, k) = course.step(a * l + b * r, self.pedals, stiffness);
                force[0] += a * f;
                force[1] += b * f;
                if k.abs() > 1e-7 {
                    self.board.excite_case(index, k);
                    action[0] += a * k;
                    action[1] += b * k;
                }
            }
            let pressure = self.board.respond(force, action);
            let stereo = self.air.radiate(pressure, s.lid, s.room);
            // Check before the volume control so muting cannot kill a tail.
            let amplitude = stereo[0].abs().max(stereo[1].abs());
            if !stereo[0].is_finite() || !stereo[1].is_finite() {
                self.silence();
                buffer.fill([0.; 2]);
                return;
            }
            self.quiet = if amplitude < 0.00005 {
                self.quiet.saturating_add(1)
            } else {
                0
            };
            *output = stereo.map(|x| {
                let level = x * s.volume * s.volume * 0.0225;
                // Linear to -3 dBFS, then a continuous soft knee.
                let excess = (level.abs() - 0.7).max(0.);
                level.signum() * (level.abs().min(0.7) + excess / (1. + excess / 0.29))
            });
        }
        if self.quiet > 2 * RATE && !self.courses.iter().any(|c| c.held || c.captured) {
            let pedals = self.pedals;
            self.silence();
            self.pedals = pedals;
        }
    }
}
