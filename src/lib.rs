//! Sample-free, fixed-rate concert grand. A host owns one Piano and applies
//! events between render calls. No allocation or locking in the audio path.
#![forbid(unsafe_code)]

mod acoustics;
mod make;
mod pedals;
mod strings;
mod voicing;

use acoustics::{Air, Board};
pub use make::Make;
use pedals::Trapwork;
use strings::Course;
use voicing::Voicing;

pub const RATE: usize = 48_000;
const DT: f32 = 1. / RATE as f32;
/// The lowest key of any piano. See `Make::low`.
pub const LOW: u8 = 12;
pub const HIGH: u8 = 108;
#[cfg(test)]
const A0: u8 = 21;
/// Keys from `LOW` to `HIGH`.
pub const KEYS: usize = (HIGH - LOW) as usize + 1;

#[derive(Clone, Copy, Default)]
struct Pedals {
    sustain: f32,
    sostenuto: bool,
    soft: bool,
}

/// Limits of `Settings::spot`: left and right, audience and beyond the tail.
pub const ROOM: [[f32; 2]; 2] = [acoustics::ACROSS, acoustics::ALONG];

/// Virtual stereo pickup. Does not change string motion or tuning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Position {
    #[default]
    Player,
    Strings,
    Hall,
    /// Two ears at `Settings::spot`.
    Free,
}

/// Continuous controls are normalized to 0..=1.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub position: Position,
    /// Place of the free listener in metres: to the right of the middle of
    /// the soundboard, and from there towards the tail. See `ROOM`.
    pub spot: [f32; 2],
    pub lid: f32,
    pub felt: f32,
    pub room: f32,
    pub volume: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            position: Position::Player,
            spot: acoustics::START,
            lid: 1.,
            felt: 0.5,
            room: 0.,
            volume: 0.72,
        }
    }
}

/// A complete set of strings at one pitch. Build it outside the audio thread
/// and hand it to `Piano::restring`.
pub struct Strings(Vec<Course>, Make);

impl Strings {
    /// Equal temperament with A4 at the given frequency in Hz.
    pub fn tuned(a4: f32, make: Make) -> Self {
        let a4 = if a4.is_finite() {
            a4.clamp(LOWEST_A4, HIGHEST_A4)
        } else {
            440.
        };
        Self(strings::keyboard(a4, make), make)
    }
}

pub const LOWEST_A4: f32 = 400.;
pub const HIGHEST_A4: f32 = 480.;

pub struct Piano {
    make: Make,
    low: u8,
    // The last sample of a replaced piano, on its way to zero.
    fading: [f32; 2],
    replaced: bool,
    courses: Vec<Course>,
    pedals: Pedals,
    trapwork: Trapwork,
    board: Board,
    air: Air,
    voicing: Voicing,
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
        Self::of(Make::default(), 440.)
    }

    pub fn of(make: Make, a4: f32) -> Self {
        Self {
            make,
            low: make.low(),
            fading: [0.; 2],
            replaced: false,
            courses: Strings::tuned(a4, make).0,
            pedals: Pedals::default(),
            trapwork: Trapwork::default(),
            board: Board::new(make),
            air: Air::new(),
            voicing: Voicing::new(make),
            now: Settings::default(),
            target: Settings::default(),
            idle: true,
            quiet: 0,
        }
    }

    pub fn configure(&mut self, settings: Settings) {
        let norm = |x: f32| if x.is_finite() { x.clamp(0., 1.) } else { 0. };
        self.target = Settings {
            position: settings.position,
            spot: settings.spot,
            lid: norm(settings.lid),
            felt: norm(settings.felt),
            room: norm(settings.room),
            volume: norm(settings.volume),
        };
        self.air.listen(settings.position, self.idle);
        self.air.place(settings.spot);
        if self.idle {
            self.now = self.target;
        }
    }

    pub fn make(&self) -> Make {
        self.make
    }

    /// Move the performance to another piano. The old one stops within a few
    /// milliseconds and is returned in place. No allocation.
    pub fn replace(&mut self, next: &mut Self) {
        next.configure(self.target);
        next.pedals = self.pedals;
        next.trapwork.settle(self.pedals);
        for course in &mut next.courses {
            course.settle_damper(self.pedals.sustain);
        }
        next.fading = self.fading;
        next.replaced = true;
        std::mem::swap(self, next);
    }

    /// Exchange the strings without interrupting the sound. Ringing notes
    /// glide to the new pitch. No allocation: the old set is returned in
    /// place, to be dropped elsewhere.
    pub fn restring(&mut self, strings: &mut Strings) {
        // The set may have been ordered before a change of piano.
        if strings.1 != self.make {
            return;
        }
        std::mem::swap(&mut self.courses, &mut strings.0);
        for (course, old) in self.courses.iter_mut().zip(&mut strings.0) {
            course.inherit(old);
        }
    }

    /// Current travel of each key, its damper head and its hammer, from
    /// the lowest key of this piano up. They range from 0 at rest to 1: the key down, the damper clear of
    /// its strings, the hammer against them.
    pub fn motion(&self) -> impl Iterator<Item = [f32; 3]> {
        self.courses.iter().map(Course::motion)
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        if (self.low..=HIGH).contains(&note) {
            self.courses[(note - self.low) as usize].press(velocity.min(127), self.pedals.soft);
            self.idle = false;
            self.quiet = 0;
        }
    }

    pub fn note_off(&mut self, note: u8) {
        self.note_off_with_velocity(note, 64);
    }

    /// MIDI Note Off, including how quickly the performer lets the key up.
    /// Use `note_off` when the controller does not report a release speed.
    pub fn note_off_with_velocity(&mut self, note: u8, velocity: u8) {
        if (self.low..=HIGH).contains(&note) {
            self.courses[(note - self.low) as usize].release(velocity.min(127));
        }
    }

    /// MIDI damper (64), sostenuto (66), soft (67) and reset messages.
    pub fn pedal(&mut self, cc: u8, value: u8) {
        let old = self.pedals;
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
            120 => return self.silence(),
            121 => {
                self.pedals = Pedals::default();
                for c in &mut self.courses {
                    c.captured = false;
                }
            }
            123 => {
                for c in &mut self.courses {
                    c.release(64);
                }
            }
            _ => {}
        }
        if self.pedals.sustain != old.sustain
            || self.pedals.sostenuto != old.sostenuto
            || self.pedals.soft != old.soft
        {
            self.idle = false;
            self.quiet = 0;
        }
    }

    pub fn silence(&mut self) {
        self.pedals = Pedals::default();
        for course in &mut self.courses {
            course.clear();
        }
        self.trapwork = Trapwork::default();
        self.board.clear();
        self.air.clear();
        self.voicing.clear();
        self.idle = true;
        self.quiet = 0;
    }

    pub fn render(&mut self, buffer: &mut [[f32; 2]]) {
        if self.idle {
            buffer.fill([0.; 2]);
            self.fade(buffer);
            return;
        }
        for output in buffer.iter_mut() {
            let s = &mut self.now;
            s.lid += 0.00032 * (self.target.lid - s.lid);
            s.room += 0.002 * (self.target.room - s.room);
            // Finish the fade at exact zero, so the room can sleep.
            if self.target.room == 0. && s.room < 1e-6 {
                s.room = 0.;
            }
            s.felt += 0.002 * (self.target.felt - s.felt);
            s.volume += 0.002 * (self.target.volume - s.volume);
            let stiffness = (0.45 + s.felt * 1.1).powi(2);
            let mut force = [0.; 8];
            let mut tension = [0.; 2];
            let mut lateral = [0.; 2];
            let mut bearing = [0.; 2];
            let mut duplex = [0.; 2];
            let mut action = [0.; 8];
            let mut keys = [0.; 2];
            let (lift, loads) = self.trapwork.step(self.pedals);
            // Project the lyre and rods onto the same rail as the action.
            for (index, load) in [47, 43, 39].into_iter().zip(loads) {
                if load.abs() > 1e-7 {
                    self.board.excite_case(index, load);
                    self.courses[index].bridge.drive(&mut action, 0.38 * load);
                }
            }
            let [fl, fr] = self.board.front;
            let [sl, sr] = self.board.side;
            // Every key hears the wires of all others across the bridge.
            // Leaving out its own pull keeps the decay of a single note.
            let common = (self.courses.iter()).map(|c| c.share * c.pull).sum::<f32>();
            for (index, course) in self.courses.iter_mut().enumerate() {
                let [a, b] = course.weights;
                let [c, d] = course.front_weights;
                course.neighbours = course.share * (common - course.share * course.pull);
                let load = course.step(
                    [
                        course.bridge.sample(&self.board.velocity),
                        c * fl + d * fr,
                        a * sl + b * sr,
                    ],
                    lift,
                    stiffness,
                );
                lateral[0] += a * load.lateral;
                lateral[1] += b * load.lateral;
                course.bridge.drive(&mut force, load.bridge);
                duplex[0] += c * load.duplex;
                duplex[1] += d * load.duplex;
                bearing[0] += c * load.bearing;
                bearing[1] += d * load.bearing;
                keys[0] += c * load.key;
                keys[1] += d * load.key;
                tension[0] += a * load.tension;
                tension[1] += b * load.tension;
                if load.rails[0].abs() + load.rails[1].abs() > 1e-7 {
                    self.board.excite_keybed(index, load.rails);
                }
                if load.action.abs() > 1e-7 {
                    self.board.excite_case(index, load.action);
                    course.bridge.drive(&mut action, load.action);
                }
            }
            self.air.couple(&self.board.velocity, &mut force, s.lid);
            let mut pressure = self
                .board
                .respond(force, action, bearing, tension, lateral, duplex);
            for (radiated, key) in pressure.case.iter_mut().zip(keys) {
                *radiated += key;
            }
            let stereo = self.voicing.step(
                self.air.radiate(pressure, s.lid, s.room),
                s.felt,
                self.air.bench(),
            );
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
                let level = x * s.volume * s.volume * 0.0255;
                // Linear to -3 dBFS, then a continuous soft knee.
                let excess = (level.abs() - 0.7).max(0.);
                level.signum() * (level.abs().min(0.7) + excess / (1. + excess / 0.29))
            });
        }
        self.fade(buffer);
        if self.quiet > 2 * RATE && !self.courses.iter().any(|c| c.held || c.captured) {
            let pedals = self.pedals;
            self.silence();
            self.pedals = pedals;
            self.trapwork.settle(pedals);
            for c in &mut self.courses {
                c.settle_damper(pedals.sustain);
            }
        }
    }

    // Without this step, the last sample of a replaced piano would click.
    fn fade(&mut self, buffer: &mut [[f32; 2]]) {
        // `replace` marks a new instrument by leaving the remainder here.
        if self.fading != [0.; 2] && self.replaced {
            for frame in buffer.iter_mut() {
                for (x, rest) in frame.iter_mut().zip(&mut self.fading) {
                    *x += *rest;
                    *rest *= 0.994;
                }
            }
            if self.fading.iter().all(|x| x.abs() < 1e-6) {
                self.replaced = false;
            }
        }
        if !self.replaced
            && let Some(&last) = buffer.last()
        {
            self.fading = last;
        }
    }
}
