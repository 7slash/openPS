//! Offline-lit views of one concert grand. The renderer in art/cfx
//! also projects each key and clips its wire against the cabinet and braces.
#![forbid(unsafe_code)]
use super::canvas::{Canvas, Image, Point};
use std::cell::OnceCell;

struct Highlight {
    key: Vec<Point>,
    reflection: Vec<Point>,
    wires: Vec<[Point; 2]>,
}
struct View {
    piano: Image,
    notes: Vec<Highlight>,
}

fn point(data: &mut &[u8]) -> Option<Point> {
    let ([a, b, c, d], rest) = data.split_first_chunk::<4>()?;
    *data = rest;
    let fraction = |a, b| f64::from(u16::from_le_bytes([a, b])) / 65535.;
    Some((fraction(*a, *b), fraction(*c, *d)))
}

impl View {
    fn load(png: &[u8], mut marks: &[u8]) -> Option<Self> {
        let piano = Image::png(png)?;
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
            let mut wires = Vec::with_capacity(usize::from(count));
            for _ in 0..count {
                wires.push([point(&mut marks)?, point(&mut marks)?]);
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

impl Angle {
    pub fn draw(self, c: &Canvas, (cx, cy): Point, size: f64, lid: f32, held: &[bool; 88]) {
        let (base, height) = match self {
            Self::Side => (0, 395.),
            Self::Front => (3, 845.),
        };
        let idx = base + (lid.clamp(0., 1.) * 2.).round() as usize;
        let w = size * 650.;
        let h = size * height;
        let x = cx - w * 0.5;
        let y = cy - h * 0.5;
        let place = |(u, v): Point| (x + u * w, y + v * h);
        VIEWS.with(|views| {
            let (png, marks) = ASSETS[idx];
            if let Some(view) = views[idx].get_or_init(|| View::load(png, marks)) {
                c.image(&view.piano, x, y, w, h);
                let active = view.notes.iter().zip(held).filter(|(_, down)| **down);
                // Map both outlines in one transform without allocating paths per frame.
                c.group([w, 0., 0., h, x, y], || {
                    for (note, _) in active.clone() {
                        c.poly(&note.reflection, 0x976535);
                        c.poly(&note.key, 0xffad46);
                    }
                });
                for (note, _) in active {
                    for segment in &note.wires {
                        let wire = segment.map(place);
                        // Keep the light core legible against both spruce and copper.
                        c.line(&wire, 1.40 * size, 0xef9d39);
                        c.line(&wire, 0.78 * size, 0xfff5b5);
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
    fn lid_images_and_projected_notes_agree() {
        for (camera, bank) in ASSETS.as_chunks::<3>().0.iter().enumerate() {
            let [shut, half, open] = bank.map(|(png, marks)| View::load(png, marks).unwrap());
            assert!(shut.notes.iter().all(|n| n.wires.is_empty()));
            assert_eq!(
                shut.notes.iter().filter(|note| note.key.len() == 8).count(),
                if camera == 0 { 0 } else { 52 }
            );
            // Check image aspect against the canvas height used by each camera.
            for (png, _) in bank {
                let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
                let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
                assert_eq!(height * 650, width * [395, 845][camera]);
            }
            for other in [half, open] {
                // Some treble strings are behind the rim in the oblique view.
                assert!(
                    other.notes.iter().filter(|n| !n.wires.is_empty()).count() >= [70, 86][camera]
                );
                for (a, b) in shut.notes.iter().zip(&other.notes) {
                    assert_eq!(a.key, b.key);
                    assert_eq!(a.reflection, b.reflection);
                    assert!(a.key[0].0 < a.key[1].0);
                    assert!(a.key[0].1 > a.key[3].1);
                    assert!(a.reflection[0].1 < a.key[0].1);
                    for wire in &b.wires {
                        assert!(wire.iter().all(|point| point.1 < a.key[0].1));
                    }
                }
            }
        }
    }
}
