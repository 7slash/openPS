//! Draw the pianos without a window, to look at them and to time them:
//!     cargo run --release --example stage -- yamaha front 32 1000 out.ppm
#[path = "../src/live/mod.rs"]
#[allow(dead_code)]
mod live;
use live::{Angle, Opening, Pose, Stage};
use openps::Make;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let make = Make::named(&args[0]).expect("a piano");
    let angle = match args[1].as_str() {
        "side" => Angle::Side,
        "front" => Angle::Front,
        _ => Angle::Action,
    };
    let lid: f32 = args[2].parse().unwrap();
    // A negative angle folds the front leaf over the shut lid.
    let opening = Opening {
        leaf: (-lid).max(0.),
        lid: lid.max(0.),
    };
    let width: usize = args[3].parse().unwrap();
    let height = width * if angle == Angle::Front { 845 } else { 395 } / 650;
    let mut pose = Pose::REST;
    for note in args[5..].iter().map(|n| n.parse::<usize>().unwrap() - 12) {
        pose.held[note] = true;
        pose.keys[note] = 1.;
        pose.dampers[note] = 1.;
        pose.hammers[note] = 1.;
    }
    let mut stage = Stage::new().expect("OpenGL");
    println!("{}", stage.renderer());
    let mut pixels = Vec::new();
    for _ in 0..3 {
        let start = std::time::Instant::now();
        pixels = stage
            .draw(make, angle, opening, &pose, (width, height))
            .expect("a picture");
        println!("{:.1} ms", start.elapsed().as_secs_f64() * 1e3);
    }
    let mut out = format!("P6 {width} {height} 255\n").into_bytes();
    for p in pixels {
        let clear = 255 - (p >> 24);
        for (s, back) in [(16, 0x19), (8, 0x1b), (0, 0x1c)] {
            out.push((((p >> s) & 255) + back * clear / 255).min(255) as u8);
        }
    }
    std::fs::write(&args[4], out).unwrap();
}
