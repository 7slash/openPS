#![forbid(unsafe_code)]
use super::canvas::{Align::*, Canvas, Font::*, mix};
use super::grand::{Angle, Lid, Portrait, Pose};
use super::recording::{Recorder, Status};
use super::window::{self, Event};
use crate::input;
use openps::{HIGH, KEYS, LOW, Make, Position, Settings};
use std::f64::consts::PI;
use std::sync::atomic::Ordering::Relaxed;

const BG: u32 = 0x191b1c;
const BAR: u32 = 0x121415;
const GOLD: u32 = 0xebc58b;
const WHITE: u32 = 0xebeae5;
const DIM: u32 = 0xa6a9a9;
const EDGE: u32 = 0x383b3c;
const RED: u32 = 0xf08075;
// Key codes are physical positions, numbered as in macOS (kVK_ANSI_A = 0).
const RECORD_KEY: u16 = 15; // kVK_ANSI_R
const ANGLES: [(Angle, &str); 3] = [
    (Angle::Side, "Side"),
    (Angle::Front, "Front"),
    (Angle::Action, "Action"),
];
const POSITIONS: [(Position, &str); 4] = [
    (Position::Player, "Player"),
    (Position::Strings, "Strings"),
    (Position::Hall, "Hall"),
    (Position::Free, "Free"),
];
const VELOCITY: u8 = 82;
const CODES: [u16; 18] = [
    0, 13, 1, 14, 2, 3, 17, 5, 16, 4, 32, 38, 40, 31, 37, 35, 41, 39,
];
const LABELS: [&str; 18] = [
    "A", "W", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K", "O", "L", "P", ";", "'",
];
const PEDALS: [(u8, &str, &str); 3] = [
    (67, "Soft", "C"),
    (66, "Sostenuto", "V"),
    (64, "Sustain", "Space"),
];
const PEDAL_CODES: [u16; 3] = [8, 9, 49];

pub fn black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

#[derive(Clone, Copy)]
struct Layout {
    scale: f64,
    w: f64,
    h: f64,
    camera: Angle,
    make: Make,
}
impl Layout {
    fn new(width: f64, height: f64, camera: Angle, make: Make) -> Self {
        let scale = (width / 1140.).min(height / 745.);
        Self {
            scale,
            w: width / scale,
            h: height / scale,
            camera,
            make,
        }
    }
    fn cy(self) -> f64 {
        (self.keyboard() - 58.) / 2.
    }
    fn keyboard(self) -> f64 {
        match self.camera {
            Angle::Side | Angle::Action => self.h - 171.,
            Angle::Front => self.h,
        }
    }
    fn strip(self) -> f64 {
        self.keyboard() - 38.
    }
    fn rail(self) -> f64 {
        self.strip() - 64.
    }
    fn play(self) -> f64 {
        self.w * 0.35
    }
    fn timeline(self) -> (f64, f64) {
        (self.play() + 134., self.w - 245.)
    }
    fn dial(self, i: usize) -> (f64, f64) {
        (self.w - 209., self.cy() - 138. + i as f64 * 92.)
    }
    /// Two rows of two buttons, in the order of `Make::ALL`.
    fn makes(self) -> [(f64, f64); 4] {
        let y = self.cy() - 116.;
        [(50., y), (164., y), (50., y + 31.), (164., y + 31.)]
    }
    fn angle(self) -> f64 {
        self.cy() - 28.
    }
    fn lid(self) -> f64 {
        self.cy() + 45.
    }
    /// Plan of the room for the free listening position.
    fn map(self) -> Map {
        let [[left, right], [low, high]] = openps::ROOM.map(|r| r.map(f64::from));
        Map {
            x: 290. - left * Map::SCALE,
            y: 108. + high * Map::SCALE,
            left,
            right,
            low,
            high,
        }
    }
    fn pickup(self) -> f64 {
        self.cy() + 135.
    }
    fn pedal(self, i: usize) -> (f64, f64) {
        let x = self.w * 0.5 - 67.;
        [(x - 190., 95.), (x - 86., 132.), (x + 55., 135.)][i]
    }
    fn record(self) -> f64 {
        self.w - 359.
    }
    fn portrait(self) -> Portrait {
        let available = self.rail() - 27. - 65.;
        let center = 65. + available / 2.;
        let (scale, y) = match self.camera {
            Angle::Action => (((self.w - 570.) / 650.).min(available / 395.), center),
            Angle::Side => (((self.w - 580.) / 460.).min(available / 380.), center),
            Angle::Front => {
                // The pedal tips are 244 points below the camera centre at
                // unit scale. Keep them clear of the transport on wide screens.
                let size = ((self.w - 560.) / 580.).min(available / 480.);
                let bottom = self.rail() - 27.;
                (size, (center + 12. * size).min(bottom - 258. * size))
            }
        };
        Portrait::new(self.make, self.camera, (self.w / 2. + 4., y), scale)
    }
    fn keys(self) -> impl Iterator<Item = (u8, f64, f64, f64)> {
        let range = self.make.low()..=HIGH;
        let naturals = range.clone().filter(|&n| !black(n)).count();
        let step = (self.w - 48.) / naturals as f64;
        let mut i = 0;
        range.map(move |n| {
            let x = 24. + i as f64 * step;
            if black(n) {
                (n, x - 0.317 * step, step * 0.634, 93.)
            } else {
                i += 1;
                (n, x, step, 151.)
            }
        })
    }
    fn hit(self, x: f64, y: f64) -> Option<(u8, f64)> {
        if self.camera == Angle::Front {
            return self.portrait().key_at(x, y);
        }
        if self.camera == Angle::Action
            && y < self.keyboard()
            && let Some(hit) = self.portrait().key_at(x, y)
        {
            return Some(hit);
        }
        let top = self.keyboard();
        self.keys()
            .filter(|&(_, left, w, h)| x >= left && x < left + w && y >= top && y <= top + h)
            .max_by_key(|&(n, _, _, _)| black(n))
            .map(|(n, _, _, h)| (n, (y - top) / h))
    }
}

/// A plan of the room, seen from above, with the keyboard at the bottom.
#[derive(Clone, Copy)]
struct Map {
    // Where the middle of the soundboard is on the screen.
    x: f64,
    y: f64,
    // Limits in metres.
    left: f64,
    right: f64,
    low: f64,
    high: f64,
}

impl Map {
    const SCALE: f64 = 22.; // points per metre

    fn point(self, x: f64, y: f64) -> (f64, f64) {
        (self.x + x * Self::SCALE, self.y - y * Self::SCALE)
    }
    fn frame(self) -> [f64; 4] {
        let (x, y) = self.point(self.left, self.high);
        let size = |a: f64, b: f64| (b - a) * Self::SCALE;
        [x, y, size(self.left, self.right), size(self.low, self.high)]
    }
    /// The title above the plan belongs to it.
    fn covers(self, x: f64, y: f64) -> bool {
        let [left, top, w, h] = self.frame();
        (left - 10. ..left + w + 10.).contains(&x) && (top - 34. ..top + h + 10.).contains(&y)
    }
    fn spot(self, x: f64, y: f64) -> [f32; 2] {
        [
            ((x - self.x) / Self::SCALE).clamp(self.left, self.right) as f32,
            ((self.y - y) / Self::SCALE).clamp(self.low, self.high) as f32,
        ]
    }

    fn draw(self, c: &Canvas, spot: [f32; 2], lid: f32) {
        let [x, y, w, h] = self.frame();
        c.round(x - 11., y - 35., w + 22., h + 46., 8., EDGE);
        c.round(x - 10., y - 34., w + 20., h + 44., 7., 0x161819);
        c.text("Free room", (x, y - 13.), 13., Bold, Left, WHITE);
        let [u, v] = spot.map(f64::from);
        // To the nearest point of the keyboard, case or tail.
        let (dx, dy) = ((u.abs() - 0.78).max(0.), (-0.62 - v).max(v - 2.).max(0.));
        let away = dx.hypot(dy);
        let label = if away < 0.05 {
            "at the piano".to_owned()
        } else {
            format!("{away:.1} m away")
        };
        c.text(&label, (x + w, y - 13.), 12., Normal, Right, GOLD);
        c.round(x, y, w, h, 4., 0x232728);
        for k in 1..=((self.high - self.low) as i32) {
            c.rect(
                x,
                self.point(0., self.low + f64::from(k)).1,
                w,
                1.,
                0x2a2f30,
            );
        }
        for k in 1..((self.right - self.left) as i32) {
            c.rect(
                self.point(self.left + f64::from(k), 0.).0,
                y,
                1.,
                h,
                0x2a2f30,
            );
        }
        let shape = |points: &[(f64, f64)]| -> Vec<_> {
            points.iter().map(|&(x, y)| self.point(x, y)).collect()
        };
        // Straight side in the bass, the bentside in the treble.
        c.poly(
            &shape(&[
                (-0.78, -0.62),
                (-0.78, 1.7),
                (-0.7, 1.92),
                (-0.5, 2.),
                (-0.28, 1.95),
                (-0.1, 1.75),
                (0., 1.4),
                (0.12, 1.),
                (0.4, 0.62),
                (0.68, 0.36),
                (0.78, 0.1),
                (0.78, -0.62),
            ]),
            0x050606,
        );
        if lid > 0. {
            // The inside, visible under the raised lid.
            c.poly(
                &shape(&[
                    (-0.68, -0.2),
                    (-0.68, 1.65),
                    (-0.5, 1.88),
                    (-0.3, 1.82),
                    (-0.1, 1.35),
                    (0.05, 0.93),
                    (0.35, 0.53),
                    (0.68, 0.1),
                    (0.68, -0.2),
                ]),
                if lid > 0.5 { 0xb9793f } else { 0x7a5230 },
            );
            c.line(&shape(&[(-0.78, -0.3), (-0.78, 1.7)]), 2., GOLD);
        }
        let (a, b) = (self.point(-0.68, -0.38), self.point(0.68, -0.58));
        c.rect(a.0, a.1, b.0 - a.0, b.1 - a.1, WHITE);
        // The head from above, nose towards the tail, with both ears.
        let (u, v) = self.point(u, v);
        c.circle(u, v, 11.5, 0x161819);
        c.circle(u - 8., v + 0.5, 3., GOLD);
        c.circle(u + 8., v + 0.5, 3., GOLD);
        c.poly(
            &[(u - 3.2, v - 6.5), (u, v - 11.5), (u + 3.2, v - 6.5)],
            GOLD,
        );
        c.circle(u, v, 8., GOLD);
        c.circle(u, v + 0.8, 5.4, 0x6b5232);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    None,
    Keys,
    Head,
    Volume,
    Seek(u32),
    Curve(f64, i8),
    Dial(usize, f64, f64),
    Pitch(f64, f64),
}

const STANDARD_PITCH: f64 = 440.;

fn whole_hertz(hz: f64) -> f64 {
    hz.round()
        .clamp(openps::LOWEST_A4.into(), openps::HIGHEST_A4.into())
}

fn saved_path(name: &str) -> Option<std::path::PathBuf> {
    let (base, folder) = if cfg!(windows) {
        ("APPDATA", "openPS")
    } else {
        ("HOME", "Library/Application Support/openPS")
    };
    let base = std::path::PathBuf::from(std::env::var_os(base)?);
    Some(base.join(folder).join(name))
}

fn save(name: &str, value: impl ToString) -> std::io::Result<()> {
    if let Some(path) = saved_path(name) {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, value.to_string())?;
    }
    Ok(())
}

pub struct Ui {
    pub devices: Option<usize>,
    pub settings: Settings,
    layout: Layout,
    base: u8,
    velocity: u8,
    curve: i8,
    last: u8,
    drag: Drag,
    mouse: Option<u8>,
    held: [bool; KEYS],
    pose: Pose,
    lid: Lid,
    pitch: f64,
    pub tuner: std::sync::Arc<super::Tuner>,
    key_notes: [Option<u8>; 18],
    latches: [bool; 3],
    pedal_keys: [bool; 3],
    pedals: [u8; 3],
    meter: f64,
    help: bool,
    recorder: Recorder,
    player: super::player::Controller,
    hover: bool,
    remember: bool,
}

impl Ui {
    pub fn new(recorder: Recorder, player: super::player::Controller) -> Self {
        Self {
            recorder,
            player,
            hover: false,
            remember: true,
            devices: Some(0),
            settings: super::play_settings(),
            layout: Layout::new(1140., 745., Angle::Side, Make::default()),
            base: 60,
            velocity: VELOCITY,
            curve: 0,
            last: 0,
            drag: Drag::None,
            mouse: None,
            held: [false; KEYS],
            pose: Pose::REST,
            lid: Lid::at(super::play_settings().lid),
            pitch: STANDARD_PITCH,
            tuner: super::Tuner::new(),
            key_notes: [None; 18],
            latches: [false; 3],
            pedal_keys: [false; 3],
            pedals: [0; 3],
            meter: 0.,
            help: false,
        }
    }
    pub fn load_curve(&mut self) {
        self.curve = saved_path("midi-curve")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| s.trim().parse::<i8>().ok())
            .unwrap_or(0)
            .clamp(-100, 100);
        input::set_curve(self.curve);
    }

    /// Restore the saved piano and concert pitch before playback starts.
    pub fn load_piano(&mut self) {
        let saved = |name| saved_path(name).and_then(|p| std::fs::read_to_string(p).ok());
        if let Some(make) = saved("piano").and_then(|s| Make::named(s.trim())) {
            self.layout.make = make;
        }
        if let Some(hz) = saved("concert-pitch").and_then(|s| s.trim().parse().ok()) {
            self.pitch = whole_hertz(hz);
        }
    }
    pub fn piano(&self) -> openps::Piano {
        openps::Piano::of(self.layout.make, self.pitch as f32)
    }
    fn choose(&mut self, make: Make) {
        if make == self.layout.make {
            return;
        }
        self.blur();
        self.layout.make = make;
        self.tuner.change(make, self.pitch as f32);
        if self.remember
            && let Err(err) = save("piano", make.name())
        {
            eprintln!("Could not save the choice of piano: {err}");
        }
    }
    /// A4 in whole hertz. Ringing strings glide to the new pitch.
    fn set_pitch(&mut self, hz: f64) {
        let hz = whole_hertz(hz);
        if hz != self.pitch {
            self.pitch = hz;
            self.tuner.request(self.layout.make, hz as f32);
        }
    }
    fn save_pitch(&self) {
        if let Err(err) = save("concert-pitch", self.pitch) {
            eprintln!("Could not save the concert pitch: {err}");
        }
    }

    pub fn handle(&mut self, e: Event) {
        let s = self.layout.scale;
        match e {
            Event::Draw {
                canvas,
                width,
                height,
            } => {
                self.layout = Layout::new(width, height, self.layout.camera, self.layout.make);
                let scale = self.layout.scale;
                canvas.group([scale, 0., 0., scale, 0., 0.], || self.draw(canvas));
            }
            Event::Midi(path) => {
                self.help = false;
                self.up();
                self.player.load(path);
                window::redraw();
            }
            Event::HoverMidi(hover) => {
                self.hover = hover;
                window::redraw();
            }
            Event::Tick => {
                let advance = self.player.tick();
                let peak = f32::from_bits(super::PEAK.swap(0, Relaxed)) as f64;
                let meter = peak.sqrt().max(self.meter * 0.87);
                let held = std::array::from_fn(|i| input::held(i as u8 + LOW));
                let pedals = PEDALS.map(|(cc, _, _)| input::pedal_value(cc));
                let last = input::last_strike();
                self.tuner.collect();
                let motion: [[f64; 3]; KEYS] = std::array::from_fn(super::motion);
                let target = Pose {
                    held,
                    keys: motion.map(|m| m[0]),
                    dampers: motion.map(|m| m[1]),
                    hammers: motion.map(|m| m[2]),
                    pedals: pedals.map(|v| f64::from(v) / 127.),
                };
                let lid = self.lid.follow(self.settings.lid);
                let moving = lid || self.pose != target;
                self.pose.follow(&target);
                if self.recorder.tick()
                    || advance
                    || moving
                    || held != self.held
                    || pedals != self.pedals
                    || last != self.last
                    || (meter * 41.).round() != (self.meter * 41.).round()
                {
                    window::redraw();
                }
                self.meter = meter;
                self.held = held;
                self.pedals = pedals;
                self.last = last;
            }
            Event::Down(x, y) => self.down(x / s, y / s),
            Event::Drag(x, y) => self.motion(x / s, y / s),
            Event::Up(x, _y) => {
                if matches!(self.drag, Drag::Seek(_)) {
                    self.player.seek(self.seek_position(x / s));
                }
                self.up();
            }
            Event::Key(code, down) => self.key(code, down),
            Event::Blur => self.blur(),
            Event::Quit => self.recorder.finish(),
        }
    }
    fn save_curve(&self) {
        if let Err(err) = save("midi-curve", self.curve) {
            eprintln!("Could not save MIDI curve: {err}");
        }
    }
    fn up(&mut self) {
        if matches!(self.drag, Drag::Curve(..)) {
            self.save_curve();
        }
        if matches!(self.drag, Drag::Pitch(..)) {
            self.save_pitch();
        }
        if let Some(n) = self.mouse.take() {
            input::mouse(n, 0);
        }
        self.drag = Drag::None;
    }
    fn blur(&mut self) {
        self.up();
        for slot in &mut self.key_notes {
            if let Some(n) = slot.take() {
                input::key(n, 0);
            }
        }
        for i in 0..3 {
            if self.pedal_keys[i] {
                self.pedal_keys[i] = false;
                self.pedal(i);
            }
        }
    }
    fn panic(&mut self) {
        self.latches = [false; 3];
        self.blur();
        self.player.stop();
        input::panic_off();
    }
    fn pedal(&self, i: usize) {
        input::pedal(
            PEDALS[i].0,
            if self.pedal_keys[i] || self.latches[i] {
                127
            } else {
                0
            },
        );
    }
    fn octave(&mut self, delta: i16) {
        let base = (self.base as i16 + delta * 12).clamp(12, 96) as u8;
        if base != self.base {
            for slot in &mut self.key_notes {
                if let Some(n) = slot.take() {
                    input::key(n, 0);
                }
            }
            self.base = base;
        }
    }
    fn key(&mut self, code: u16, down: bool) {
        if code == 53 && down {
            self.help = false;
            self.panic();
            return;
        }
        if code == 44 && down {
            self.help = !self.help;
            return;
        }
        if self.help && down {
            return;
        }
        if let Some(i) = CODES.iter().position(|&c| c == code) {
            if down {
                let n = self.base + i as u8;
                if (self.layout.make.low()..=HIGH).contains(&n) {
                    input::key(n, self.velocity);
                    self.key_notes[i] = Some(n);
                }
            } else if let Some(n) = self.key_notes[i].take() {
                input::key(n, 0);
            }
        } else if let Some(i) = PEDAL_CODES.iter().position(|&c| c == code) {
            self.pedal_keys[i] = down;
            self.pedal(i);
        } else if down {
            match code {
                6 | 123 => self.octave(-1),
                7 | 124 => self.octave(1),
                36 | 76 => self.player.toggle(),
                RECORD_KEY => self.recorder.toggle(),
                125 => self.velocity = self.velocity.saturating_sub(5).max(1),
                126 => self.velocity = (self.velocity + 5).min(127),
                _ => {}
            }
        }
    }
    fn value(&self, i: usize) -> f64 {
        match i {
            0 => self.settings.felt as f64,
            1 => self.settings.room as f64,
            2 => (self.velocity - 1) as f64 / 126.,
            _ => {
                let low = f64::from(openps::LOWEST_A4);
                (self.pitch - low) / (f64::from(openps::HIGHEST_A4) - low)
            }
        }
    }
    fn down(&mut self, x: f64, y: f64) {
        let l = self.layout;
        if self.help {
            self.help = false;
            return;
        }
        if y < 65. {
            if (184.0..417.0).contains(&x) {
                self.drag = Drag::Curve(x - y, self.curve);
            } else if (556.0..616.0).contains(&x) && (16.0..50.0).contains(&y) {
                self.curve = 0;
                input::set_curve(0);
                self.save_curve();
            } else if x > l.w - 65. {
                self.help = true;
            } else if x > l.w - 270. && x < l.w - 132. {
                self.drag = Drag::Volume;
                self.motion(x, y);
            }
            return;
        }
        if (y - l.rail()).abs() <= 21. {
            self.player_down(x);
            return;
        }
        if self.settings.position == Position::Free && l.map().covers(x, y) {
            self.drag = Drag::Head;
            self.motion(x, y);
            return;
        }
        let hit = l.hit(x, y);
        if hit.is_some() || (l.camera != Angle::Front && y >= l.keyboard()) {
            self.drag = Drag::Keys;
            self.play_mouse(hit);
            return;
        }
        if (y - l.strip()).abs() < 20. {
            let rx = x - l.record();
            if (0.0..109.).contains(&rx) {
                self.recorder.toggle();
                return;
            }
            if (117.0..207.).contains(&rx)
                && !matches!(self.recorder.status, Status::Recording(_) | Status::Saving)
            {
                if let Err(e) = self
                    .recorder
                    .location()
                    .and_then(|path| window::reveal(&path))
                {
                    eprintln!("Could not show takes: {e}");
                    self.recorder.status = Status::Error("Folder error");
                }
                return;
            }
            if (x - 55.).abs() < 20. {
                self.octave(-1);
            }
            if (x - 144.).abs() < 20. {
                self.octave(1);
            }
            for i in 0..3 {
                let (left, w) = l.pedal(i);
                if (left..left + w).contains(&x) {
                    self.latches[i] = !self.latches[i];
                    self.pedal(i);
                }
            }
            if x >= l.w - 141. {
                self.panic();
            }
            return;
        }
        for (make, (left, top)) in Make::ALL.into_iter().zip(l.makes()) {
            if (left..left + 111.).contains(&x) && (top..top + 26.).contains(&y) {
                return self.choose(make);
            }
        }
        if (l.angle()..l.angle() + 34.).contains(&y) && (50.0..275.0).contains(&x) {
            self.layout.camera = ANGLES[((x - 50.) / 75.) as usize].0;
            return;
        }
        if (l.lid()..l.lid() + 54.).contains(&y) && (50.0..275.0).contains(&x) {
            self.settings.lid = ((x - 50.) / 75.).floor() as f32 * 0.5;
            super::set(self.settings);
        }
        if (l.pickup()..l.pickup() + 34.).contains(&y) && (50.0..275.0).contains(&x) {
            self.settings.position = POSITIONS[((x - 50.) / 56.25) as usize].0;
            super::set(self.settings);
        }
        for i in 0..4 {
            let (dx, dy) = l.dial(i);
            if (x - dx).abs() < 42. && (y - dy).abs() < 42. {
                self.drag = if i == 3 {
                    Drag::Pitch(x - y, self.pitch)
                } else {
                    Drag::Dial(i, x - y, self.value(i))
                };
            }
        }
        let (dx, dy) = l.dial(3);
        if (dx + 56. ..l.w - 20.).contains(&x) && (y - dy).abs() < 30. {
            self.set_pitch(STANDARD_PITCH);
            self.save_pitch();
        }
    }
    fn play_mouse(&mut self, hit: Option<(u8, f64)>) {
        if self.mouse == hit.map(|(note, _)| note) {
            return;
        }
        if let Some(prev) = self.mouse.take() {
            input::mouse(prev, 0);
        }
        if let Some((note, depth)) = hit {
            input::mouse(note, (27. + depth * 100.) as u8);
            self.mouse = Some(note);
        }
    }
    fn motion(&mut self, x: f64, y: f64) {
        match self.drag {
            Drag::Curve(start, initial) => {
                let value = (initial as f64 + x - y - start).round().clamp(-100., 100.) as i8;
                self.curve = if value.abs() <= 2 { 0 } else { value };
                input::set_curve(self.curve);
            }
            Drag::Keys => return self.play_mouse(self.layout.hit(x, y)),
            Drag::Seek(_) => self.drag = Drag::Seek(self.seek_position(x)),
            Drag::Head => self.settings.spot = self.layout.map().spot(x, y),
            Drag::Volume => {
                self.settings.volume = ((x - self.layout.w + 262.) / 119.).clamp(0., 1.) as f32
            }
            // Two pixels per hertz, for exact values.
            Drag::Pitch(start, hz) => return self.set_pitch(hz + (x - y - start) / 2.),
            Drag::Dial(i, start, value) => {
                let v = (value + (x - y - start) / 155.).clamp(0., 1.) as f32;
                match i {
                    0 => self.settings.felt = v,
                    1 => self.settings.room = v,
                    _ => self.velocity = (1. + v * 126.).round() as u8,
                }
            }
            Drag::None => return,
        }
        super::set(self.settings);
    }

    fn draw(&self, c: &Canvas) {
        let l = self.layout;
        let (w, h) = (l.w, l.h);
        c.rect(0., 0., w, h, BG);
        l.portrait().draw(c, self.lid, &self.pose);
        c.rect(0., 0., w, 65., BAR);
        c.rect(0., 64., w, 1., EDGE);
        for (i, b) in [19., 25., 22., 17., 12., 8.].into_iter().enumerate() {
            let x = 32. + i as f64 * 4.;
            c.line(&[(x, 45. - b), (x, 45.)], 2.2, GOLD);
        }
        c.text("openPS", (66., 40.), 21., Bold, Left, WHITE);
        self.draw_curve(c);
        let mx = w - 464.;
        let (status, color) = match self.devices {
            None => (window::MIDI_OFFLINE.into(), 0xe89077),
            Some(0) => ("No controller".into(), 0x777e80),
            Some(n) => (format!("MIDI  ·  {n} connected"), 0x8fd5a1),
        };
        c.circle(mx, 33., 3.3, color);
        c.text(&status, (mx + 12., 38.), 14., Normal, Left, DIM);
        c.rect(w - 322., 20., 1., 26., EDGE);
        let v = w - 295.;
        c.poly(
            &[
                (v, 30.),
                (v + 4., 30.),
                (v + 10., 25.),
                (v + 10., 41.),
                (v + 4., 36.),
                (v, 36.),
            ],
            WHITE,
        );
        if self.settings.volume > 0. {
            c.line(
                &[(v + 14., 29.), (v + 16., 33.), (v + 14., 37.)],
                1.6,
                WHITE,
            );
        }
        let thumb = w - 262. + 119. * self.settings.volume as f64;
        c.round(w - 262., 31., 119., 4., 2., EDGE);
        c.line(&[(w - 262., 33.), (thumb, 33.)], 3., GOLD);
        c.circle(thumb, 33., 6., WHITE);
        for i in 0..12 {
            let color = if (i as f64) < self.meter * 12. {
                if i > 9 { 0xf6ab64 } else { 0x8fd5a1 }
            } else {
                0x373b3a
            };
            c.rect(w - 122. + i as f64 * 3.6, 28., 2.25, 10., color);
        }
        c.circle(w - 40., 33., 11., DIM);
        c.circle(w - 40., 33., 9.5, BAR);
        c.text("?", (w - 40., 38.), 14., Bold, Center, WHITE);
        let cy = l.cy();
        let [maker, model] = l.make.title();
        c.text(maker, (51., cy - 164.), 14., Bold, Left, GOLD);
        c.text(model, (49., cy - 128.), 36., Normal, Left, WHITE);
        for (make, at) in Make::ALL.into_iter().zip(l.makes()) {
            option_button(c, at, [111., 26.], make.title()[0], l.make == make);
        }
        c.text(
            "Camera angle",
            (51., l.angle() - 10.),
            14.,
            Normal,
            Left,
            DIM,
        );
        for (i, (angle, label)) in ANGLES.into_iter().enumerate() {
            option_button(
                c,
                (50. + 75. * i as f64, l.angle()),
                [69., 34.],
                label,
                l.camera == angle,
            );
        }
        c.text("Lid position", (51., l.lid() - 10.), 14., Normal, Left, DIM);
        for (i, label) in ["Closed", "Half", "Open"].iter().enumerate() {
            let x = 50. + i as f64 * 75.;
            let y = l.lid();
            let active = self.settings.lid == 0.5 * i as f32;
            let ink = if active { GOLD } else { DIM };
            c.round(x, y, 69., 54., 6., if active { 0x9a805b } else { EDGE });
            c.round(
                x + 1.,
                y + 1.,
                67.,
                52.,
                5.,
                if active { 0x332f28 } else { 0x212425 },
            );
            c.line(&[(x + 23., y + 21.), (x + 46., y + 21.)], 1.6, ink);
            c.line(
                &[(x + 23., y + 17.5), (x + 46., y + 17.5 - i as f64 * 5.)],
                1.6,
                ink,
            );
            if i > 0 {
                c.line(
                    &[(x + 41., y + 20.), (x + 41., y + 18. - i as f64 * 4.)],
                    1.1,
                    ink,
                );
            }
            c.text(label, (x + 34.5, y + 43.), 13., Normal, Center, ink);
        }
        let y = l.pickup();
        c.text("Listening position", (51., y - 10.), 14., Normal, Left, DIM);
        for (i, (position, label)) in POSITIONS.into_iter().enumerate() {
            option_button(
                c,
                (50. + 56.25 * i as f64, y),
                [50.25, 34.],
                label,
                self.settings.position == position,
            );
        }
        for (i, title) in ["Hammer felt", "Room", "Key velocity", "Concert pitch"]
            .iter()
            .enumerate()
        {
            let (x, y) = l.dial(i);
            let val = self.value(i);
            dial(c, x, y, val);
            c.text(title, (x + 60., y - 3.), 17., Normal, Left, WHITE);
            let info = match i {
                0 if val > 0.495 && val < 0.505 => "Balanced".to_owned(),
                0 if val < 0.5 => format!("{:.0}% softer", 100. - val * 200.),
                0 => format!("{:.0}% harder", val * 200. - 100.),
                1 => format!("{:.0}%", val * 100.),
                2 => format!("{} / 127", self.velocity),
                _ if self.pitch == STANDARD_PITCH => "A4 = 440 Hz".to_owned(),
                _ => format!("A4 = {} Hz · reset", self.pitch),
            };
            c.text(&info, (x + 60., y + 20.), 14., Normal, Left, GOLD);
        }
        if self.settings.position == Position::Free {
            l.map().draw(c, self.settings.spot, self.settings.lid);
        }
        self.draw_player(c);
        let y = l.strip();
        c.rect(0., y - 36., w, 36. + h - y, BAR);
        c.rect(0., y - 36., w, 1., EDGE);
        c.text("Octave", (175., y + 5.), 14., Normal, Left, DIM);
        for (x, t) in [(55., "Z"), (144., "X")] {
            c.round(x - 16., y - 15., 32., 30., 5., EDGE);
            c.round(x - 15., y - 14., 30., 28., 4., 0x222526);
            let key = window::legend(t);
            c.text(&key, (x, y + 5.), 14., Normal, Center, WHITE);
        }
        c.text(
            &format!("C{}", self.base / 12 - 1),
            (99., y + 6.),
            16.,
            Bold,
            Center,
            WHITE,
        );
        for (i, &(_, label, shortcut)) in PEDALS.iter().enumerate() {
            let (x, width) = l.pedal(i);
            let on = self.pedals[i] > 0;
            let color = if on { GOLD } else { DIM };
            c.round(
                x,
                y - 16.,
                width,
                32.,
                6.,
                if on { 0x55462f } else { 0x232627 },
            );
            let key = if i == 2 { 49. } else { 23. };
            c.round(
                x + 6.,
                y - 10.,
                key,
                20.,
                4.,
                if on { GOLD } else { 0x383b3c },
            );
            c.text(
                &window::legend(shortcut),
                (x + 6. + key * 0.5, y + 4.5),
                12.,
                Normal,
                Center,
                if on { BAR } else { WHITE },
            );
            c.text(label, (x + key + 15., y + 5.), 14., Normal, Left, color);
        }
        self.draw_recorder(c);
        let x = w - 136.;
        c.round(x, y - 15., 97., 30., 5., EDGE);
        c.round(x + 1., y - 14., 95., 28., 4., BAR);
        c.rect(x + 12., y - 4., 8., 8., DIM);
        c.text("Panic", (x + 29., y + 5.), 13., Normal, Left, WHITE);
        c.text("Esc", (x + 69., y + 4.), 11., Normal, Left, DIM);
        if l.camera != Angle::Front {
            self.draw_keys(c);
        }
        if self.help {
            self.guide(c);
        }
    }

    fn seek_position(&self, x: f64) -> u32 {
        let (left, right) = self.layout.timeline();
        let ratio = ((x - left) / (right - left)).clamp(0., 1.);
        (ratio * f64::from(self.player.end())).round() as u32
    }
    fn player_down(&mut self, x: f64) {
        let l = self.layout;
        let (left, right) = l.timeline();
        if (36.0..l.play() - 25.).contains(&x) {
            window::choose_midi();
        } else if (x - l.play()).abs() < 21. {
            self.player.toggle();
        } else if (x - l.play() - 43.).abs() < 20. {
            self.player.stop();
        } else if (left - 9. ..=right + 9.).contains(&x) && self.player.end() > 0 {
            self.drag = Drag::Seek(self.seek_position(x));
        } else if (l.w - 163. ..l.w - 38.).contains(&x) {
            let delta = if x < l.w - 130. {
                -5
            } else if x > l.w - 71. {
                5
            } else {
                0
            };
            self.player.speed_by(delta);
        }
    }
    fn draw_player(&self, c: &Canvas) {
        let l = self.layout;
        let (x, y) = (l.play(), l.rail());
        let p = &self.player;
        let active = p.end() > 0;
        let ink = if active { WHITE } else { 0x707677 };
        let progress = match self.drag {
            Drag::Seek(f) => f,
            _ => p.frame,
        };
        let time = |frames: u32| {
            let seconds = frames / openps::RATE as u32;
            format!("{}:{:02}", seconds / 60, seconds % 60)
        };
        c.rect(
            0.,
            y - 27.,
            l.w,
            55.,
            if self.hover { 0x3b3327 } else { 0x202324 },
        );
        c.rect(0., y - 27., l.w, 1., if self.hover { GOLD } else { EDGE });
        c.round(39., y - 15., 116., 30., 6., 0x534735);
        c.round(40., y - 14., 114., 28., 5., 0x322e27);
        // File icon, with a folded top corner and two staff lines.
        c.line(
            &[
                (53., y - 7.),
                (60., y - 7.),
                (65., y - 2.),
                (65., y + 7.),
                (53., y + 7.),
                (53., y - 7.),
            ],
            1.3,
            GOLD,
        );
        c.line(&[(60., y - 7.), (60., y - 2.), (65., y - 2.)], 1.1, GOLD);
        for dy in [1., 4.] {
            c.rect(56., y + dy, 6., 1., GOLD);
        }
        c.text("Open MIDI", (75., y + 5.), 14., Bold, Left, GOLD);
        let (title, color) = if self.hover {
            ("Release to play", GOLD)
        } else if p.loading() {
            ("Loading MIDI…", DIM)
        } else if let Some(error) = p.error {
            (error, RED)
        } else if active {
            (p.title.as_str(), WHITE)
        } else {
            ("Drop a MIDI file here", DIM)
        };
        c.text_fit(title, (171., y + 5.), x - 205., 14., color);
        let fill = if active { GOLD } else { EDGE };
        c.circle(x, y, 17., fill);
        if p.playing {
            for dx in [-5., 2.] {
                c.rect(x + dx, y - 6., 3., 12., BAR);
            }
        } else {
            c.poly(
                &[(x - 4., y - 7.), (x + 7., y), (x - 4., y + 7.)],
                if active { BAR } else { ink },
            );
        }
        c.round(x + 37., y - 6., 12., 12., 2., ink);
        let (left, right) = l.timeline();
        c.text(
            &time(progress),
            (left - 16., y + 5.),
            14.,
            Normal,
            Right,
            if active { GOLD } else { ink },
        );
        c.text(
            &time(p.end()),
            (right + 16., y + 5.),
            14.,
            Normal,
            Left,
            if active { DIM } else { ink },
        );
        c.round(left, y - 2., right - left, 4., 2., 0x4a4f50);
        if active {
            let head = left + (right - left) * f64::from(progress) / f64::from(p.end());
            c.rect(left, y - 2., head - left, 4., GOLD);
            c.circle(
                head,
                y,
                if matches!(self.drag, Drag::Seek(_)) {
                    7.
                } else {
                    5.
                },
                WHITE,
            );
        }
        let sx = l.w - 101.;
        c.round(sx - 62., y - 15., 124., 30., 6., 0x404445);
        c.round(sx - 61., y - 14., 122., 28., 5., 0x26292a);
        for dx in [-30., 30.] {
            c.rect(sx + dx, y - 10., 1., 20., 0x414546);
        }
        for dx in [-46., 46.] {
            c.rect(sx + dx - 5., y - 0.75, 10., 1.5, DIM);
        }
        c.rect(sx + 45.25, y - 5., 1.5, 10., DIM);
        c.text(
            &format!("{}%", p.speed()),
            (sx, y + 5.),
            14.,
            Normal,
            Center,
            if p.speed() == 100 { WHITE } else { GOLD },
        );
    }

    fn draw_recorder(&self, c: &Canvas) {
        let (x, y) = (self.layout.record(), self.layout.strip());
        let status = self.recorder.status;
        let live = matches!(status, Status::Recording(_));
        let saving = status == Status::Saving;
        c.round(
            x,
            y - 16.,
            109.,
            32.,
            6.,
            if live { 0x58312e } else { 0x232627 },
        );
        if live {
            c.round(x + 10., y - 5., 10., 10., 2., RED);
        } else {
            c.circle(x + 15., y, 5., if saving { DIM } else { RED });
        }
        let label = if live {
            "Stop"
        } else if saving {
            "Saving…"
        } else {
            "Record"
        };
        c.text(label, (x + 27., y + 5.), 14., Normal, Left, WHITE);
        if !saving {
            c.round(
                x + 80.,
                y - 10.,
                23.,
                20.,
                4.,
                if live { 0x78443e } else { EDGE },
            );
            let key = window::legend("R");
            c.text(&key, (x + 91.5, y + 4.5), 12., Normal, Center, WHITE);
        }
        let x = x + 117.;
        match status {
            Status::Recording(seconds) => {
                let label = if seconds >= 3600 {
                    format!(
                        "{}:{:02}:{:02}",
                        seconds / 3600,
                        seconds / 60 % 60,
                        seconds % 60
                    )
                } else {
                    format!("{:02}:{:02}", seconds / 60, seconds % 60)
                };
                c.text(&label, (x + 45., y + 5.), 15., Bold, Center, RED);
            }
            Status::Saving => {}
            Status::Error(message) => {
                c.text(message, (x + 45., y + 4.), 12., Normal, Center, RED);
            }
            Status::Ready | Status::Saved(_) => {
                c.round(x, y - 15., 90., 30., 5., EDGE);
                c.round(x + 1., y - 14., 88., 28., 4., BAR);
                if let Status::Saved(n) = status {
                    let label = if n < 10000 {
                        format!("Take {n:03}")
                    } else {
                        "Saved".into()
                    };
                    c.text(&label, (x + 37., y + 4.5), 12., Normal, Center, GOLD);
                    c.line(&[(x + 70., y + 4.), (x + 78., y - 4.)], 1.5, GOLD);
                    c.line(
                        &[(x + 71., y - 4.), (x + 78., y - 4.), (x + 78., y + 3.)],
                        1.5,
                        GOLD,
                    );
                } else {
                    c.line(
                        &[
                            (x + 12., y + 6.),
                            (x + 12., y - 6.),
                            (x + 18., y - 6.),
                            (x + 20., y - 4.),
                            (x + 27., y - 4.),
                            (x + 27., y + 6.),
                            (x + 12., y + 6.),
                        ],
                        1.4,
                        DIM,
                    );
                    c.text("Takes", (x + 36., y + 5.), 13., Normal, Left, DIM);
                }
            }
        }
    }

    fn draw_keys(&self, c: &Canvas) {
        let l = self.layout;
        let y = l.keyboard();
        c.rect(23., y - 4., l.w - 46., 5., 0x92392f);
        for shade in [false, true] {
            for (n, x, w, h) in l.keys().filter(|k| black(k.0) == shade) {
                let i = (n - LOW) as usize;
                let dip = self.pose.keys[i];
                let lit = if self.held[i] { dip } else { 0. };
                let b = y + h;
                if shade {
                    // The cap sinks towards the naturals, so its front face
                    // gets shorter and its shadow narrower.
                    let shadow = 3.5 * (1. - dip);
                    c.round(x + 1., y, w + shadow, h + shadow, 2.5, 0x55524b);
                    c.round(x, y, w, h, 2., mix(0x060708, 0x6b4a26, lit));
                    let cap = h - 13. + 9. * dip;
                    c.round(x + 1.3, y, w - 2.6, cap, 1.5, mix(0x262729, 0xd89f57, lit));
                    let edge = mix(0x59595b, GOLD, lit);
                    c.line(&[(x + 1.7, y + 2.), (x + 1.7, y + cap - 2.)], 0.7, edge);
                    c.line(
                        &[(x + 2., y + cap), (x + w - 2., y + cap)],
                        1.,
                        mix(0x555759, GOLD, lit),
                    );
                } else {
                    // The naturals below A0 are black on the Imperial.
                    let below = n < 21;
                    let color = if below { 0x2b2c2f } else { 0xeceae3 };
                    let key = mix(color, GOLD, lit);
                    let face = mix(if below { 0x17181a } else { 0xaba99f }, 0xa87f4a, lit);
                    let shadow = if below { 0x111213 } else { 0xb3aa98 };
                    c.round(x + 0.55, y, w - 1.05, h, 2.5, face);
                    // The surface covers more of the front as it goes down.
                    let surface = h - 11. + 8.5 * dip;
                    c.round(x + 0.55, y, w - 1.05, surface, 2.2, key);
                    for j in 0..14 {
                        c.rect(
                            x + 0.55,
                            y + j as f64,
                            w - 1.05,
                            1.,
                            mix(shadow, key, j as f64 / 14.),
                        );
                    }
                    // Its neighbours now stand above it and cast a shadow.
                    if dip > 0. {
                        let (left, right) = (x + 0.55, x + w - 0.5);
                        for (edge, inner) in [(left, left + 3.2), (right, right - 2.)] {
                            let wedge = [(edge, y), (inner, y + surface), (edge, y + surface)];
                            c.wash(&wedge, 0x000000, 0.42 * dip);
                        }
                    }
                }
                if !shade && n % 12 == 0 {
                    c.text(
                        &format!("C{}", n / 12 - 1),
                        (x + w * 0.5, b - 18. + 5. * dip),
                        10.,
                        Normal,
                        Center,
                        if n < 21 { 0xa6a9a9 } else { 0x6b685f },
                    );
                }
                if let Some(&label) = LABELS.get(n.wrapping_sub(self.base) as usize) {
                    let ink = if shade || n < 21 { 0xe2e1dc } else { 0x3c3d3c };
                    c.text(
                        &window::legend(label),
                        (x + w * 0.5, b - if shade { 21. } else { 37. } + 5. * dip),
                        12.,
                        Bold,
                        Center,
                        ink,
                    );
                }
            }
        }
    }
    fn guide(&self, c: &Canvas) {
        let x = self.layout.w / 2. - 278.;
        let y = self.layout.cy() - 167.;
        c.round(x - 4., y - 3., 564., 347., 14., 0x0e0f10);
        c.round(x, y, 556., 339., 12., 0x434647);
        c.round(x + 1., y + 1., 554., 337., 11., 0x1e2021);
        c.text("Playing openPS", (x + 28., y + 43.), 24., Bold, Left, WHITE);
        c.text(
            "Click to close",
            (x + 528., y + 40.),
            13.,
            Normal,
            Right,
            DIM,
        );
        for (i, (label, detail)) in [
            ("A W S E D F …", "Play from C. Side shows the key bindings."),
            ("Z / X", "Move down or up one octave."),
            ("↑ / ↓", "Change computer keyboard velocity."),
            ("Mouse", "Drag across keys. Lower strikes play louder."),
            (
                "C / V / Space",
                "Hold soft, sostenuto or sustain. Click to latch.",
            ),
            ("Dials", "Drag up or right to increase a value."),
            (
                "Listening position",
                "Switch between bench, close mics and hall.",
            ),
            ("MIDI curve", "Drag down for softer notes, up for louder."),
            (
                "R / Record",
                "Save a stereo WAV in Music/openPS. Click to reveal.",
            ),
            (
                window::OPEN_MIDI,
                "Drop a file to play. Return pauses or resumes.",
            ),
            (
                "MIDI playback",
                "Drag to seek. Click the speed to reset it.",
            ),
            ("Esc", "Stop playback and silence the piano."),
        ]
        .iter()
        .enumerate()
        {
            let base = y + 73. + i as f64 * 22.;
            let label = window::legend(label);
            c.text(&label, (x + 30., base), 14., Bold, Left, GOLD);
            c.text(detail, (x + 175., base), 14., Normal, Left, WHITE);
        }
    }

    fn draw_curve(&self, c: &Canvas) {
        c.rect(165., 16., 1., 34., EDGE);
        c.text("MIDI curve", (190., 28.), 14., Normal, Left, WHITE);
        let amount = match self.curve {
            0 => "Linear".to_owned(),
            v if v < 0 => format!("{}% softer", -v),
            v => format!("{v}% louder"),
        };
        c.text(&amount, (190., 48.), 13., Normal, Left, GOLD);
        c.round(289., 10., 124., 46., 6., EDGE);
        c.round(290., 11., 122., 44., 5., BG);
        let point = |v: u8| {
            (
                298. + 106. * v as f64 / 127.,
                49. - 32. * input::velocity(v, self.curve) as f64 / 127.,
            )
        };
        c.line(&[point(0), point(127)], 1., 0x595b5b);
        let path: [_; 128] = std::array::from_fn(|i| point(i as u8));
        c.line(&path, 1.8, GOLD);
        let raw = if self.last == 0 { 64 } else { self.last };
        let (x, y) = point(raw);
        c.circle(x, y, 4., BG);
        c.circle(x, y, 3., if self.last == 0 { GOLD } else { 0x8fd5a1 });
        c.text(
            if self.last == 0 {
                "Drag ↓ softer"
            } else {
                "MIDI in → out"
            },
            (432., 27.),
            13.,
            Normal,
            Left,
            DIM,
        );
        c.text(
            &format!("{} → {}", raw, input::velocity(raw, self.curve)),
            (432., 48.),
            15.,
            Normal,
            Left,
            WHITE,
        );
        c.round(556., 18., 60., 30., 6., EDGE);
        c.round(557., 19., 58., 28., 5., BAR);
        c.text(
            "Reset",
            (586., 38.),
            13.,
            Normal,
            Center,
            if self.curve == 0 { DIM } else { GOLD },
        );
    }
}

fn option_button(c: &Canvas, (x, y): (f64, f64), size: [f64; 2], label: &str, active: bool) {
    let [width, height] = size;
    c.round(
        x,
        y,
        width,
        height,
        6.,
        if active { 0x9a805b } else { EDGE },
    );
    c.round(
        x + 1.,
        y + 1.,
        width - 2.,
        height - 2.,
        5.,
        if active { 0x332f28 } else { 0x212425 },
    );
    c.text(
        label,
        (x + width / 2., y + height / 2. + 5.),
        13.,
        Normal,
        Center,
        if active { GOLD } else { DIM },
    );
}

fn dial(c: &Canvas, x: f64, y: f64, val: f64) {
    let point = |s: f64, r: f64| {
        let a = PI * (0.75 + 1.5 * s);
        (x + r * a.cos(), y + r * a.sin())
    };
    for i in 0..=30 {
        let k = i as f64 / 30.;
        c.line(
            &[point(k, 36.), point(k, if i % 5 == 0 { 42. } else { 39. })],
            1.2,
            if k <= val { GOLD } else { 0x555857 },
        );
    }
    c.circle(x, y + 2., 33., 0x0a0b0c);
    c.circle(x, y, 33., 0x424546);
    let arc: Vec<_> = (0..=65).map(|i| point(val * i as f64 / 65., 32.)).collect();
    c.line(&arc, 2.5, GOLD);
    c.circle(x, y, 30., 0x0d0f10);
    c.circle(x, y - 0.8, 26., 0x696a69);
    c.circle(x, y, 26., 0x282b2c);
    c.circle(x, y, 24., 0x383a3a);
    c.circle(x, y + 0.7, 23., 0x303233);
    c.line(&[point(val, 13.), point(val, 24.)], 2.3, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropped_file_drives_keyboard_and_recorder_and_survives_invalid_replacement() {
        use std::time::{Duration, Instant};
        let _host = input::TEST_HOST.lock().unwrap();
        let dir = super::super::recording::test_folder("drop");
        let path = dir.join("piano.mid");
        let data = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x00\x60MTrk\x00\x00\x00\x10\x00\x90\x3c\x60\x00\xb0\x40\x7f\x60\x80\x3c\x40\x00\xff\x2f\x00";
        std::fs::write(&path, data).unwrap();
        let (recorder, mut tap) = Recorder::new(Some(dir.clone()));
        let (controller, mut player) = super::super::player::pair();
        let mut ui = Ui::new(recorder, controller);
        let mut piano = openps::Piano::new();
        super::super::set(ui.settings);
        let mut advance = |ui: &mut Ui| {
            super::super::render(&mut piano, &mut player, &mut tap, &mut [[0.; 2]; 512]);
            ui.handle(Event::Tick);
        };
        let drop_file = |ui: &mut Ui| {
            ui.handle(Event::Midi(path.clone()));
            let start = Instant::now();
            while ui.player.loading() {
                assert!(start.elapsed() < Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(1));
                ui.handle(Event::Tick);
            }
        };
        ui.recorder.toggle();
        drop_file(&mut ui);
        assert!(ui.player.playing);
        assert_eq!(ui.player.end(), 24000);
        advance(&mut ui);
        assert!(ui.held[(60 - LOW) as usize] && ui.pedals[2] == 127);
        // Switching the visual camera during a sustained file note keeps
        // the transport moving, without dropping the key or sustain pedal.
        let frame = ui.player.frame;
        ui.handle(Event::Down(160., ui.layout.angle() + 17.));
        advance(&mut ui);
        assert_eq!(ui.layout.camera, Angle::Front);
        assert!(ui.player.frame > frame && ui.player.playing);
        assert!(ui.held[(60 - LOW) as usize] && ui.pedals[2] == 127);
        std::fs::write(&path, b"bad").unwrap();
        drop_file(&mut ui);
        assert!(ui.player.error.is_some() && ui.player.playing);
        assert_eq!(ui.player.end(), 24000);
        ui.handle(Event::Key(36, true));
        advance(&mut ui);
        assert!(!ui.player.playing && !ui.held[(60 - LOW) as usize] && ui.pedals[2] == 0);
        for (width, height) in [(880., 540.), (1140., 745.), (1600., 900.)] {
            let l = Layout::new(width, height, ui.layout.camera, Make::Yamaha);
            ui.layout = l;
            let y = l.rail() * l.scale;
            let (a, b) = l.timeline();
            ui.handle(Event::Down(a * l.scale, y));
            ui.handle(Event::Drag(b * l.scale, y));
            ui.handle(Event::Up((a + b) * 0.5 * l.scale, y));
            assert_eq!(ui.player.frame, 12000);
            ui.handle(Event::Down(l.play() * l.scale, y));
            advance(&mut ui);
            assert!(ui.player.playing && ui.held[(60 - LOW) as usize]);
            ui.handle(Event::Down((l.play() + 43.) * l.scale, y));
            advance(&mut ui);
            assert_eq!(ui.player.frame, 0);
            assert!(!ui.player.playing && ui.pedals[2] == 0);
        }
        ui.handle(Event::Quit);
        let wav = std::fs::read(ui.recorder.location().unwrap()).unwrap();
        assert!(wav[68..].iter().any(|&b| b != 0));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn recording_shortcut_click_and_quit_share_one_transport_at_every_size() {
        assert!(!CODES.contains(&RECORD_KEY) && !PEDAL_CODES.contains(&RECORD_KEY));
        let dir = super::super::recording::test_folder("controls");
        let (recorder, mut tap) = Recorder::new(Some(dir.clone()));
        let mut ui = Ui::new(recorder, super::super::player::pair().0);
        for (i, (width, height)) in [(880., 540.), (1140., 745.), (1600., 900.), (1000., 890.)]
            .into_iter()
            .enumerate()
        {
            let l = Layout::new(width, height, Angle::Side, Make::Yamaha);
            ui.layout = l;
            let (sustain, w) = l.pedal(2);
            assert!(l.record() > sustain + w && l.record() + 207. < l.w - 141.);
            ui.handle(Event::Key(RECORD_KEY, true));
            ui.handle(Event::Key(RECORD_KEY, false));
            ui.handle(Event::Blur);
            assert_eq!(ui.recorder.status, Status::Recording(0));
            tap.capture(&[[0.125, -0.25]; 128]);
            if i < 3 {
                ui.handle(Event::Down(
                    (l.record() + 40.) * l.scale,
                    l.strip() * l.scale,
                ));
                assert_eq!(ui.recorder.status, Status::Saving);
            }
            ui.handle(Event::Quit);
            assert_eq!(ui.recorder.status, Status::Saved(i as u32 + 1));
            assert_eq!(
                ui.recorder.location().unwrap().metadata().unwrap().len(),
                68 + 6 * 128
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn camera_changes_preserve_playback_and_audio_controls() {
        let _host = input::TEST_HOST.lock().unwrap();
        for (width, height) in [(880., 540.), (1140., 745.), (1600., 900.), (1000., 890.)] {
            let mut ui = Ui::new(Recorder::new(None).0, super::super::player::pair().0);
            let l = Layout::new(width, height, Angle::Side, Make::Yamaha);
            ui.layout = l;
            assert_eq!(ui.layout.camera, Angle::Side);
            assert!(l.angle() + 34. < l.lid() && l.lid() + 54. < l.pickup());
            assert!(l.pickup() + 34. < l.rail() - 27.);
            ui.held[39] = true;
            for i in 0..3 {
                let x = (84.5 + 75. * i as f64) * l.scale;
                ui.handle(Event::Down(x, (l.lid() + 17.) * l.scale));
                ui.handle(Event::Down(x, (l.pickup() + 17.) * l.scale));
                let controls = super::super::pack(ui.settings);
                for (x, angle) in [
                    (235., Angle::Action),
                    (160., Angle::Front),
                    (103., Angle::Side),
                ] {
                    ui.handle(Event::Down(
                        x * l.scale,
                        (ui.layout.angle() + 17.) * l.scale,
                    ));
                    assert_eq!(ui.layout.camera, angle);
                    assert_eq!(
                        ui.layout.h - ui.layout.keyboard(),
                        if angle == Angle::Front { 0. } else { 171. }
                    );
                    assert!(ui.layout.pickup() + 34. < ui.layout.rail() - 27.);
                    assert_eq!(super::super::pack(ui.settings), controls);
                    assert!(ui.held[39] && ui.drag == Drag::None);
                }
            }
        }
    }

    #[test]
    fn front_plays_the_painted_keys_and_releases_on_drag_or_blur() {
        let _host = input::TEST_HOST.lock().unwrap();
        let mut ui = Ui::new(Recorder::new(None).0, super::super::player::pair().0);
        let mut piano = openps::Piano::new();
        let mut advance = |ui: &mut Ui| {
            input::render(&mut piano, &mut [[0.; 2]; 64], 0, 0., openps::Piano::render);
            ui.handle(Event::Tick);
        };
        input::panic_off();
        advance(&mut ui);
        ui.handle(Event::Down(160., ui.layout.angle() + 15.));
        // Independent targets on the default 1140 × 745 front portrait.
        for lid in [0., 0.5, 1.] {
            ui.settings.lid = lid;
            ui.handle(Event::Down(554., 466.)); // C4 at the white lip
            advance(&mut ui);
            assert!(ui.held[(60 - LOW) as usize]);
            ui.handle(Event::Drag(557., 446.)); // C♯4 above the lip
            advance(&mut ui);
            assert_eq!(ui.mouse, Some(61));
            assert!(!ui.held[(60 - LOW) as usize] && ui.held[(61 - LOW) as usize]);
            ui.handle(Event::Drag(557., 419.)); // reflected keys
            advance(&mut ui);
            assert!(!ui.held.contains(&true));
            ui.handle(Event::Drag(570., 464.)); // E4
            advance(&mut ui);
            assert!(ui.held[(64 - LOW) as usize]);
            ui.handle(Event::Blur);
            advance(&mut ui);
            assert!(!ui.held.contains(&true) && ui.drag == Drag::None);
        }

        // The old keyboard area no longer plays notes. Computer keys still do.
        ui.handle(Event::Down(300., 590.));
        assert!(ui.mouse.is_none() && ui.drag == Drag::None);
        ui.handle(Event::Key(CODES[0], true));
        ui.handle(Event::Down(554., 466.));
        ui.handle(Event::Up(554., 466.));
        advance(&mut ui);
        assert!(ui.held[(60 - LOW) as usize]);
        ui.handle(Event::Key(CODES[0], false));
        advance(&mut ui);
        assert!(!ui.held.contains(&true));
    }

    #[test]
    fn every_piano_has_a_button_and_its_own_keys() {
        let _host = input::TEST_HOST.lock().unwrap();
        for (width, height) in [(880., 540.), (1140., 745.), (1600., 900.), (1000., 890.)] {
            let mut ui = Ui::new(Recorder::new(None).0, super::super::player::pair().0);
            ui.remember = false;
            ui.layout = Layout::new(width, height, Angle::Side, Make::Yamaha);
            let mut piano = openps::Piano::new();
            for (i, make) in Make::ALL.into_iter().enumerate().rev() {
                let l = ui.layout;
                let (x, y) = l.makes()[i];
                assert!(y > 65. && y + 26. < l.angle() - 20.);
                ui.handle(Event::Down((x + 55.) * l.scale, (y + 13.) * l.scale));
                assert!(ui.layout.make == make && ui.drag == Drag::None);
                ui.tuner.apply(&mut piano);
                assert_eq!(piano.make(), make);
                let keys: Vec<_> = ui.layout.keys().collect();
                assert_eq!((keys.len(), keys[0].0), (make.keys(), make.low()));
                let end = keys.last().unwrap();
                assert!((end.1 + end.2 - (l.w - 24.)).abs() < 1e-6);
                ui.tuner.collect();
            }
        }
    }

    #[test]
    fn position_buttons_keep_the_lid_setting_at_every_size() {
        let _host = input::TEST_HOST.lock().unwrap();
        for (width, height) in [(880., 540.), (1140., 745.), (1600., 900.), (1000., 890.)] {
            let mut ui = Ui::new(Recorder::new(None).0, super::super::player::pair().0);
            ui.layout = Layout::new(width, height, Angle::Side, Make::Yamaha);
            let l = ui.layout;
            assert!(l.pickup() + 34. < l.strip() - 36.);
            for (i, (position, _)) in POSITIONS.into_iter().enumerate().rev() {
                let x = 75. + i as f64 * 56.25;
                ui.handle(Event::Down(x * l.scale, (l.pickup() + 17.) * l.scale));
                assert_eq!(ui.settings.position, position);
                assert_eq!(ui.settings.lid, 1.);
                assert!(ui.drag == Drag::None);
            }
        }
    }

    #[test]
    fn the_head_can_be_dragged_through_the_room_but_not_out_of_it() {
        let _host = input::TEST_HOST.lock().unwrap();
        let mut ui = Ui::new(Recorder::new(None).0, super::super::player::pair().0);
        for (width, height) in [(880., 540.), (1140., 745.), (1600., 900.), (1000., 890.)] {
            ui.layout = Layout::new(width, height, Angle::Front, Make::Yamaha);
            let (l, map) = (ui.layout, ui.layout.map());
            let [_, top, _, tall] = map.frame();
            assert!(top > 65. + 34. && top + tall + 10. < l.rail() - 27.);
            let start = ui.settings.spot;
            let (x, y) = map.point(1.5, -3.);
            // The plan only takes clicks while it is visible.
            ui.settings.position = Position::Hall;
            ui.handle(Event::Down(x * l.scale, y * l.scale));
            ui.handle(Event::Up(0., 0.));
            assert_eq!(ui.settings.spot, start);
            ui.settings.position = Position::Free;
            ui.handle(Event::Down(x * l.scale, y * l.scale));
            let [u, v] = ui.settings.spot;
            assert!((u - 1.5).abs() < 0.01 && (v + 3.).abs() < 0.01);
            ui.handle(Event::Drag(9000., 9000.));
            assert_eq!(ui.settings.spot, [openps::ROOM[0][1], openps::ROOM[1][0]]);
            ui.handle(Event::Up(0., 0.));
            assert!(ui.drag == Drag::None);
            ui.settings.spot = start;
        }
    }

    #[test]
    fn all_keys_have_distinct_click_targets_at_each_size() {
        for (width, height) in [(880., 540.), (1140., 745.), (1600., 900.), (1000., 890.)] {
            let l = Layout::new(width, height, Angle::Side, Make::Yamaha);
            for (n, x, w, h) in l.keys() {
                let hit = l.hit(x + w / 2., l.keyboard() + h - 4.);
                assert_eq!(hit.map(|a| a.0), Some(n));
            }
            assert!(l.hit(0., l.keyboard() + 5.).is_none());
            assert!(l.hit(120., l.h).is_none());
        }
    }
}
