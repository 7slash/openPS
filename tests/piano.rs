use openps::{HIGH, LOW, Piano, RATE, Settings};

fn play(p: &mut Piano, frames: usize) -> Vec<[f32; 2]> {
    let mut buf = vec![[0.; 2]; frames];
    p.render(&mut buf);
    assert!(buf.iter().flatten().all(|x| x.is_finite() && x.abs() < 1.));
    buf
}

fn power(signal: &[[f32; 2]]) -> f32 {
    signal.iter().flatten().map(|x| x * x).sum::<f32>() / (signal.len() * 2) as f32
}

fn struck(velocity: u8, settings: Settings) -> Vec<[f32; 2]> {
    let mut p = Piano::new();
    p.configure(settings);
    p.note_on(69, velocity);
    play(&mut p, RATE / 2)
}

#[test]
fn every_key_has_a_finite_audible_response() {
    let mut p = Piano::new();
    p.note_on(20, 80);
    p.note_on(109, 80);
    assert_eq!(power(&play(&mut p, 256)), 0.);
    for key in LOW..=HIGH {
        p.silence();
        p.note_on(key, 84);
        let signal = play(&mut p, RATE / 10);
        assert!(power(&signal[1400..]) > 1.0e-6, "key {key}");
    }
}

#[test]
fn tuning_dynamics_and_stereo() {
    let a = struck(80, Settings::default());
    let soft = struck(30, Settings::default());
    assert!(power(&a) > 8. * power(&soft));
    assert!(a.iter().any(|[l, r]| (l - r).abs() > 0.001));
    let energy = |hz: f32| {
        let step = std::f32::consts::TAU * hz / RATE as f32;
        let (mut re, mut im) = (0., 0.);
        for (i, frame) in a.iter().enumerate() {
            let (s, c) = (step * i as f32).sin_cos();
            re += c * frame[0];
            im += s * frame[0];
        }
        re * re + im * im
    };
    assert!(energy(440.) > 10. * energy(436.));
    assert!(energy(440.) > 10. * energy(444.));
}

#[test]
fn closing_the_lid_reduces_high_frequencies() {
    let open = struck(98, Settings::default());
    let closed = struck(
        98,
        Settings {
            lid: 0.,
            ..Default::default()
        },
    );
    let diff = |s: &[[f32; 2]]| {
        s.windows(2)
            .map(|p| (p[0][0] - p[1][0]).powi(2))
            .sum::<f32>()
    };
    assert!(diff(&closed) < 0.5 * diff(&open));
}

#[test]
fn pedal_releases_dampers_without_reviving_old_notes() {
    let mut p = Piano::new();
    p.configure(Settings {
        room: 0.,
        ..Default::default()
    });
    p.pedal(64, 127);
    p.note_on(48, 127);
    play(&mut p, RATE * 35 / 100);
    p.note_off(48);
    p.pedal(64, 0);
    play(&mut p, RATE * 3);
    p.pedal(64, 127);
    let tail = play(&mut p, RATE / 3);
    assert!(tail.iter().flatten().all(|x| x.abs() < 0.001));
}

#[test]
fn half_pedal_extends_decay_and_sostenuto_only_catches_held_notes() {
    let decay = |sustain: u8, before: bool, after: bool| {
        let mut p = Piano::new();
        p.configure(Settings {
            room: 0.,
            ..Default::default()
        });
        if before {
            p.pedal(66, 127);
        }
        p.note_on(52, 96);
        play(&mut p, 4000);
        if after {
            p.pedal(66, 127);
        }
        p.pedal(64, sustain);
        p.note_on(52, 0);
        play(&mut p, 16000);
        power(&play(&mut p, 4000))
    };
    let dry = decay(0, false, false);
    let half = decay(64, false, false);
    let open = decay(127, false, false);
    assert!(dry < half && half < open);
    assert!(decay(0, false, true) > 100. * dry);
    assert_eq!(decay(0, true, true), dry);
}

#[test]
fn identical_results_across_buffer_boundaries_and_silent_reset() {
    let reference = struck(83, Settings::default());
    let mut p = Piano::new();
    p.note_on(69, 83);
    let mut out = vec![[0.; 2]; reference.len()];
    for chunk in out.chunks_mut(127) {
        p.render(chunk);
    }
    assert_eq!(reference, out);
    p.silence();
    assert_eq!(power(&play(&mut p, RATE / 4)), 0.);
    p.note_on(69, 83);
    assert_eq!(reference, play(&mut p, RATE / 2));
}

#[test]
fn rapid_restrikes_stay_bounded_and_recover() {
    let mut p = Piano::new();
    p.configure(Settings {
        felt: 1.,
        room: 0.,
        ..Default::default()
    });
    for (note, frames) in [(24, 480), (95, 128), (108, 96)] {
        p.silence();
        p.pedal(64, 127);
        for _ in 0..128 {
            p.note_on(note, 127);
            let signal = play(&mut p, frames);
            assert!(power(&signal) < 0.69, "runaway on {note}");
        }
        let out = play(&mut p, RATE / 2);
        assert!(power(&out) > 0.0000001);
        assert!(power(&out[out.len() - 4800..]) < 0.2);
    }
}

#[test]
fn una_corda_and_felt_change_hammer_response() {
    let mut p = Piano::new();
    p.pedal(67, 127);
    p.note_on(69, 80);
    let soft = play(&mut p, RATE / 2);
    let normal = struck(80, Settings::default());
    assert!(power(&soft) < power(&normal));
    let hard = struck(
        80,
        Settings {
            felt: 1.,
            ..Default::default()
        },
    );
    assert_ne!(hard, normal);
}

#[test]
fn treble_attack_leaves_an_audible_sustain() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        room: 0.,
        ..Default::default()
    });
    for note in [84, 91, 96, 100, 104] {
        piano.silence();
        piano.note_on(note, 80);
        let signal = play(&mut piano, RATE * 3 / 10);
        let onset = power(&signal[..RATE * 3 / 100]);
        let sustain = power(&signal[RATE / 5..]);
        assert!(sustain > onset * 0.06, "short treble sustain at {note}");
        assert!(onset < 0.004, "excessive onset at {note}");
    }
}

#[test]
fn quiet_treble_notes_grow_with_velocity() {
    let mut piano = Piano::new();
    for note in (72..=108).step_by(3) {
        let mut last = 0.;
        for velocity in [1, 12, 24, 48, 80, 112, 127] {
            piano.silence();
            piano.note_on(note, velocity);
            let level = power(&play(&mut piano, RATE / 10)[RATE / 40..]);
            assert!(level > last, "note {note}, velocity {velocity}");
            last = level;
        }
    }
}
