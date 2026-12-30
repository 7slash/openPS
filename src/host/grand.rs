//! The place of the piano in the window, its lid and the keys under the
//! mouse. The live module draws it.
#![forbid(unsafe_code)]
use super::canvas::{Canvas, Point};
use crate::live::scene::Scene;
pub use crate::live::{Angle, Pose};
use crate::live::{Opening, Stage, model};
use openps::{HIGH, Make};
use std::cell::RefCell;
use std::time::{Duration, Instant};

/// Where the lid stands between closed and fully open, in steps. First its
/// front leaf unfolds, then it rises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lid(usize);

const UNFOLD: usize = 14;
const HALF: usize = UNFOLD + 9;
const OPEN: usize = HALF + 9;

impl Lid {
    /// The resting place for a lid setting of 0, 0.5 or 1.
    pub fn at(setting: f32) -> Self {
        Self([0, HALF, OPEN][(setting.clamp(0., 1.) * 2.).round() as usize])
    }

    /// One step towards the setting. False once it has arrived.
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

    fn opening(self) -> Opening {
        // Every part of the way starts and ends slowly.
        let part = |from: usize, to: usize| {
            let t = self.0.saturating_sub(from) as f32 / (to - from) as f32;
            let t = t.min(1.);
            t * t * (3. - 2. * t)
        };
        Opening {
            leaf: 180. * (1. - part(0, UNFOLD)),
            lid: 15. * part(UNFOLD, HALF) + 17. * part(HALF, OPEN),
        }
    }
}

/// Everything that decides about a picture.
type Wanted = (Make, Angle, Lid, Pose, (usize, usize));

#[derive(Default)]
struct Viewer {
    stage: Option<Result<Stage, String>>,
    last: Option<(Wanted, Vec<u32>)>,
    /// Late pictures in a row.
    late: usize,
}

thread_local! {
    static VIEWER: RefCell<Viewer> = RefCell::default();
    // One piano at a time, for the mouse.
    static KEYS_OF: RefCell<Option<((Make, Angle), Keyboard)>> = const { RefCell::new(None) };
}

/// Where the keys appear.
struct Keyboard {
    scene: Scene<'static>,
}

impl Keyboard {
    fn at(&self, spot: (f32, f32)) -> Option<(u8, f64)> {
        const BACK: f32 = 0.1715;
        const FRONT: f32 = 0.025;
        const NOSE: f32 = 0.0835;
        let scene = &self.scene;
        let sharp = |i: usize| super::ui::black(scene.low + i as u8);
        let [x, y] = scene.on_level(spot, 0.740)?;
        let [sx, sy] = scene.on_level(spot, 0.752)?;
        let near = |x: f32, i: usize| (scene.keys[i] - x).abs() < 0.0049;
        // The top of a sharp, or its nose in front of the naturals.
        for i in (0..scene.keys.len()).filter(|&i| sharp(i)) {
            if near(sx, i) && (NOSE..BACK).contains(&sy) || near(x, i) && sy < NOSE && y > NOSE {
                return Some((
                    scene.low + i as u8,
                    f64::from((BACK - sy) / (BACK - NOSE)).min(1.),
                ));
            }
        }
        if !(FRONT..BACK).contains(&y) {
            return None;
        }
        let half = 0.02375 / 2. + 0.0002;
        let i = (0..scene.keys.len()).find(|&i| !sharp(i) && (scene.keys[i] - x).abs() < half)?;
        Some((scene.low + i as u8, f64::from((BACK - y) / (BACK - FRONT))))
    }
}

// A single placement is used for the picture and mouse input.
#[derive(Clone, Copy)]
pub struct Portrait {
    make: Make,
    angle: Angle,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Portrait {
    pub fn new(make: Make, angle: Angle, (cx, cy): Point, size: f64) -> Self {
        let w = size * 650.;
        let h = size * if angle == Angle::Front { 845. } else { 395. };
        Self {
            make,
            angle,
            x: cx - w / 2.,
            y: cy - h / 2.,
            w,
            h,
        }
    }

    /// The key at a point of the window, and how far in front it is hit.
    pub fn key_at(self, x: f64, y: f64) -> Option<(u8, f64)> {
        let spot = ((x - self.x) / self.w, (y - self.y) / self.h);
        KEYS_OF.with_borrow_mut(|known| {
            let which = (self.make, self.angle);
            if known.as_ref().is_none_or(|(k, _)| *k != which) {
                let scene = Scene::outline(model(self.make, self.angle))?;
                *known = Some((which, Keyboard { scene }));
            }
            let (_, keyboard) = known.as_ref()?;
            let hit = keyboard.at((spot.0 as f32, spot.1 as f32))?;
            (hit.0 <= HIGH).then_some(hit)
        })
    }

    pub fn draw(self, c: &Canvas, lid: Lid, pose: &Pose) {
        let frame = [self.x, self.y, self.w, self.h];
        let size = c.device(frame);
        // The action has no lid.
        let lid = if self.angle == Angle::Action {
            Lid(OPEN)
        } else {
            lid
        };
        let same =
            |w: &Wanted| (w.0, w.1, w.2, w.4) == (self.make, self.angle, lid, size) && w.3 == *pose;
        VIEWER.with_borrow_mut(|viewer| {
            if !viewer.last.as_ref().is_some_and(|(wanted, _)| same(wanted)) {
                let stage = match viewer.stage.get_or_insert_with(Stage::new) {
                    Ok(stage) => stage,
                    Err(problem) => {
                        let at = (self.x + self.w / 2., self.y + self.h / 2.);
                        return c.notice(&format!("The piano cannot be drawn. {problem}."), at);
                    }
                };
                let started = Instant::now();
                let picture = stage.draw(self.make, self.angle, lid.opening(), pose, size);
                // Old graphics cards draw fewer samples, so that the keys keep up.
                // The first picture of a piano also loads it.
                let again = viewer
                    .last
                    .as_ref()
                    .is_some_and(|(w, _)| (w.0, w.1, w.4) == (self.make, self.angle, size));
                if again {
                    let late = started.elapsed() > Duration::from_millis(40);
                    viewer.late = if late { viewer.late + 1 } else { 0 };
                    if viewer.late == 4 {
                        stage.set_scale(1);
                    }
                }
                viewer.last = picture
                    .map(|pixels| ((self.make, self.angle, lid, pose.clone(), size), pixels));
            }
            if let Some((_, pixels)) = &viewer.last {
                c.stamp(pixels, size, frame);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openps::KEYS;

    #[test]
    fn every_visible_key_can_be_played_where_it_appears() {
        for make in Make::ALL {
            let frame = Portrait::new(make, Angle::Front, (500., 410.), 1.4);
            let scene = Scene::outline(model(make, Angle::Front)).unwrap();
            assert_eq!((scene.low, scene.keys.len()), (make.low(), make.keys()));
            for (i, &x) in scene.keys.iter().enumerate() {
                let note = make.low() + i as u8;
                let (places, z) = if super::super::ui::black(note) {
                    ([0.09, 0.12, 0.165], 0.752)
                } else {
                    ([0.028, 0.05, 0.08], 0.740)
                };
                let mut last = 2.;
                for y in places {
                    let (u, v) = scene.project([x, y, z]);
                    let at = |u, v| {
                        frame.key_at(
                            frame.x + f64::from(u) * frame.w,
                            frame.y + f64::from(v) * frame.h,
                        )
                    };
                    let (hit, depth) = at(u, v).unwrap_or_else(|| panic!("missed {note}"));
                    assert_eq!(hit, note);
                    assert!((0. ..=1.).contains(&depth) && depth < last);
                    last = depth;
                }
            }
        }
    }

    #[test]
    fn the_lid_passes_every_step_once_in_both_directions() {
        let mut lid = Lid::at(0.);
        assert_eq!(
            lid.opening(),
            Opening {
                leaf: 180.,
                lid: 0.
            }
        );
        let mut last = lid.opening();
        while lid.follow(1.) {
            let now = lid.opening();
            assert!(now.leaf < last.leaf || now.leaf == 0. && now.lid > last.lid);
            // The leaf is flat before the lid rises.
            assert!(now.lid == 0. || now.leaf == 0.);
            last = now;
        }
        assert_eq!(last, Opening { leaf: 0., lid: 32. });
        for _ in 0..5 {
            assert!(lid.follow(0.5));
        }
        while lid.follow(0.5) {}
        assert_eq!(lid.opening(), Opening { leaf: 0., lid: 15. });
        while lid.follow(0.) {}
        assert_eq!(lid, Lid::at(0.));
    }

    #[test]
    fn a_pose_settles_exactly_on_its_target() {
        let mut target = Pose::REST;
        target.keys[4] = 1.;
        target.dampers = [0.43; KEYS];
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
}
