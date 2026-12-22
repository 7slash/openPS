//! Offline-lit views of one concert grand. The renderer in examples/portrait
//! also projects each key and clips its wire against the cabinet and braces.
#![forbid(unsafe_code)]
use super::canvas::{Canvas, Image, Point};
use std::cell::OnceCell;

struct Highlight {
    key: [Point; 4],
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
            let key = [
                point(&mut marks)?,
                point(&mut marks)?,
                point(&mut marks)?,
                point(&mut marks)?,
            ];
            let (&count, rest) = marks.split_first()?;
            marks = rest;
            let mut wires = Vec::with_capacity(usize::from(count));
            for _ in 0..count {
                wires.push([point(&mut marks)?, point(&mut marks)?]);
            }
            notes.push(Highlight { key, wires });
        }
        marks.is_empty().then_some(Self { piano, notes })
    }
}

const ASSETS: [(&[u8], &[u8]); 3] = [
    (
        include_bytes!("../../macos/grand/shut.png"),
        include_bytes!("../../macos/grand/shut.marks"),
    ),
    (
        include_bytes!("../../macos/grand/half.png"),
        include_bytes!("../../macos/grand/half.marks"),
    ),
    (
        include_bytes!("../../macos/grand/open.png"),
        include_bytes!("../../macos/grand/open.marks"),
    ),
];
thread_local! {
    static VIEWS:[OnceCell<Option<View>>;3]=const{[const{OnceCell::new()};3]};
}
pub fn draw(c: &Canvas, (cx, cy): Point, size: f64, lid: f32, held: &[bool; 88]) {
    let idx = (lid.clamp(0., 1.) * 2.).round() as usize;
    let w = size * 650.;
    let h = size * 395.;
    let x = cx - w * 0.5;
    let y = cy - h * 0.5;
    let place = |(u, v): Point| (x + u * w, y + v * h);
    VIEWS.with(|views| {
        let (png, marks) = ASSETS[idx];
        if let Some(view) = views[idx].get_or_init(|| View::load(png, marks)) {
            c.image(&view.piano, x, y, w, h);
            for (note, down) in view.notes.iter().zip(held) {
                if *down {
                    c.poly(&note.key.map(place), 0xffad46);
                    for segment in &note.wires {
                        c.line(&segment.map(place), 0.73 * size, 0xffefa6);
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lid_images_and_projected_notes_agree() {
        let [shut, half, open] = ASSETS.map(|(png, marks)| View::load(png, marks).unwrap());
        assert!(shut.notes.iter().all(|n| n.wires.is_empty()));
        for other in [half, open] {
            assert!(other.notes.iter().any(|n| !n.wires.is_empty()));
            for (a, b) in shut.notes.iter().zip(&other.notes) {
                assert_eq!(a.key, b.key);
                assert!(a.key[0].0 < a.key[1].0);
                assert!(a.key[0].1 > a.key[3].1);
            }
        }
    }
}
