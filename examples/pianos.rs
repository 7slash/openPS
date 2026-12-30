//! Loudness, tail and peak of single notes on each piano.
use openps::{Make, Piano, Position, RATE, Settings};

#[cfg(target_arch = "x86_64")]
#[path = "../src/fpu.rs"]
mod fpu;

fn main() {
    println!("dB of the first 0.4 s, and after 3 s, at velocity 45 and 100");
    let table = |make: Make| {
        #[cfg(target_arch = "x86_64")]
        fpu::flush_subnormals();
        let mut out = format!("{}\n", make.name());
        for note in [
            12, 16, 20, 21, 28, 34, 40, 47, 54, 60, 67, 74, 81, 88, 96, 104, 108,
        ] {
            if note < make.low() {
                continue;
            }
            out += &format!("{note:4}");
            for velocity in [45, 100] {
                let mut piano = Piano::of(make, 440.);
                piano.configure(Settings {
                    position: Position::Player,
                    ..Settings::default()
                });
                piano.note_on(note, velocity);
                let mut buffer = vec![[0.; 2]; RATE * 7 / 2];
                piano.render(&mut buffer);
                let level = |part: &[[f32; 2]]| {
                    let sum: f32 = part.iter().flatten().map(|x| x * x).sum();
                    10. * (sum / part.len() as f32 / 2. + 1e-12).log10()
                };
                let peak = buffer.iter().flatten().fold(0_f32, |a, x| a.max(x.abs()));
                out += &format!(
                    "{:8.1}{:8.1}{peak:7.3}",
                    level(&buffer[..RATE * 2 / 5]),
                    level(&buffer[3 * RATE..])
                );
            }
            out.push('\n');
        }
        out
    };
    std::thread::scope(|scope| {
        for thread in Make::ALL.map(|make| scope.spawn(move || table(make))) {
            println!("{}", thread.join().unwrap());
        }
    });
}
