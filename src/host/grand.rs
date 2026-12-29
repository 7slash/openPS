//! Offline-lit views of one concert grand. The renderer in art/cfx
//! also projects each key and clips every physical wire against the instrument.
#![forbid(unsafe_code)]
use super::canvas::{Canvas, Image, Point};
use std::cell::OnceCell;

// The window colour behind the soft shadows of the portrait.
const BACKDROP: u32 = 0x191b1c;

struct Span {
    ends: [Point; 2],
    diameter: f64,
}

struct Highlight {
    key: Vec<Point>,
    // Part of the file format. The moving outline is in Moves.
    #[cfg_attr(not(test), allow(dead_code))]
    reflection: Vec<Point>,
    wires: Vec<Vec<Span>>,
}
/// A piece of the image whose displacement grows from zero on a line to
/// `shift` at a point: a lever seen from the camera.
struct Lever {
    shape: Vec<Point>,
    still: [Point; 2],
    moving: Point,
    shift: Point,
}

/// The damper heads of one view, which overlap each other. The picture has
/// bands of equal size: first the scene without any heads, then several bands
/// with a few heads each, so that every head is complete.
struct Dampers {
    picture: Image,
    groups: usize,
    // The camera faces the middle of the keyboard, not the treble end.
    central: bool,
    // The place of a band in the view.
    band: [f64; 4],
    // Outline at rest and full travel.
    heads: Vec<(Vec<Point>, Point)>,
    // Parts of the frame and the lid in front of the heads.
    covers: Vec<Vec<Point>>,
}

/// Pressed keys of one camera. The picture has bands of equal size. In most of
/// them every third key goes down, so that its neighbours stay at rest. The
/// last band of each step shows all keys down.
struct Keys {
    picture: Image,
    phases: usize,
    bands: usize,
    // The place of a band in the view.
    band: [f64; 4],
    // For each key, the visible outlines in equal steps to full travel.
    notes: Vec<Vec<Pressed>>,
}

struct Pressed {
    key: Vec<Vec<Point>>,
    // Its mirror image in the fallboard, or its lever in the action view.
    other: Vec<Vec<Point>>,
    // What the key has uncovered since it left its place.
    gaps: Vec<Vec<Point>>,
    // What lies between it and each of the next two keys, if both are down.
    between: [Vec<Vec<Point>>; 2],
}

struct Moves {
    pedals: Vec<Lever>,
}

struct View {
    piano: Image,
    notes: Vec<Highlight>,
    moves: Option<Moves>, // none for the action, which has a reel
    keys: Option<Keys>,
    dampers: Option<Dampers>, // none under the closed lid
}

fn read_u16(data: &mut &[u8]) -> Option<u16> {
    let (bytes, rest) = data.split_first_chunk::<2>()?;
    *data = rest;
    Some(u16::from_le_bytes(*bytes))
}

fn fraction(data: &mut &[u8]) -> Option<f64> {
    Some(f64::from(read_u16(data)?) / 65535.)
}

fn point(data: &mut &[u8]) -> Option<Point> {
    Some((fraction(data)?, fraction(data)?))
}

fn points(data: &mut &[u8], count: usize) -> Option<Vec<Point>> {
    (0..count).map(|_| point(data)).collect()
}

fn vector(data: &mut &[u8]) -> Option<Point> {
    let mut signed = || Some(f64::from(read_u16(data)? as i16) / 32767.);
    Some((signed()?, signed()?))
}

fn byte(data: &mut &[u8]) -> Option<usize> {
    let (&value, rest) = data.split_first()?;
    *data = rest;
    Some(value.into())
}

impl Lever {
    fn load(data: &mut &[u8]) -> Option<Self> {
        let count = byte(data)?;
        Some(Self {
            shape: points(data, count)?,
            still: [point(data)?, point(data)?],
            moving: point(data)?,
            shift: vector(data)?,
        })
    }

    /// The image motion at a fraction of the full travel, with the piano
    /// drawn in the given frame.
    fn motion(&self, frame: [f64; 4], travel: f64) -> [f64; 6] {
        let [a, b, c] = [self.still[0], self.still[1], self.moving].map(|p| in_frame(frame, p));
        // Distance from the resting line, as a fraction of the moving point's.
        let (nx, ny) = (a.1 - b.1, b.0 - a.0);
        let scale = 1. / (nx * (c.0 - a.0) + ny * (c.1 - a.1));
        let (nx, ny) = (nx * scale, ny * scale);
        let (x, y) = (
            self.shift.0 * frame[2] * travel,
            self.shift.1 * frame[3] * travel,
        );
        let rest = nx * a.0 + ny * a.1;
        [
            1. + x * nx,
            y * nx,
            x * ny,
            1. + y * ny,
            -x * rest,
            -y * rest,
        ]
    }

    /// Redraw the piece in its new place and return the displaced outline.
    fn draw(&self, c: &Canvas, image: &Image, frame: [f64; 4], travel: f64) -> Vec<Point> {
        let m = self.motion(frame, travel);
        let shape: Vec<_> = self
            .shape
            .iter()
            .map(|&p| {
                let (x, y) = in_frame(frame, p);
                (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
            })
            .collect();
        c.patch(image, frame, &shape, m, BACKDROP);
        shape
    }
}

impl Keys {
    fn load(png: &'static [u8], data: &[u8]) -> Option<Self> {
        let mut data = data.strip_prefix(b"OPK1")?;
        let data = &mut data;
        let steps = byte(data)?;
        let phases = byte(data)?;
        let band = [
            fraction(data)?,
            fraction(data)?,
            fraction(data)?,
            fraction(data)?,
        ];
        fn shapes(data: &mut &[u8]) -> Option<Vec<Vec<Point>>> {
            (0..byte(data)?)
                .map(|_| {
                    let count = byte(data)?;
                    points(data, count)
                })
                .collect()
        }
        let notes = (0..88)
            .map(|_| {
                (0..steps)
                    .map(|_| {
                        Some(Pressed {
                            key: shapes(data)?,
                            other: shapes(data)?,
                            gaps: shapes(data)?,
                            between: [shapes(data)?, shapes(data)?],
                        })
                    })
                    .collect::<Option<_>>()
            })
            .collect::<Option<_>>()?;
        (data.is_empty() && steps > 0 && phases > 0).then_some(Self {
            picture: Image::png(png),
            phases,
            bands: steps * (phases + 1),
            band,
            notes,
        })
    }

    /// Show each key in its position, over a piano with all keys at rest.
    fn draw(&self, c: &Canvas, frame: [f64; 4], pose: &Pose, mirror: bool) {
        let [x, y, w, h] = self.band;
        let place = [
            frame[0] + x * frame[2],
            frame[1] + y * frame[3],
            w * frame[2],
            h * frame[3] * self.bands as f64,
        ];
        let ready = c.preload(&self.picture, place);
        let steps = self.bands / (self.phases + 1);
        let at = |i: usize| (pose.keys[i] * steps as f64).round() as usize;
        let pressed: Vec<_> = (0..88)
            .map(|i| (i, at(i)))
            .filter(|&(_, step)| step > 0)
            .collect();
        if pressed.is_empty() {
            return;
        }
        if !ready || !c.load(&self.picture, place) {
            return super::window::redraw();
        }
        let shape =
            |outline: &[Point]| -> Vec<_> { outline.iter().map(|&p| in_frame(frame, p)).collect() };
        let show = |outlines: &[Vec<Point>], step: usize, phase: usize| {
            let band = (step - 1) * (self.phases + 1) + phase;
            let motion = [1., 0., 0., 1., 0., -(band as f64) * h * frame[3]];
            for outline in outlines {
                c.patch(&self.picture, place, &shape(outline), motion, BACKDROP);
            }
        };
        let glow = |i: usize| {
            let sharp = super::ui::black(openps::LOW + i as u8);
            f64::from(pose.held[i]) * pose.keys[i] * if sharp { 0.62 } else { 0.5 }
        };
        let top = |outlines: &[Vec<Point>]| {
            let heights = outlines.iter().flatten().map(|p| p.1);
            heights.fold(f64::INFINITY, f64::min)
        };
        // What has become visible, before the keys that may cover it again.
        for &(i, step) in &pressed {
            show(&self.notes[i][step - 1].gaps, step, i % self.phases);
        }
        for &(i, step) in &pressed {
            for next in [i + 1, i + 2].into_iter().filter(|&k| k < 88) {
                let step = step.min(at(next));
                if step == 0 {
                    continue;
                }
                let between = &self.notes[i][step - 1].between[next - i - 1];
                show(between, step, self.phases);
                // The rest belongs to the levers or the mirror image.
                let edge = top(&self.notes[i][step - 1].key);
                let light = glow(i).min(glow(next));
                for outline in between {
                    if light > 0. && top(std::slice::from_ref(outline)) >= edge {
                        c.wash(&shape(outline), 0xff9d2e, light);
                    }
                }
            }
        }
        for &(i, step) in &pressed {
            show(&self.notes[i][step - 1].other, step, i % self.phases);
        }
        // The sharps stand in front of the keys beside them.
        for sharps in [false, true] {
            for &(i, step) in &pressed {
                if super::ui::black(openps::LOW + i as u8) != sharps {
                    continue;
                }
                let now = &self.notes[i][step - 1];
                show(&now.key, step, i % self.phases);
                if pose.held[i] {
                    for outline in &now.key {
                        c.wash(&shape(outline), 0xff9d2e, glow(i));
                    }
                    for outline in now.other.iter().filter(|_| mirror) {
                        c.reflected_key(&shape(outline), 0xb97536);
                    }
                }
            }
        }
    }
}

impl Dampers {
    const HEADS: usize = 68;

    fn load(png: &'static [u8], data: &[u8]) -> Option<Self> {
        let mut data = data.strip_prefix(b"OPD1")?;
        let data = &mut data;
        let groups = byte(data)?;
        let central = byte(data)? != 0;
        let band = [
            fraction(data)?,
            fraction(data)?,
            fraction(data)?,
            fraction(data)?,
        ];
        let heads = (0..Self::HEADS)
            .map(|_| {
                let count = byte(data)?;
                Some((points(data, count)?, vector(data)?))
            })
            .collect::<Option<_>>()?;
        let covers = (0..read_u16(data)?)
            .map(|_| {
                let count = byte(data)?;
                points(data, count)
            })
            .collect::<Option<_>>()?;
        (data.is_empty() && groups > 0).then_some(Self {
            picture: Image::png(png),
            groups,
            central,
            band,
            heads,
            covers,
        })
    }

    /// From the far heads to the near ones.
    fn order(&self) -> impl Iterator<Item = usize> {
        let central = self.central;
        (0..Self::HEADS).map(move |i| match (central, i % 2) {
            (false, _) => i,
            // Outside in, around the middle of the keyboard at 44. The
            // heads only reach up to 68.
            (true, _) if i < 20 => i,
            (true, 0) => 20 + (i - 20) / 2,
            (true, _) => Self::HEADS - 1 - (i - 21) / 2,
        })
    }

    /// Lift each head by its own amount. `piano` already shows all of them
    /// at rest, unless it is `bare`.
    fn draw(&self, c: &Canvas, piano: &Image, frame: [f64; 4], lifts: &[f64; 88], bare: bool) {
        let [x, y, w, h] = self.band;
        let place = [
            frame[0] + x * frame[2],
            frame[1] + y * frame[3],
            w * frame[2],
            h * frame[3] * (self.groups + 1) as f64,
        ];
        let ready = c.preload(&self.picture, place);
        if !bare && lifts.iter().all(|&lift| lift <= 0.) || !ready && !bare {
            return;
        }
        if !c.load(&self.picture, place) {
            return;
        }
        let show = |outline: &[Point], band: usize, (u, v): Point| {
            let shape: Vec<_> = (outline.iter())
                .map(|&p| in_frame(frame, p))
                .map(|(x, y)| (x + u, y + v))
                .collect();
            let motion = [1., 0., 0., 1., u, v - band as f64 * h * frame[3]];
            c.patch(&self.picture, place, &shape, motion, BACKDROP);
        };
        if !bare {
            for ((outline, _), &lift) in self.heads.iter().zip(lifts) {
                if lift > 0. {
                    show(outline, 0, (0., 0.));
                }
            }
        }
        for i in self.order() {
            let (outline, (u, v)) = &self.heads[i];
            let lift = lifts[i];
            let travel = (u * frame[2] * lift, v * frame[3] * lift);
            show(outline, 1 + i % self.groups, travel);
        }
        for cover in &self.covers {
            let shape: Vec<_> = cover.iter().map(|&p| in_frame(frame, p)).collect();
            c.patch(piano, frame, &shape, [1., 0., 0., 1., 0., 0.], BACKDROP);
        }
    }
}

fn in_frame([x, y, w, h]: [f64; 4], (u, v): Point) -> Point {
    (x + u * w, y + v * h)
}

impl Moves {
    fn load(data: &[u8]) -> Option<Self> {
        let mut data = data.strip_prefix(b"OPM4")?;
        let data = &mut data;
        let pedals = (0..3).map(|_| Lever::load(data)).collect::<Option<_>>()?;
        data.is_empty().then_some(Self { pedals })
    }
}

impl View {
    fn load(png: &'static [u8], mut marks: &[u8], moves: &[u8]) -> Option<Self> {
        marks = marks.strip_prefix(b"OPS2")?;
        let piano = Image::png(png);
        let mut notes = Vec::with_capacity(88);
        for _ in 0..88 {
            let (&vertices, rest) = marks.split_first()?;
            if !matches!(vertices, 4 | 8) {
                return None;
            }
            marks = rest;
            let mut outline = || {
                (0..vertices)
                    .map(|_| point(&mut marks))
                    .collect::<Option<Vec<_>>>()
            };
            let key = outline()?;
            let reflection = outline()?;
            let (&count, rest) = marks.split_first()?;
            marks = rest;
            if !(1..=3).contains(&count) {
                return None;
            }
            let mut wires = Vec::with_capacity(usize::from(count));
            for _ in 0..count {
                let n = usize::from(read_u16(&mut marks)?);
                if n > marks.len() / 10 {
                    return None;
                }
                let mut spans = Vec::with_capacity(n);
                for _ in 0..n {
                    spans.push(Span {
                        ends: [point(&mut marks)?, point(&mut marks)?],
                        diameter: fraction(&mut marks)?,
                    });
                }
                wires.push(spans);
            }
            notes.push(Highlight {
                key,
                reflection,
                wires,
            });
        }
        let moves = if moves.is_empty() {
            None
        } else {
            Some(Moves::load(moves)?)
        };
        marks.is_empty().then_some(Self {
            piano,
            notes,
            moves,
            keys: None,
            dampers: None,
        })
    }
}

// Keep every camera paired with the projection from the same render.
macro_rules! portrait {
    ($name:literal) => {
        (
            include_bytes!(concat!("../../macos/grand/", $name, ".png")),
            include_bytes!(concat!("../../macos/grand/", $name, ".marks")),
            include_bytes!(concat!("../../macos/grand/", $name, ".moves")),
        )
    };
}
const ASSETS: [(&[u8], &[u8], &[u8]); 6] = [
    portrait!("shut"),
    portrait!("half"),
    portrait!("open"),
    portrait!("front-shut"),
    portrait!("front-half"),
    portrait!("front-open"),
];
// The cutaway without hammers and dampers, and the outlines of its strings.
const ACTION: (&[u8], &[u8], &[u8]) = (
    include_bytes!("../../macos/grand/action-empty.png"),
    include_bytes!("../../macos/grand/action-empty.marks"),
    &[],
);

macro_rules! heads {
    ($name:literal) => {
        Some((
            include_bytes!(concat!("../../macos/grand/", $name, "-pads.png")),
            include_bytes!(concat!("../../macos/grand/", $name, ".pads")),
        ))
    };
}
// In the order of ASSETS, then for the action.
const HEADS: [Option<(&[u8], &[u8])>; 7] = [
    None,
    heads!("half"),
    heads!("open"),
    None,
    heads!("front-half"),
    heads!("front-open"),
    heads!("action"),
];

macro_rules! pressed {
    ($name:literal) => {
        (
            include_bytes!(concat!("../../macos/grand/", $name, "-keys.png")),
            include_bytes!(concat!("../../macos/grand/", $name, ".keys")),
        )
    };
}
// For the three angles. The lid does not change the light on the keys.
const KEYS: [(&[u8], &[u8]); 3] = [pressed!("side"), pressed!("front"), pressed!("action")];

macro_rules! frames {
    ($($name:literal)*) => {
        [$(include_bytes!(concat!("../../macos/grand/", $name, ".png"))),*]
    };
}
// The same cutaway with every hammer at one position, in
// equal steps from rest to full travel.
const STEPS: usize = 7;
const REEL: [&[u8]; STEPS] = frames!("action-0" "action-1" "action-2" "action-3"
    "action-4" "action-5" "action-6");
const OUTLINES: &[u8] = include_bytes!("../../macos/grand/action.reel");

// The front leaf unfolds in seven frames, then the lid rises. Its portrait
// at half height falls between the two groups of seven.
const UNFOLD: usize = 14;
const RAISE: usize = 7;
const LID: [[&[u8]; UNFOLD + RAISE]; 2] = [
    frames!("lid-side-00" "lid-side-01" "lid-side-02" "lid-side-03" "lid-side-04"
        "lid-side-05" "lid-side-06" "lid-side-07" "lid-side-08" "lid-side-09" "lid-side-10"
        "lid-side-11" "lid-side-12" "lid-side-13" "lid-side-14" "lid-side-15" "lid-side-16"
        "lid-side-17" "lid-side-18" "lid-side-19" "lid-side-20"),
    frames!("lid-front-00" "lid-front-01" "lid-front-02" "lid-front-03" "lid-front-04"
        "lid-front-05" "lid-front-06" "lid-front-07" "lid-front-08" "lid-front-09" "lid-front-10"
        "lid-front-11" "lid-front-12" "lid-front-13" "lid-front-14" "lid-front-15" "lid-front-16"
        "lid-front-17" "lid-front-18" "lid-front-19" "lid-front-20"),
];

/// Where the lid stands between closed and fully open, in frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lid(usize);

impl Lid {
    const HALF: usize = UNFOLD + 1;
    const OPEN: usize = Self::HALF + RAISE + 1;

    /// The resting place for a lid setting of 0, 0.5 or 1.
    pub fn at(setting: f32) -> Self {
        Self([0, Self::HALF, Self::OPEN][stop(setting)])
    }

    /// One frame towards the setting. False once it has arrived.
    pub fn follow(&mut self, setting: f32) -> bool {
        let Self(target) = Self::at(setting);
        let before = self.0;
        self.0 = if before < target {
            before + 1
        } else {
            before - usize::from(before > target)
        };
        before != self.0
    }

    /// The finished portrait at this place, or else the frame in between.
    fn picture(self) -> Result<usize, usize> {
        match self.0 {
            0 => Ok(0),
            Self::HALF => Ok(1),
            Self::OPEN => Ok(2),
            at if at < Self::HALF => Err(at - 1),
            at => Err(at - 2),
        }
    }
}

fn stop(setting: f32) -> usize {
    (setting.clamp(0., 1.) * 2.).round() as usize
}

/// All notes, in pairs from the ends of the keyboard to its middle.
fn inwards() -> impl Iterator<Item = usize> {
    (0..44).flat_map(|i| [i, 87 - i])
}

/// Outlines of one hammer in the action view.
struct Mechanism {
    parts: Vec<Stage>,
}

/// The visible outlines in one frame.
struct Stage {
    shank: Vec<Point>,
    head: Vec<Point>,
}

struct Reel {
    frames: [Image; STEPS],
    notes: Vec<Mechanism>,
}

impl Reel {
    fn load(data: &[u8]) -> Option<Self> {
        let mut data = data.strip_prefix(b"OPR5")?;
        let data = &mut data;
        if byte(data)? != STEPS {
            return None;
        }
        fn shape(data: &mut &[u8]) -> Option<Vec<Point>> {
            let count = byte(data)?;
            points(data, count)
        }
        let notes = (0..88)
            .map(|_| {
                let parts = (0..STEPS)
                    .map(|_| {
                        Some(Stage {
                            shank: shape(data)?,
                            head: shape(data)?,
                        })
                    })
                    .collect::<Option<_>>()?;
                Some(Mechanism { parts })
            })
            .collect::<Option<_>>()?;
        data.is_empty().then_some(Self {
            frames: REEL.map(Image::png),
            notes,
        })
    }
}

thread_local! {
    static VIEWS: [OnceCell<Option<View>>; ASSETS.len() + 1] =
        const { [const { OnceCell::new() }; ASSETS.len() + 1] };
    static MECHANISM: OnceCell<Option<Reel>> = const { OnceCell::new() };
    static MOVING_LID: [[Image; UNFOLD + RAISE]; 2] = LID.map(|side| side.map(Image::png));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    Side,
    Front,
    Action,
}

/// Everything that moves, as fractions of its full travel.
#[derive(Clone, PartialEq)]
pub struct Pose {
    pub held: [bool; 88],
    pub keys: [f64; 88],
    pub dampers: [f64; 88],
    pub hammers: [f64; 88],
    pub pedals: [f64; 3], // soft, sostenuto, sustain
}

impl Pose {
    pub const REST: Self = Self {
        held: [false; 88],
        keys: [0.; 88],
        dampers: [0.; 88],
        hammers: [0.; 88],
        pedals: [0.; 3],
    };

    /// Move part of the way towards a target. The audio thread reports
    /// positions once per block, which would look jerky on its own.
    pub fn follow(&mut self, target: &Self) {
        self.held = target.held;
        let pairs = (self.keys.iter_mut().zip(&target.keys))
            .chain(self.dampers.iter_mut().zip(&target.dampers))
            .chain(self.pedals.iter_mut().zip(&target.pedals));
        for (x, &to) in pairs {
            *x += 0.62 * (to - *x);
            if (*x - to).abs() < 0.02 {
                *x = to;
            }
        }
        for (x, &to) in self.hammers.iter_mut().zip(&target.hammers) {
            // Show every blow at once and let the hammer fall back visibly.
            *x = if to >= *x || *x - to < 0.02 {
                to
            } else {
                *x + 0.55 * (to - *x)
            };
        }
    }
}

// A single placement is used for the photo, lights and mouse input.
#[derive(Clone, Copy)]
pub struct Portrait {
    angle: Angle,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Portrait {
    pub fn new(angle: Angle, (cx, cy): Point, size: f64) -> Self {
        let w = size * 650.;
        let h = size * if angle == Angle::Front { 845. } else { 395. };
        Self {
            angle,
            x: cx - w / 2.,
            y: cy - h / 2.,
            w,
            h,
        }
    }

    fn view<T>(self, lid: f32, f: impl FnOnce(&View) -> T) -> Option<T> {
        let index = match self.angle {
            Angle::Side => stop(lid),
            Angle::Front => 3 + stop(lid),
            Angle::Action => ASSETS.len(),
        };
        VIEWS.with(|views| {
            let (png, marks, moves) = ASSETS.get(index).copied().unwrap_or(ACTION);
            views[index]
                .get_or_init(|| {
                    let mut view = View::load(png, marks, moves)?;
                    view.dampers = HEADS[index].and_then(|(png, data)| Dampers::load(png, data));
                    let (png, data) = KEYS[index / 3];
                    view.keys = Keys::load(png, data);
                    Some(view)
                })
                .as_ref()
                .map(f)
        })
    }

    // Slice the projected key outlines at the mouse's depth. The natural
    // keys narrow beside the sharps and both taper in perspective.
    pub fn key_at(self, x: f64, y: f64) -> Option<(u8, f64)> {
        let u = (x - self.x) / self.w;
        let v = (y - self.y) / self.h;
        self.view(1., |view| {
            let mut best = None;
            let mut nearest = 0.52 / 650.;
            for (i, note) in view.notes.iter().enumerate() {
                let key = &note.key;
                let front = key[0].1;
                let back = key.iter().map(|p| p.1).fold(front, f64::min);
                if v < back || v > front {
                    continue;
                }
                let mut left = f64::INFINITY;
                let mut right = f64::NEG_INFINITY;
                for (&(a, b), &(c, d)) in key.iter().zip(key.iter().cycle().skip(1)) {
                    if b != d && v >= b.min(d) && v <= b.max(d) {
                        let edge = a + (c - a) * ((v - b) / (d - b));
                        left = left.min(edge);
                        right = right.max(edge);
                    }
                }
                let distance = (left - u).max(u - right);
                if distance < nearest {
                    nearest = distance;
                    best = Some((openps::LOW + i as u8, (v - back) / (front - back)));
                }
            }
            best
        })?
    }

    pub fn draw(self, c: &Canvas, lid: Lid, pose: &Pose) {
        if self.angle == Angle::Action {
            return self.draw_action(c, pose);
        }
        let frame = [self.x, self.y, self.w, self.h];
        let moving = match lid.picture() {
            Ok(portrait) => {
                let setting = portrait as f32 * 0.5;
                // Decoding a portrait takes longer than one frame. Keep the
                // last frame of the movement up until it is ready.
                let ready = self
                    .view(setting, |view| c.preload(&view.piano, frame))
                    .unwrap_or(true);
                let neighbour = match portrait {
                    0 => 0,
                    1 => UNFOLD - 1,
                    _ => UNFOLD + RAISE - 1,
                };
                if ready || !self.lid_frame(neighbour, |image| c.preload(image, frame)) {
                    return self.draw_portrait(c, setting, None, pose);
                }
                super::window::redraw();
                (setting, neighbour)
            }
            Err(index) => {
                // Get the next frames and both ends of the way ready.
                for next in index.saturating_sub(4)..(index + 5).min(UNFOLD + RAISE) {
                    self.lid_frame(next, |image| c.preload(image, frame));
                }
                for setting in [0., 0.5, 1.] {
                    self.view(setting, |view| c.preload(&view.piano, frame));
                }
                (if index < UNFOLD { 0. } else { 0.5 }, index)
            }
        };
        self.draw_portrait(c, moving.0, Some(moving.1), pose);
    }

    fn lid_frame<T>(self, index: usize, f: impl FnOnce(&Image) -> T) -> T {
        MOVING_LID.with(|sides| f(&sides[usize::from(self.angle == Angle::Front)][index]))
    }

    /// Free the frames of a finished movement.
    pub fn forget_motion() {
        MOVING_LID.with(|sides| sides.iter().flatten().for_each(Image::forget));
    }

    fn draw_portrait(self, c: &Canvas, lid: f32, moving: Option<usize>, pose: &Pose) {
        match moving {
            Some(index) => self.lid_frame(index, |image| {
                self.view(lid, |view| self.draw_view(c, view, image, false, pose));
            }),
            None => {
                self.view(lid, |view| self.draw_view(c, view, &view.piano, true, pose));
            }
        }
    }

    /// The cutaway. Each note shows its key and hammer from the
    /// frame closest to their position.
    fn draw_action(self, c: &Canvas, pose: &Pose) {
        let frame = [self.x, self.y, self.w, self.h];
        MECHANISM.with(|slot| {
            let Some(reel) = slot.get_or_init(|| Reel::load(OUTLINES)) else {
                return;
            };
            self.view(1., |view| {
                for image in &reel.frames {
                    c.preload(image, frame);
                }
                let Some(frame) = c.image(&view.piano, frame) else {
                    return;
                };
                let step = |x: f64| (x * (STEPS - 1) as f64).round() as usize;
                let shape = |p: &[Point]| p.iter().map(|&p| in_frame(frame, p)).collect::<Vec<_>>();
                let show = |p: &[Point], step: usize| {
                    const STILL: [f64; 6] = [1., 0., 0., 1., 0., 0.];
                    if !p.is_empty() && c.load(&reel.frames[step], frame) {
                        c.patch(&reel.frames[step], frame, &shape(p), STILL, BACKDROP);
                    }
                };
                if let Some(keys) = &view.keys {
                    keys.draw(c, frame, pose, false);
                }
                if let Some(dampers) = &view.dampers {
                    dampers.draw(c, &view.piano, frame, &pose.dampers, true);
                }
                self.draw_strings(c, view, frame, &pose.held);
                // From both ends of the keyboard to the camera in the middle,
                // since each hammer hides some of the next one further out.
                for i in inwards() {
                    let at = step(pose.hammers[i]);
                    let Stage { shank, head } = &reel.notes[i].parts[at];
                    show(shank, at);
                    show(head, at);
                    if pose.held[i] {
                        c.wash(&shape(head), 0xff9d2e, 0.42);
                    }
                }
            });
        });
    }

    fn draw_view(self, c: &Canvas, view: &View, piano: &Image, still: bool, pose: &Pose) {
        let held = &pose.held;
        let Some(moves) = &view.moves else {
            return;
        };
        let Some(frame) = c.image(piano, [self.x, self.y, self.w, self.h]) else {
            return;
        };
        for (pedal, &travel) in moves.pedals.iter().zip(&pose.pedals) {
            if travel > 0. {
                pedal.draw(c, piano, frame, travel);
            }
        }
        if let Some(keys) = &view.keys {
            keys.draw(c, frame, pose, true);
        }
        // Between two resting places the lid hides other strings than the
        // outlines know about.
        if !still {
            return;
        }
        self.draw_strings(c, view, frame, held);
        if let Some(dampers) = &view.dampers {
            dampers.draw(c, piano, frame, &pose.dampers, false);
        }
    }

    /// Light up the visible part of each held note's strings.
    fn draw_strings(self, c: &Canvas, view: &View, [x, y, w, h]: [f64; 4], held: &[bool; 88]) {
        let active = view
            .notes
            .iter()
            .zip(held)
            .filter_map(|(note, down)| down.then_some(note));
        // Paint all halos before the cores. Keep each note's paths local
        // so Quartz needn't rasterize a single path across the whole harp.
        let size = w / 650.;
        let gauges = if self.angle == Angle::Side {
            [0.20, 0.32, 0.46, 0.65]
        } else {
            [0.34, 0.53, 0.78, 1.04]
        };
        for (spread, color, alpha) in [
            (3.1, 0xff7911, 0.28),
            (1.65, 0xffab25, 0.80),
            (1., 0xfffbd6, 1.),
        ] {
            for note in active.clone() {
                let mut low = 0.;
                for (i, width) in gauges.into_iter().enumerate() {
                    let high = if i + 1 == gauges.len() {
                        f64::INFINITY
                    } else {
                        width * 1.20
                    };
                    let lines = note
                        .wires
                        .iter()
                        .flatten()
                        .filter(|s| (low..high).contains(&(s.diameter * 650.)))
                        .map(|s| s.ends.map(|(u, v)| (x + u * w, y + v * h)));
                    c.segments(lines, width * size * spread, color, alpha);
                    low = high;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn front_outlines_play_all_keys_and_ignore_their_reflections() {
        for size in [0.7, 1., 1.4, 1.9] {
            let frame = Portrait::new(Angle::Front, (500., 410.), size);
            let hit = |(x, y): Point| frame.key_at(frame.x + x * frame.w, frame.y + y * frame.h);
            frame
                .view(1., |view| {
                    for (i, n) in view.notes.iter().enumerate() {
                        let key = &n.key;
                        let middle = |a: Point, b: Point| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
                        let front = middle(key[0], key[1]);
                        let top = if key.len() == 8 {
                            middle(key[4], key[5])
                        } else {
                            middle(key[2], key[3])
                        };
                        let at = |t: f64| {
                            hit((top.0 + (front.0 - top.0) * t, top.1 + (front.1 - top.1) * t))
                        };
                        let midi = i as u8 + openps::LOW;
                        for depth in [0.04, 0.25, 0.7, 0.95] {
                            let (note, force) =
                                at(depth).unwrap_or_else(|| panic!("missed {midi} at {depth}"));
                            assert_eq!(note, midi);
                            assert!((force - depth).abs() < 0.001);
                        }
                        assert!(hit(middle(n.reflection[0], n.reflection[1])).is_none());
                    }
                })
                .unwrap();
        }
    }

    #[test]
    fn every_string_is_mapped_separately_in_the_front_camera() {
        for (image, marks, moves) in [ASSETS[4], ASSETS[5]] {
            let view = View::load(image, marks, moves).unwrap();
            assert_eq!(view.notes.iter().map(|n| n.wires.len()).sum::<usize>(), 243);
            for (i, n) in view.notes.iter().enumerate() {
                let expected = match i {
                    0..8 => 1,
                    8..13 => 2,
                    _ => 3,
                };
                assert_eq!(n.wires.len(), expected);
                for (j, wire) in n.wires.iter().enumerate() {
                    assert!(!wire.is_empty());
                    assert!(wire.iter().all(|s| s.ends[0] != s.ends[1]));
                    for other in &n.wires[..j] {
                        assert!(!wire.iter().any(|a| other.iter().any(|b| b.ends == a.ends)));
                    }
                }
            }
            assert!(View::load(image, &marks[..marks.len() - 1], moves).is_none());
            assert!(View::load(image, &marks[4..], moves).is_none());
        }
    }

    #[test]
    fn pedals_move_the_right_way_from_the_right_place() {
        let frame = [40., 60., 650., 845.];
        for (_, _, moves) in ASSETS {
            let m = Moves::load(moves).unwrap();
            assert!(Moves::load(&moves[..moves.len() - 1]).is_none());
            for lever in &m.pedals {
                let travel = |p: Point, amount| {
                    let [a, b, c, d, u, v] = lever.motion(frame, amount);
                    let (x, y) = in_frame(frame, p);
                    (a * x + c * y + u - x, b * x + d * y + v - y)
                };
                for hinge in lever.still {
                    let (x, y) = travel(hinge, 1.);
                    assert!(x.abs() < 1e-6 && y.abs() < 1e-6);
                }
                let (x, y) = travel(lever.moving, 0.5);
                assert!((x - lever.shift.0 * 325.).abs() < 1e-6);
                assert!((y - lever.shift.1 * 422.5).abs() < 1e-6);
                // Down by a visible but small distance.
                assert!((0.5..6.).contains(&(2. * y)), "{y}");
            }
        }
    }

    #[test]
    fn a_pressed_key_goes_down_without_its_neighbours() {
        for (view, (png, data)) in KEYS.into_iter().enumerate() {
            let keys = Keys::load(png, data).unwrap();
            assert!(Keys::load(png, &data[..data.len() - 1]).is_none());
            let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
            assert_eq!(height as usize % keys.bands, 0);
            let [x, y, w, h] = keys.band;
            let area = |s: &[Point]| {
                let edges = s.iter().zip(s.iter().cycle().skip(1));
                edges.map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>().abs() / 2.
            };
            let middle = |s: &[Point]| {
                let across = s.iter().map(|p| p.0);
                (across.clone().fold(1., f64::min) + across.fold(0., f64::max)) / 2.
            };
            let top = |now: &Pressed| now.key[0].iter().map(|p| p.1).fold(1., f64::min);
            for (i, steps) in keys.notes.iter().enumerate() {
                assert_eq!(steps.len(), 4);
                for now in steps {
                    let between = now.between.iter().flatten();
                    let shapes = now.key.iter().chain(&now.other).chain(&now.gaps);
                    for &(u, v) in shapes.chain(between).flatten() {
                        assert!(u > x - 1e-4 && u < x + w + 1e-4);
                        assert!(v > y - 1e-4 && v < y + h + 1e-4);
                    }
                    assert!(!now.gaps.is_empty());
                    // From the side a sharp hides part of the pressed key.
                    let change = area(&now.key[0]) / area(&steps[0].key[0]);
                    assert!(
                        (0.3..1.7).contains(&change),
                        "view {view}, key {i}: {change}"
                    );
                }
                assert!(top(&steps[3]) >= top(&steps[0]), "view {view}, key {i}");
            }
            for octave in keys.notes.windows(13) {
                assert!(middle(&octave[0][3].key[0]) < middle(&octave[12][3].key[0]));
            }
        }
    }

    #[test]
    fn every_damper_has_its_own_picture_and_rises_without_its_neighbour() {
        for (index, heads) in HEADS.into_iter().enumerate() {
            let Some((png, data)) = heads else {
                assert!(index == 0 || index == 3);
                continue;
            };
            let d = Dampers::load(png, data).unwrap();
            assert!(Dampers::load(png, &data[..data.len() - 1]).is_none());
            let mut order: Vec<_> = d.order().collect();
            if d.central {
                // Each head comes after its outer neighbour.
                let at = |i| order.iter().position(|&k| k == i).unwrap();
                assert!((1..44).all(|i| at(i) > at(i - 1)));
                assert!((44..67).all(|i| at(i) > at(i + 1)));
            }
            order.sort_unstable();
            assert!(order.into_iter().eq(0..68));
            let [x, y, w, h] = d.band;
            for (outline, shift) in &d.heads {
                assert!(outline.len() > 3 && shift.1 < 0.);
                for &(u, v) in outline {
                    assert!((x..x + w).contains(&u) && (y..y + h).contains(&v));
                }
            }
            // Heads in the same picture stay apart from each other. From the
            // side they stand on a slope, and their ends pass by closely.
            let side = |i: usize| {
                let across = d.heads[i].0.iter().map(|p| p.0);
                (across.clone().fold(1., f64::min), across.fold(0., f64::max))
            };
            for i in 0..68 - d.groups {
                assert!(
                    side(i).1 < side(i + d.groups).0 + 0.002,
                    "view {index}, head {i}"
                );
            }
        }
    }

    #[test]
    fn the_lid_passes_every_frame_once_in_both_directions() {
        let mut lid = Lid::at(0.);
        let mut seen = vec![lid.picture()];
        while lid.follow(1.) {
            seen.push(lid.picture());
        }
        assert_eq!(seen.len(), UNFOLD + RAISE + 3);
        assert_eq!((seen[0], *seen.last().unwrap()), (Ok(0), Ok(2)));
        let frames: Vec<_> = seen.iter().filter_map(|p| p.err()).collect();
        assert_eq!(frames, (0..UNFOLD + RAISE).collect::<Vec<_>>());
        assert!(lid == Lid::at(1.));
        // Turn around on the way.
        for _ in 0..5 {
            assert!(lid.follow(0.5));
        }
        while lid.follow(0.5) {}
        assert_eq!(lid.picture(), Ok(1));
        while lid.follow(0.) {}
        assert_eq!(lid.picture(), Ok(0));
    }

    #[test]
    fn the_action_has_a_rising_hammer_for_every_key() {
        let reel = Reel::load(OUTLINES).unwrap();
        assert!(Reel::load(&OUTLINES[..OUTLINES.len() - 1]).is_none());
        let (png, marks, _) = ACTION;
        let view = View::load(png, marks, &[]).unwrap();
        assert_eq!(view.notes.len(), 88);
        let top = |p: &[Point]| p.iter().map(|p| p.1).fold(1., f64::min);
        for (i, note) in reel.notes.iter().enumerate() {
            for pair in note.parts.windows(2) {
                let Stage { shank, head } = &pair[1];
                assert!(shank.len() > 3 && head.len() > 3);
                assert!(top(head) < top(&pair[0].head), "hammer {i}");
            }
        }
        let mut all: Vec<_> = inwards().collect();
        assert_eq!((all[0], all[87]), (0, 44));
        all.sort_unstable();
        assert!(all.into_iter().eq(0..88));
        let size = |png: &[u8]| png[16..24].to_vec();
        assert!(REEL.iter().all(|frame| size(frame) == size(png)));
    }

    #[test]
    fn a_pose_settles_exactly_on_its_target() {
        let mut target = Pose::REST;
        target.keys[4] = 1.;
        target.dampers = [0.43; 88];
        target.pedals[2] = 1.;
        target.hammers[4] = 1.;
        let mut pose = Pose::REST;
        pose.follow(&target);
        assert!(pose.keys[4] > 0.5 && pose.keys[4] < 1.);
        // A blow shows at once, however short.
        assert_eq!(pose.hammers[4], 1.);
        target.hammers[4] = 0.;
        pose.follow(&target);
        assert!(pose.hammers[4] > 0.2);
        for _ in 0..8 {
            pose.follow(&target);
        }
        assert!(pose == target);
    }

    #[test]
    fn lid_images_and_projected_notes_agree() {
        for (camera, bank) in ASSETS.as_chunks::<3>().0.iter().enumerate() {
            let [shut, half, open] =
                bank.map(|(png, marks, moves)| View::load(png, marks, moves).unwrap());
            assert!(shut.notes.iter().flat_map(|n| &n.wires).all(Vec::is_empty));
            assert_eq!(
                shut.notes.iter().filter(|note| note.key.len() == 8).count(),
                if camera == 0 { 0 } else { 52 }
            );
            // Check image aspect against the canvas height used by each camera.
            for (png, ..) in bank {
                let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
                let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
                assert!(width >= 4160, "preview image in the shipped portrait set");
                assert_eq!(height * 650, width * [395, 845][camera]);
            }
            for other in [half, open] {
                // Some treble strings are behind the rim in the oblique view.
                assert!(
                    other
                        .notes
                        .iter()
                        .flat_map(|n| &n.wires)
                        .filter(|w| !w.is_empty())
                        .count()
                        >= [200, 243][camera]
                );
                for (a, b) in shut.notes.iter().zip(&other.notes) {
                    assert_eq!(a.key, b.key);
                    assert_eq!(a.reflection, b.reflection);
                    assert!(a.key[0].0 < a.key[1].0);
                    assert!(a.key[0].1 > a.key[3].1);
                    assert!(a.reflection[0].1 < a.key[0].1);
                    assert_eq!(a.wires.len(), b.wires.len());
                    for span in b.wires.iter().flatten() {
                        assert!(span.diameter > 0. && span.diameter < 0.005);
                        assert!(span.ends.iter().all(|point| point.1 < a.key[0].1));
                    }
                }
            }
        }
    }
}
