//! Offline-lit views of one concert grand. The renderer in art/cfx
//! also projects each key and clips every physical wire against the instrument.
#![forbid(unsafe_code)]
use super::canvas::{Canvas, Image, Point};
use std::cell::OnceCell;

struct Span {
    ends: [Point; 2],
    diameter: f64,
}

struct Highlight {
    key: Vec<Point>,
    reflection: Vec<Point>,
    wires: Vec<Vec<Span>>,
}
struct View {
    piano: Image,
    notes: Vec<Highlight>,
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

impl View {
    fn load(png: &'static [u8], mut marks: &[u8]) -> Option<Self> {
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
        marks.is_empty().then_some(Self { piano, notes })
    }
}

// Keep every camera paired with the projection from the same render.
macro_rules! portrait {
    ($name:literal) => {
        (
            include_bytes!(concat!("../../macos/grand/", $name, ".png")),
            include_bytes!(concat!("../../macos/grand/", $name, ".marks")),
        )
    };
}
const ASSETS: [(&[u8], &[u8]); 6] = [
    portrait!("shut"),
    portrait!("half"),
    portrait!("open"),
    portrait!("front-shut"),
    portrait!("front-half"),
    portrait!("front-open"),
];
thread_local! {
    static VIEWS: [OnceCell<Option<View>>; ASSETS.len()] =
        const { [const { OnceCell::new() }; ASSETS.len()] };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    Side,
    Front,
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
        let h = size * if angle == Angle::Side { 395. } else { 845. };
        Self {
            angle,
            x: cx - w / 2.,
            y: cy - h / 2.,
            w,
            h,
        }
    }

    fn view<T>(self, lid: f32, f: impl FnOnce(&View) -> T) -> Option<T> {
        let base = if self.angle == Angle::Side { 0 } else { 3 };
        let index = base + (lid.clamp(0., 1.) * 2.).round() as usize;
        VIEWS.with(|views| {
            let (png, marks) = ASSETS[index];
            views[index]
                .get_or_init(|| View::load(png, marks))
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

    pub fn draw(self, c: &Canvas, lid: f32, held: &[bool; 88]) {
        let Self { x, y, w, h, angle } = self;
        self.view(lid, |view| {
            let Some([x, y, w, h]) = c.image(&view.piano, [x, y, w, h]) else {
                return;
            };
            if !held.contains(&true) {
                return;
            }
            let active = view
                .notes
                .iter()
                .zip(held)
                .filter_map(|(note, down)| down.then_some(note));
            c.group([w, 0., 0., h, x, y], || {
                for note in active.clone() {
                    c.reflected_key(&note.reflection, 0xb97536);
                    c.poly(&note.key, 0xffad46);
                }
            });
            // Paint all halos before the cores. Keep each note's paths local
            // so Quartz needn't rasterize a single path across the whole harp.
            let size = w / 650.;
            let gauges = if angle == Angle::Front {
                [0.34, 0.53, 0.78, 1.04]
            } else {
                [0.20, 0.32, 0.46, 0.65]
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
        });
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
        for (image, marks) in [ASSETS[4], ASSETS[5]] {
            let view = View::load(image, marks).unwrap();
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
            assert!(View::load(image, &marks[..marks.len() - 1]).is_none());
            assert!(View::load(image, &marks[4..]).is_none());
        }
    }

    #[test]
    fn lid_images_and_projected_notes_agree() {
        for (camera, bank) in ASSETS.as_chunks::<3>().0.iter().enumerate() {
            let [shut, half, open] = bank.map(|(png, marks)| View::load(png, marks).unwrap());
            assert!(shut.notes.iter().flat_map(|n| &n.wires).all(Vec::is_empty));
            assert_eq!(
                shut.notes.iter().filter(|note| note.key.len() == 8).count(),
                if camera == 0 { 0 } else { 52 }
            );
            // Check image aspect against the canvas height used by each camera.
            for (png, _) in bank {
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
