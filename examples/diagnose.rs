//! Repeatable offline measurements. No device, reference recording, or GUI.
#![forbid(unsafe_code)]
use openps::{HIGH, LOW, Piano, Position, RATE, Settings};
use std::f64::consts::TAU;

fn energy(frames: &[[f32; 2]]) -> f64 {
    frames.iter().flatten().map(|&x| f64::from(x).powi(2)).sum()
}

fn db(value: f64) -> f64 {
    10. * value.max(1e-20).log10()
}

// In-place radix-2 FFT for the measurement window only.
const N: usize = 32768;
fn spectrum(samples: &mut [(f64, f64)]) {
    for i in 0..N {
        let j = i.reverse_bits() >> (usize::BITS - N.ilog2());
        if j > i {
            samples.swap(i, j);
        }
    }
    let mut half = 1;
    while half < N {
        for i in 0..half {
            let (s, c) = (TAU * i as f64 / (2 * half) as f64).sin_cos();
            for j in (i..N).step_by(half * 2) {
                let (r, t) = samples[j];
                let (a, b) = samples[j + half];
                let (x, y) = (a * c - b * s, b * c + a * s);
                samples[j] = (r + x, t + y);
                samples[j + half] = (r - x, t - y);
            }
        }
        half *= 2;
    }
}

fn measure(onset: &[[f32; 2]], bins: &mut [(f64, f64)], mut visit: impl FnMut(f64, f64)) {
    for ch in 0..2 {
        bins.fill((0., 0.));
        for (i, x) in onset.iter().enumerate() {
            let hann = 0.5 - 0.5 * (TAU * i as f64 / onset.len() as f64).cos();
            bins[i].0 = f64::from(x[ch]) * hann;
        }
        spectrum(bins);
        for (i, &(re, im)) in bins[..N / 2].iter().enumerate() {
            visit(i as f64 * RATE as f64 / N as f64, re * re + im * im);
        }
    }
}

// Compare the first 90 ms of quiet, medium and loud treble notes. Exclude
// the first 10 ms of travel, and allow for stretch and inharmonicity.
fn treble() {
    let mut piano = Piano::new();
    let mut signal = vec![[0.; 2]; RATE / 10];
    let mut bins = vec![(0., 0.); N];
    for velocity in [40, 70, 114] {
        let mut excess = 0.;
        let mut total = 0.;
        let mut strongest = (f64::NEG_INFINITY, 0);
        for note in 69..=HIGH {
            piano.silence();
            piano.note_on(note, velocity);
            piano.render(&mut signal);
            let f = 440. * ((note - 69) as f64 / 12.).exp2();
            let mut power = 0.;
            let mut fundamental = 0.;
            let mut upper = 0.;
            let mut high = 0.;
            measure(&signal[RATE / 100..], &mut bins, |hz, e| {
                power += e;
                if (hz / f - 1.).abs() < 0.06 {
                    fundamental += e;
                }
                if hz > 1.7 * f {
                    upper += e;
                }
                if hz > 2.6 * f {
                    high += e;
                }
            });
            if note <= 93 {
                excess += db(high / power);
                total += 1.;
            }
            if note >= 84 {
                let ratio = db(upper / fundamental);
                if ratio > strongest.0 {
                    strongest = (ratio, note);
                }
            }
        }
        println!(
            "Velocity {velocity}   MIDI 69–93 mean above 2.6 × pitch {:+.1} dB   C6–C8 strongest overtones relative to fundamental {:+.1} dB at MIDI {}",
            excess / total,
            strongest.0,
            strongest.1
        );
    }
}

// Keep the previous vibration alive for the next strike. Each row includes
// two quiet, two medium and three hard blows, spaced 175 ms apart.
fn repeats() {
    let mut piano = Piano::new();
    let mut signal = vec![[0.; 2]; RATE * 175 / 1000];
    let mut bins = vec![(0., 0.); N];
    println!("Repeated notes, H2/H3/H4 in dB relative to H1, velocities 40 40 75 75 114 114 114");
    for note in [77, 79, 81, 84] {
        piano.silence();
        let pitch = 440. * ((note - 69) as f64 / 12.).exp2();
        print!("MIDI {note}");
        for v in [40, 40, 75, 75, 114, 114, 114] {
            let (held, released) = signal.split_at_mut(RATE * 7 / 60);
            piano.note_on(note, v);
            piano.render(held);
            piano.note_off(note);
            piano.render(released);
            let mut power = [0.; 4];
            measure(&signal[..RATE * 80 / 1000], &mut bins, |hz, energy| {
                for (i, band) in power.iter_mut().enumerate() {
                    let k = (i + 1) as f64;
                    if (hz - pitch * k).abs() < 24. + 0.004 * k * k * pitch {
                        *band += energy;
                    }
                }
            });
            let [_, h2, h3, h4] = power.map(|p| db(p / power[0]));
            print!("   {h2:.0}/{h3:.0}/{h4:.0}");
        }
        println!();
    }
}

fn bass() {
    const EDGES: [usize; 8] = [60, 120, 240, 480, 960, 1920, 3840, 7680];
    let mut piano = Piano::new();
    let mut strike = vec![[0.; 2]; RATE * 46 / 100];
    let mut gap = vec![[0.; 2]; RATE * 4 / 100];
    let mut bins = vec![(0., 0.); N];
    let mut average = [0.; 9];
    for note in LOW..=46 {
        piano.note_on(note, 116);
        piano.render(&mut strike);
        piano.note_off(note);
        piano.render(&mut gap);
        let onset = &strike[..RATE * 44 / 100];
        let mut bands = [0.; 9];
        measure(onset, &mut bins, |hz, energy| {
            let band = EDGES.partition_point(|&f| (f as f64) < hz);
            bands[band] += energy;
        });
        let total = bands.iter().sum::<f64>();
        for (mean, power) in average.iter_mut().zip(bands) {
            *mean += db(power / total) / 26.;
        }
    }
    println!("A0 to B-flat 2, velocity 116, mean dB relative to full spectrum");
    for (edges, level) in EDGES.windows(2).zip(&average[1..]) {
        println!("{:4}–{:4} Hz   {level:5.1}", edges[0], edges[1]);
    }
}

// One score in the startup pickup. Separate the attack's spectral
// balance from the volume of the underlying note after it settles.
fn attacks() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        ..Default::default()
    });
    let mut signal = vec![[0.; 2]; RATE * 18 / 100];
    let mut bins = vec![(0., 0.); N];
    println!("Dry Strings, MIDI 48–78, median first 32 ms band fractions and 80–180 ms body");
    for velocity in [46, 82, 112] {
        let mut results = [Vec::new(), Vec::new(), Vec::new()];
        for note in 48..=78 {
            piano.silence();
            piano.note_on(note, velocity);
            piano.render(&mut signal);
            let (mut total, mut mid, mut high) = (0., 0., 0.);
            measure(&signal[..RATE * 32 / 1000], &mut bins, |hz, power| {
                total += power;
                if (1500.0..3500.0).contains(&hz) {
                    mid += power;
                } else if (3500.0..8000.0).contains(&hz) {
                    high += power;
                }
            });
            results[0].push(db(mid / total));
            results[1].push(db(high / total));
            let body = &signal[RATE * 8 / 100..];
            results[2].push(db(energy(body) / (body.len() * 2) as f64));
        }
        let [mid, high, body] = results.map(|mut v| {
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        });
        println!(
            "  Velocity {velocity:3}   1.5–3.5 kHz {mid:5.1} dB   3.5–8 kHz {high:5.1} dB   body {body:5.1} dBFS"
        );
    }
}

// The played fundamentals are all above 500 Hz, so repeated energy
// below 400 Hz makes an exposed action knock easy to track. Include
// the acoustic flight time in the window, just like a recorded attack.
fn action_balance() {
    let strikes = [
        (72, 61),
        (76, 56),
        (76, 59),
        (76, 66),
        (79, 59),
        (79, 61),
        (79, 66),
        (84, 63),
        (84, 66),
        (88, 64),
    ];
    let mut piano = Piano::new();
    let mut signal = vec![[0.; 2]; RATE * 120 / 1000];
    let mut bins = vec![(0., 0.); N];
    println!(
        "Room 38%, ten isolated treble strikes, median 65–400 Hz share of first 39 ms and 48–120 ms body"
    );
    for position in [Position::Player, Position::Strings, Position::Hall] {
        for (label, lid) in [("closed", 0.), ("open", 1.)] {
            let mut results = [Vec::new(), Vec::new()];
            for (note, velocity) in strikes {
                piano.silence();
                piano.configure(Settings {
                    position,
                    room: 0.38,
                    lid,
                    ..Default::default()
                });
                piano.note_on(note, velocity);
                piano.render(&mut signal);
                let (mut low, mut total) = (0., 0.);
                measure(&signal[..RATE * 39 / 1000], &mut bins, |hz, power| {
                    total += power;
                    if (65.0..400.0).contains(&hz) {
                        low += power;
                    }
                });
                let body = &signal[RATE * 48 / 1000..];
                results[0].push(db(low / total));
                results[1].push(db(energy(body) / (body.len() * 2) as f64));
            }
            let [low, body] = results.map(|mut v| {
                v.sort_by(f64::total_cmp);
                let middle = v.len() / 2;
                0.5 * (v[middle - 1] + v[middle])
            });
            println!("  {position:?} {label}   low band {low:5.1} dB   body {body:5.1} dBFS");
        }
    }
}

fn touch() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        room: 0.,
        ..Default::default()
    });
    let mut signal = vec![[0.; 2]; RATE * 21 / 10];
    println!("Strings, Room 0%, accent gain over the first 125 ms");
    for low in [48, 60, 72, 84, 96] {
        let mut gains = [0.; 2];
        for note in low..low + 12 {
            let levels = [95, 110, 127].map(|velocity| {
                piano.silence();
                piano.note_on(note, velocity);
                let onset = &mut signal[..RATE / 8];
                piano.render(onset);
                db(energy(onset))
            });
            for i in 0..2 {
                gains[i] += (levels[2] - levels[i]) / 12.;
            }
        }
        println!(
            "  MIDI {low}–{}   95 to 127 {:+.1} dB   110 to 127 {:+.1} dB",
            low + 11,
            gains[0],
            gains[1]
        );
    }
    println!("Held at velocity 85, 100 ms windows relative to the first 100 ms");
    for note in [48, 60, 64, 69, 74, 79, 84, 96] {
        piano.silence();
        piano.note_on(note, 85);
        piano.render(&mut signal);
        let window = |i: usize| db(energy(&signal[i * RATE / 10..(i + 1) * RATE / 10]));
        let [half, one, two] = [5, 10, 20].map(|i| window(i) - window(0));
        println!("  MIDI {note}   0.5 s {half:5.1} dB   1 s {one:5.1} dB   2 s {two:5.1} dB");
    }
}

// Cancellation and recovery of the unison can sound like a short sustain.
// Track the largest rise from any previous 100 ms window after 0.5 s.
// This is a comparison between builds, not a target of perfectly flat decay.
fn aftersound() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        ..Settings::default()
    });
    let mut signal = vec![[0.; 2]; RATE * 5];
    let mut rises = Vec::new();
    for note in 60..=96 {
        piano.silence();
        piano.note_on(note, 120);
        piano.render(&mut signal);
        let mut minimum = f64::INFINITY;
        let mut rise = 0_f64;
        for window in signal[RATE / 2..].chunks(RATE / 10) {
            let level = db(energy(window));
            rise = rise.max(level - minimum);
            minimum = minimum.min(level);
        }
        rises.push(rise);
    }
    rises.sort_by(f64::total_cmp);
    println!(
        "Strings, C4–C7 held 5 s at 120, median recovery {:.1} dB, {} of {} keys regained at least 6 dB",
        rises[rises.len() / 2],
        rises.iter().filter(|&&r| r >= 6.).count(),
        rises.len()
    );
}

// Track tonal colour separately from overall decay. A well-sustained
// fundamental can mask an unrealistically short life for the overtones.
// Compare equal 120 ms windows, keeping the same support and pedal state.
fn colour() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        ..Settings::default()
    });
    let mut signal = vec![[0.; 2]; RATE * 112 / 100];
    let mut bins = vec![(0., 0.); N];
    println!("Strings, velocity 85, held notes. Mean dB above 1.6 × pitch relative to total");
    for low in [36, 48, 60, 72, 84, 96] {
        let mut means = [0.; 3];
        let mut worst = (0., low);
        for note in low..low + 12 {
            piano.silence();
            piano.note_on(note, 85);
            piano.render(&mut signal);
            let pitch = 440. * ((f64::from(note) - 69.) / 12.).exp2();
            for (ms, mean) in [10, 400, 1000].into_iter().zip(&mut means) {
                let window = &signal[RATE * ms / 1000..RATE * (ms + 120) / 1000];
                let mut upper = 0.;
                let mut total = 0.;
                measure(window, &mut bins, |hz, e| {
                    total += e;
                    if hz > 1.6 * pitch {
                        upper += e;
                    }
                });
                *mean += db(upper / total) / 12.;
            }
            // A mono speaker sums the two pickups before measuring power.
            let mono = signal
                .iter()
                .map(|[l, r]| f64::from(l + r).powi(2))
                .sum::<f64>();
            let loss = db(mono / (2. * energy(&signal)));
            if loss < worst.0 {
                worst = (loss, note);
            }
        }
        let [attack, mid, late] = means;
        println!(
            "  MIDI {low}–{}   10 ms {attack:5.1}   400 ms {mid:5.1}   1 s {late:5.1}   worst mono loss {:.1} dB at {}",
            low + 11,
            worst.0,
            worst.1
        );
    }
}

fn sweep(position: Position) {
    let mut piano = Piano::new();
    let mut dry = vec![[0.; 2]; RATE / 3];
    let mut wet = dry.clone();
    let mut changes = Vec::new();
    let mut levels = [[0.; 3]; 3];
    for note in LOW..=HIGH {
        for (room, b) in [(0., &mut dry), (0.46, &mut wet)] {
            piano.silence();
            piano.configure(Settings {
                position,
                room,
                ..Default::default()
            });
            piano.note_on(note, 80);
            piano.render(b);
        }
        changes.push(db(energy(&wet) / energy(&dry)));
        let group = match note {
            ..=47 => 0,
            48..=83 => 1,
            _ => 2,
        };
        let rms_db = |b: &[[f32; 2]]| db(energy(b) / (2 * b.len()) as f64);
        levels[group][0] += rms_db(&dry[..RATE * 3 / 100]);
        levels[group][1] += rms_db(&dry[RATE / 5..RATE * 3 / 10]);
        levels[group][2] += 1.;
    }
    let n = changes.len() as f64;
    let mean = changes.iter().sum::<f64>() / n;
    let variance = changes.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
    println!(
        "{position:?}   Room 0% to 46% level change {mean:+.2} dB, standard deviation {:.2} dB",
        variance.sqrt()
    );
    for (range, [hit, ring, count]) in ["21–47", "48–83", "84–108"].iter().zip(levels) {
        println!(
            "  MIDI {range:6}   dry onset {:5.1} dBFS   sustain {:5.1} dBFS",
            hit / count,
            ring / count
        );
    }
}

// Compare the level of a whole voicing as it moves through the bass
// breaks. The three attacks share the moving soundboard and air cavity.
fn bench() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        felt: 1.,
        room: 0.38,
        ..Settings::default()
    });
    let ms = RATE / 1000;
    let mut hit = vec![[0.; 2]; 246 * ms];
    println!("Player, open lid, Room 38%, hardest felt, chords on MIDI roots 22–48 at 77");
    for (name, shape) in [
        ("major", [0, 4, 7]),
        ("minor", [0, 3, 7]),
        ("open fifth", [0, 7, 12]),
    ] {
        let mut spread = [[f64::INFINITY, f64::NEG_INFINITY]; 2];
        for root in 22..=48 {
            piano.silence();
            for interval in shape {
                piano.note_on(root + interval, 77);
            }
            piano.render(&mut hit);
            for ([lo, hi], part) in spread
                .iter_mut()
                .zip([&hit[6 * ms..75 * ms], &hit[106 * ms..]])
            {
                let level = db(energy(part));
                *lo = lo.min(level);
                *hi = hi.max(level);
            }
        }
        let [attack, body] = spread.map(|[lo, hi]| hi - lo);
        println!("  {name:10} range at 6–75 ms {attack:.2} dB, at 106–246 ms {body:.2} dB");
    }

    // Elapsed time from key-down to a sustained 20 dB fall. Short
    // troughs between unison beats should not count as the end of a note.
    println!("Player, held notes at 72, time to 20 dB below the early peak");
    let mut note = vec![[0.; 2]; RATE * 3];
    for key in [84, 88, 91, 96, 100, 103, 108] {
        piano.silence();
        piano.note_on(key, 72);
        piano.render(&mut note);
        let levels: Vec<_> = note.windows(40 * ms).step_by(10 * ms).map(energy).collect();
        let threshold = levels[..15].iter().copied().fold(0_f64, f64::max) * 0.01;
        let fall = levels
            .windows(6)
            .position(|group| group.iter().all(|&e| e < threshold));
        if let Some(i) = fall {
            println!("  MIDI {key:3}   {:.2} s", i as f64 / 100.);
        } else {
            println!("  MIDI {key:3}   no crossing in 3 s");
        }
    }
}

// Reproduce the isolated-key listening check without another instrument
// or an audio device. Ratios avoid rewarding a quieter master volume.
fn single_keys() {
    let mut piano = Piano::new();
    let ms = RATE / 1000;
    let mut signal = vec![[0.; 2]; 1025 * ms];
    let mut bins = vec![(0., 0.); N];
    let settings = Settings {
        position: Position::Player,
        room: 0.,
        lid: 1.,
        felt: 1.,
        ..Settings::default()
    };
    let summarize = |mut values: Vec<f64>| {
        values.sort_by(f64::total_cmp);
        (values[values.len() / 2], values[values.len() - 1])
    };
    println!("Dry Player, hardest felt, MIDI 64–80, 3–7 kHz relative to pitch at 5–41 ms");
    for lid in [1., 0.] {
        piano.silence();
        piano.configure(Settings { lid, ..settings });
        for velocity in [48, 74, 114] {
            let mut ratios = Vec::new();
            for key in 64..=80 {
                piano.silence();
                piano.note_on(key, velocity);
                piano.render(&mut signal[..41 * ms]);
                let pitch = 440. * ((f64::from(key) - 69.) / 12.).exp2();
                let (mut upper, mut root) = (0., 0.);
                measure(&signal[5 * ms..41 * ms], &mut bins, |hz, power| {
                    if (3000.0..7000.0).contains(&hz) {
                        upper += power;
                    }
                    if (hz - pitch).abs() < 125. {
                        root += power;
                    }
                });
                ratios.push(db(upper / root));
            }
            let (typical, highest) = summarize(ratios);
            println!(
                "  Lid {lid}   velocity {velocity:3}   median {typical:5.1} dB   highest {highest:5.1} dB"
            );
        }
    }
    piano.silence();
    piano.configure(settings);
    let mut drops = [Vec::new(), Vec::new()];
    for key in 60..=84 {
        piano.silence();
        piano.note_on(key, 74);
        piano.render(&mut signal);
        let hit = energy(&signal[5 * ms..65 * ms]);
        for (result, start) in drops.iter_mut().zip([365, 965]) {
            result.push(db(energy(&signal[start * ms..(start + 60) * ms]) / hit));
        }
    }
    let [early, late] = drops.map(|group| summarize(group).0);
    println!("  Open lid, MIDI 60–84, velocity 74, median change from 5–65 ms");
    println!("  365–425 ms {early:5.1} dB   965–1025 ms {late:5.1} dB");
}

fn dry_player() -> Piano {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        room: 0.,
        lid: 1.,
        felt: 1.,
        volume: 0.76,
        ..Settings::default()
    });
    piano
}

// One row per isolated blow, with a fixed gain across the whole keyboard.
// Equal MIDI velocities give repeatable input, not equal forces at the keys.
fn balance() {
    let mut piano = dry_player();
    let ms = RATE / 1000;
    let mut signal = vec![[0.; 2]; 425 * ms];
    println!(
        "midi,velocity,dbfs_0_30,dbfs_10_70,dbfs_10_125,dbfs_70_190,dbfs_180_300,dbfs_365_425"
    );
    for velocity in [25, 40, 56, 70, 82, 96, 112, 125, 127] {
        for note in LOW..=HIGH {
            piano.silence();
            piano.note_on(note, velocity);
            piano.render(&mut signal);
            print!("{note},{velocity}");
            for (start, end) in [
                (0, 30),
                (10, 70),
                (10, 125),
                (70, 190),
                (180, 300),
                (365, 425),
            ] {
                let window = &signal[start * ms..end * ms];
                let mean_square = energy(window) / (2 * window.len()) as f64;
                print!(",{:.3}", db(mean_square));
            }
            println!();
        }
    }
}

// Isolate the note ends that can be hidden by a full arrangement.
// Use equal-width windows so that energy ratios are also power ratios.
fn releases() {
    let mut piano = dry_player();
    let median = |mut values: Vec<f64>| {
        values.sort_by(f64::total_cmp);
        let mid = values.len() / 2;
        (values[mid] + values[values.len() - 1 - mid]) * 0.5
    };
    let ms = RATE / 1000;
    let mut signal = vec![[0.; 2]; 1000 * ms];
    println!("Dry Player, open lid, hardest felt, volume 76%, pedals up");
    println!("MIDI 61–88, median change from the final 40 ms before key-up");
    for (velocity, release, held) in [(45, 104, 62), (79, 64, 100), (87, 112, 75)] {
        let mut drops = [Vec::new(), Vec::new(), Vec::new()];
        for key in 61..=88 {
            piano.silence();
            piano.note_on(key, velocity);
            piano.render(&mut signal[..held * ms]);
            let reference = energy(&signal[(held - 40) * ms..held * ms]);
            piano.note_off_with_velocity(key, release);
            piano.render(&mut signal[..490 * ms]);
            for (group, start) in drops.iter_mut().zip([100, 210, 450]) {
                group.push(db(
                    energy(&signal[start * ms..(start + 40) * ms]) / reference
                ));
            }
        }
        let [early, middle, late] = drops.map(median);
        println!(
            "  v{velocity} off {release} held {held} ms   100–140 ms {early:5.1} dB   210–250 ms {middle:5.1} dB   450–490 ms {late:5.1} dB"
        );
    }
    println!("MIDI 89–100, undamped, median change from 10–70 ms after note-on");
    for velocity in [79, 102] {
        let mut drops = [Vec::new(), Vec::new(), Vec::new()];
        for key in 89..=100 {
            piano.silence();
            piano.note_on(key, velocity);
            piano.render(&mut signal);
            let reference = energy(&signal[10 * ms..70 * ms]);
            for (group, start) in drops.iter_mut().zip([170, 365, 900]) {
                group.push(db(
                    energy(&signal[start * ms..(start + 60) * ms]) / reference
                ));
            }
        }
        let [early, middle, late] = drops.map(median);
        println!(
            "  v{velocity}   170–230 ms {early:5.1} dB   365–425 ms {middle:5.1} dB   900–960 ms {late:5.1} dB"
        );
    }
}

fn main() {
    let option = std::env::args().nth(1);
    if option.as_deref() == Some("--balance") {
        return balance();
    }
    releases();
    if option.as_deref() == Some("--releases") {
        return;
    }
    single_keys();
    bench();
    attacks();
    action_balance();
    touch();
    aftersound();
    colour();
    bass();
    treble();
    repeats();
    for position in [Position::Player, Position::Strings, Position::Hall] {
        sweep(position);
    }
}
