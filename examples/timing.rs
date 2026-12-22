//! Compare the cost of rendering a sustained chord with an audio block's
//! duration. Run in release mode. No audio device or MIDI input is needed.
#![forbid(unsafe_code)]
use openps::{HIGH, LOW, Piano, Position, RATE, Settings};
use std::time::Instant;

const BLOCK: usize = 128;
const BLOCKS: usize = RATE / BLOCK;
const KEYS: usize = (HIGH - LOW + 1) as usize;
const BUDGET_MS: f64 = BLOCK as f64 * 1000. / RATE as f64;

fn chord(count: usize, settings: Settings) {
    let mut piano = Piano::new();
    piano.configure(settings);
    let mut signal = [[0.; 2]; BLOCK];
    let mut times = [0.; BLOCKS];
    piano.pedal(64, 127);
    // Allow the pedal to travel for 40 ms before the simultaneous attack.
    for _ in 0..15 {
        piano.render(&mut signal);
    }
    for i in 0..count {
        piano.note_on(LOW + (i * KEYS / count) as u8, 90);
    }
    let mut peak = 0_f32;
    for time in &mut times {
        let started = Instant::now();
        piano.render(&mut signal);
        *time = started.elapsed().as_secs_f64() * 1000.;
        for sample in signal.iter().flatten() {
            assert!(sample.is_finite());
            peak = peak.max(sample.abs());
        }
    }
    let late = times.iter().filter(|&&ms| ms > BUDGET_MS).count();
    let worst = times
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .unwrap()
        .0;
    times.sort_by(f64::total_cmp);
    println!(
        "{count:2} notes  total {:.3} s  median {:.3} ms  p99 {:.3} ms  max {:.3} ms at {:.1} ms  late {late}/{BLOCKS}  peak {peak:.3}",
        times.iter().sum::<f64>() * 0.001,
        times[BLOCKS / 2],
        times[(BLOCKS * 99).div_ceil(100) - 1],
        times[BLOCKS - 1],
        worst as f64 * BUDGET_MS,
    );
}

fn main() {
    println!(
        "Sustain down, velocity 90. {BLOCK} frames at {RATE} Hz allow {BUDGET_MS:.3} ms per block."
    );
    let close = Settings {
        position: Position::Strings,
        ..Settings::default()
    };
    let bench = Settings {
        position: Position::Player,
        room: 0.38,
        felt: 1.,
        ..Settings::default()
    };
    for (description, settings) in [
        ("Strings, Room off, balanced felt", close),
        ("Player, Room 38%, hardest felt", bench),
    ] {
        println!("{description}");
        for count in [8, 20, 40, KEYS] {
            chord(count, settings);
        }
    }
}
