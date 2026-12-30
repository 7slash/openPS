//! How loud an open string answers another note. One key is held, a second
//! one is struck and let go. The same without the second note is subtracted.
use openps::{Make, Piano, RATE};

/// Level of one frequency in dB over a Hann window.
fn level(sound: &[f32], hz: f32) -> f32 {
    let n = sound.len() as f32;
    let (mut a, mut b) = (0_f64, 0_f64);
    for (i, &x) in sound.iter().enumerate() {
        let t = i as f32 / n;
        let w = f64::from(x * (0.5 - 0.5 * (std::f32::consts::TAU * t).cos()));
        let (s, c) = (std::f64::consts::TAU * f64::from(hz) * i as f64 / RATE as f64).sin_cos();
        a += w * c;
        b += w * s;
    }
    20. * (((a * a + b * b).sqrt() * 4. / f64::from(n)) as f32 + 1e-12).log10()
}

fn play(make: Make, held: Option<u8>, struck: Option<u8>, pedal: bool) -> Vec<f32> {
    let mut piano = Piano::of(make, 440.);
    let mut out = vec![[0_f32; 2]; RATE * 7];
    let (first, rest) = out.split_at_mut(RATE * 3);
    if let Some(note) = held {
        piano.note_on(note, 1);
    }
    if pedal {
        piano.pedal(64, 127);
    }
    piano.render(first);
    if let Some(note) = struck {
        piano.note_on(note, 100);
    }
    let (now, after) = rest.split_at_mut(RATE / 2);
    piano.render(now);
    if let Some(note) = struck {
        piano.note_off(note);
    }
    piano.render(after);
    out[RATE * 3..].iter().map(|s| s[0] + s[1]).collect()
}

fn main() {
    for make in Make::ALL
        .into_iter()
        .filter(|m| std::env::args().nth(1).is_none_or(|a| a == m.name()))
    {
        println!("{}", make.name());
        // Held, struck, and the partial they share.
        let cases = [(55, 48, 67), (67, 48, 67), (48, 60, 60)];
        let lines = cases.map(|(held, struck, shared)| {
            std::thread::spawn(move || {
                let mut line = String::new();
                let hz = 440. * ((shared as f32 - 69.) / 12.).exp2();
                let near = |s: &[f32]| {
                    (-6..=6)
                        .map(|c| level(s, hz * (1. + c as f32 * 0.0007)))
                        .fold(-200., f32::max)
                };
                let open = play(make, Some(held), Some(struck), false);
                let alone = play(make, Some(held), None, false);
                let shut = play(make, None, Some(struck), false);
                let answer: Vec<f32> = open.iter().zip(&alone).map(|(a, b)| a - b).collect();
                let peak = open.iter().fold(0_f32, |m, x| m.max(x.abs()));
                let at = |s: &[f32], t: f32| near(&s[(t * RATE as f32) as usize..][..RATE * 2 / 5]);
                line += &format!(
                    "held {held} struck {struck}: peak {:5.1}, struck note's own partial {:6.1} |",
                    20. * peak.log10(),
                    at(&shut, 0.05)
                );
                for t in [0.75, 1.5, 3.] {
                    line += &format!(
                        " {t}s open {:6.1} shut {:6.1}",
                        at(&answer, t),
                        at(&shut, t)
                    );
                }
                line
            })
        });
        for line in lines {
            println!("{}", line.join().unwrap());
        }
    }
}
