use openps::{HIGH, Make, Piano, Position, RATE, Settings};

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
    for key in 21..=HIGH {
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
    // Compare with the mechanical sound of a fresh pedal press. That
    // press now moves the dampers and excites the otherwise silent wires.
    p.silence();
    p.pedal(64, 127);
    let reference = play(&mut p, RATE / 3);
    assert!(power(&reference) > 1e-10);
    assert!(
        tail.iter()
            .flatten()
            .zip(reference.iter().flatten())
            .all(|(x, y)| (x - y).abs() < 0.0001)
    );
}

#[test]
fn short_notes_keep_a_brief_unpedalled_tail_at_the_bench() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        lid: 1.,
        felt: 1.,
        room: 0.,
        ..Default::default()
    });
    let ms = RATE / 1000;
    for note in [60, 61, 62, 64, 67, 69, 72, 74, 79, 84, 88] {
        piano.silence();
        piano.note_on(note, 79);
        let held = play(&mut piano, 100 * ms);
        piano.note_off_with_velocity(note, 64);
        let tail = play(&mut piano, 490 * ms);
        let reference = power(&held[60 * ms..]);
        let early = power(&tail[100 * ms..140 * ms]) / reference;
        let late = power(&tail[450 * ms..]) / reference;
        // Leave some overlap with the next stroke of a run, but keep
        // detached playing distinct from holding the sustain pedal.
        assert!((0.04..0.70).contains(&early), "note {note}: {early}");
        assert!(late < 0.002, "note {note}: {late}");
    }
}

#[test]
fn repedalling_catches_the_remaining_vibration_of_a_short_note() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        felt: 1.,
        lid: 1.,
        room: 0.,
        ..Default::default()
    });
    let ms = RATE / 1000;
    for note in [62, 69, 72, 79] {
        let [early, late, dry] = [55, 270, 520].map(|delay| {
            piano.silence();
            piano.note_on(note, 82);
            play(&mut piano, 85 * ms);
            piano.note_off_with_velocity(note, 70);
            play(&mut piano, delay * ms);
            if delay < 520 {
                piano.pedal(64, 127);
                play(&mut piano, (520 - delay) * ms);
            }
            // Compare the same window well after the pedal mechanism
            // has moved, with no new hammer impact in any take.
            power(&play(&mut piano, 155 * ms))
        });
        assert!(early > 5. * late && late > 2. * dry, "note {note}");
    }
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
    // The latch makes a quiet mechanical sound even with no keys caught.
    assert!((decay(0, true, true) - dry).abs() < dry * 0.01);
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
            // It levels off near 0.73 at C1, even after 600 blows.
            assert!(power(&signal) < 0.75, "runaway on {note}");
        }
        // An impossible 128 full blows leave a very loud open string. It
        // must ring down by itself, without the dampers.
        let out = play(&mut p, 2 * RATE);
        assert!(power(&out) > 0.0000001);
        let tail = power(&out[out.len() - 4800..]);
        assert!(
            tail < 0.1 && tail < 0.5 * power(&out[..4800]),
            "{note} {tail}"
        );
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
fn accents_have_room_at_the_top_of_the_velocity_range() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        room: 0.,
        ..Default::default()
    });
    for note in 60..=83 {
        let [medium, strong, maximum] = [95, 110, 127].map(|velocity| {
            piano.silence();
            piano.note_on(note, velocity);
            power(&play(&mut piano, RATE / 8))
        });
        // Even a fairly hard stroke should leave about 3 dB for an accent.
        assert!(strong > medium && maximum > 2. * strong, "note {note}");
    }
}

#[test]
fn the_three_wire_bass_does_not_jump_out_at_the_bench() {
    // Compare five two-wire bass notes, seven three-wire bass notes,
    // and the first five plain-wire notes. A single key can sit on a
    // soundboard resonance, so compare typical levels across each group.
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        felt: 1.,
        room: 0.38,
        ..Settings::default()
    });
    let ms = RATE / 1000;
    for velocity in [45, 77, 110] {
        let mut levels = Vec::new();
        for key in 29..=45 {
            piano.silence();
            piano.note_on(key, velocity);
            let signal = play(&mut piano, 242 * ms);
            levels.push([power(&signal[5 * ms..63 * ms]), power(&signal[110 * ms..])]);
        }
        for (window, limit) in [(0, 1.), (1, 3.)] {
            let median_db = |group: &[[f32; 2]]| {
                let mut sorted: Vec<_> = group.iter().map(|x| x[window]).collect();
                sorted.sort_by(f32::total_cmp);
                10. * sorted[sorted.len() / 2].log10()
            };
            let side = 0.5 * (median_db(&levels[..5]) + median_db(&levels[12..]));
            let excess = median_db(&levels[5..12]) - side;
            assert!(
                excess.abs() < limit,
                "velocity {velocity}, window {window}, bass step {excess} dB"
            );
        }
    }
}

#[test]
fn bass_sustain_is_continuous_at_wire_count_changes() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        ..Settings::default()
    });
    // Check both sides of the single/double and double/triple breaks,
    // then the transition from wound to plain wire.
    for note in [28, 29, 33, 34, 40, 41] {
        piano.silence();
        piano.note_on(note, 85);
        let signal = play(&mut piano, RATE * 112 / 100);
        let attack = power(&signal[RATE / 100..RATE * 13 / 100]);
        let tail = power(&signal[RATE..]);
        let db = 10. * (tail / attack).log10();
        assert!((-12.0..-2.5).contains(&db), "key {note} changed by {db} dB");
    }
}

#[test]
fn held_notes_keep_ringing_past_the_first_second() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        room: 0.,
        ..Default::default()
    });
    for note in [60, 64, 69, 74, 79, 84] {
        piano.silence();
        piano.note_on(note, 85);
        let signal = play(&mut piano, RATE * 11 / 10);
        let hit = power(&signal[..RATE / 10]);
        // Earlier unison tuning produced a synchronized 30–40 dB dip.
        // A recorded C6 falls by 34 dB in a second, so allow for that.
        let floor = if note < 84 { 0.01 } else { 0.001 };
        for window in signal[RATE / 2..].chunks(RATE / 10) {
            assert!(power(window) > floor * hit, "note {note}");
        }
    }
}

// Sum both channels in a small band, allowing for inharmonicity and
// tuning stretch. The bin spacing is set by the window length.
fn band(window: &[[f32; 2]], center: f32) -> f32 {
    let mut sum = 0.;
    for offset in -3..=5 {
        let hz = center + offset as f32 * RATE as f32 / window.len() as f32;
        let mut bins = [[0.; 2]; 2];
        for (i, frame) in window.iter().enumerate() {
            let phase = std::f32::consts::TAU * i as f32;
            let w = 0.5 - 0.5 * (phase / window.len() as f32).cos();
            let (s, c) = (phase * hz / RATE as f32).sin_cos();
            for (bin, sample) in bins.iter_mut().zip(frame) {
                bin[0] += w * sample * c;
                bin[1] += w * sample * s;
            }
        }
        sum += bins.iter().flatten().map(|x| x * x).sum::<f32>();
    }
    sum
}

#[test]
fn the_rail_does_not_mask_treble_strikes_at_the_bench() {
    let mut piano = Piano::new();
    // A keybed mode near 275 Hz once rivalled the note itself on each
    // strike. These pitches all leave the rail band clear of the strings.
    for lid in [0., 1.] {
        for velocity in [36, 60, 96] {
            for note in [72, 76, 79, 84, 88] {
                piano.silence();
                piano.configure(Settings {
                    position: Position::Player,
                    room: 0.38,
                    lid,
                    ..Default::default()
                });
                piano.note_on(note, velocity);
                let attack = play(&mut piano, RATE * 40 / 1000);
                let pitch = 440. * ((note - 69) as f32 / 12.).exp2();
                // With a 40 ms window these nine bins span 175–375 Hz.
                let ratio = band(&attack, 250.) / band(&attack, pitch);
                // A recorded grand reaches 0.08 with the lid open. The
                // closed lid holds back the string more than the case.
                let limit = if lid == 0. { 0.25 } else { 0.13 };
                assert!(ratio < limit, "key {note} v{velocity} lid {lid}: {ratio}");
            }
        }
    }
}

#[test]
fn isolated_notes_at_the_bench_keep_the_bright_edge_for_accents() {
    let mut piano = Piano::new();
    // Use the voicing the app starts with. Compare the pick-like band with
    // the played pitch so turning the whole instrument down cannot help.
    // The limits allow for the presence shelves in src/voicing.rs.
    for lid in [0., 1.] {
        let [soft, medium, accent] = [48, 74, 114].map(|velocity| {
            let mut ratios = Vec::new();
            for note in 64..=80 {
                piano.silence();
                piano.configure(Settings {
                    position: Position::Player,
                    felt: 0.5,
                    lid,
                    room: 0.,
                    ..Default::default()
                });
                piano.note_on(note, velocity);
                let samples = play(&mut piano, RATE * 41 / 1000);
                let attack = &samples[RATE * 5 / 1000..];
                let hz = 440. * ((note as f32 - 69.) / 12.).exp2();
                // Sixteen groups of nine bins cover 3–7 kHz in 36 ms.
                let upper: f32 = (111..252)
                    .step_by(9)
                    .map(|i| band(attack, i as f32 * RATE as f32 / attack.len() as f32))
                    .sum();
                ratios.push(10. * (upper / band(attack, hz)).log10());
            }
            ratios.sort_by(f32::total_cmp);
            if velocity == 74 {
                assert!(*ratios.last().unwrap() < -12., "lid {lid}: {ratios:?}");
            }
            ratios[ratios.len() / 2]
        });
        assert!(medium < -18., "lid {lid}: {medium} dB");
        assert!(medium > soft + 4., "lid {lid}: {soft} to {medium} dB");
        assert!(accent > medium + 2.5, "lid {lid}: {medium} to {accent} dB");
    }
}

#[test]
fn softening_the_hammer_does_not_add_an_extra_bright_attack() {
    let mut piano = Piano::new();
    let frames = RATE * 32 / 1000;
    for velocity in [82, 112] {
        let mut changes = Vec::new();
        for note in (48..=78).step_by(2) {
            let [soft, normal] = [0., 0.5].map(|felt| {
                piano.silence();
                piano.configure(Settings {
                    position: Position::Strings,
                    felt,
                    room: 0.,
                    ..Default::default()
                });
                piano.note_on(note, velocity);
                let x = play(&mut piano, frames);
                // Each call covers nine adjacent bins. Together they
                // span 3.5–8 kHz at the 32 ms window's resolution.
                let upper: f32 = (115..259)
                    .step_by(9)
                    .map(|i| band(&x, i as f32 * RATE as f32 / frames as f32))
                    .sum();
                upper / power(&x)
            });
            changes.push(soft / normal);
        }
        changes.sort_by(f32::total_cmp);
        // Allow individual partials to move with the contact time.
        // The typical attack should lose at least 3 dB of upper energy.
        assert!(changes[changes.len() / 2] < 0.5, "v{velocity} {changes:?}");
        assert!(changes[changes.len() - 2] < 2., "v{velocity} {changes:?}");
    }
}

#[test]
fn held_notes_at_the_bench_settle_into_a_quieter_ring() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        felt: 1.,
        room: 0.,
        ..Default::default()
    });
    let mut falls = Vec::new();
    for note in 60..=84 {
        piano.silence();
        piano.note_on(note, 74);
        let x = play(&mut piano, RATE * 1025 / 1000);
        let level = |ms: usize| power(&x[ms * RATE / 1000..(ms + 60) * RATE / 1000]);
        let first = level(5);
        falls.push(10. * (level(365) / first).log10());
        // Leave room for unison beats, while guarding every note
        // against losing more than 26 dB in the first second.
        assert!(level(965) > 0.0025 * first, "short ring at {note}");
    }
    falls.sort_by(f32::total_cmp);
    assert!((-9.0..-4.0).contains(&falls[falls.len() / 2]), "{falls:?}");
}

#[test]
fn held_treble_keeps_colour_as_the_fundamental_decays() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        ..Settings::default()
    });
    let mut changes = Vec::new();
    for note in [76, 79, 81, 84, 86, 88, 91] {
        piano.silence();
        piano.note_on(note, 85);
        let signal = play(&mut piano, RATE * 112 / 100);
        let pitch = 440. * ((note - 69) as f32 / 12.).exp2();
        let ratio = |start| {
            let window = &signal[start..start + RATE * 12 / 100];
            band(window, 2. * pitch) / band(window, pitch)
        };
        changes.push(10. * (ratio(RATE) / ratio(RATE / 100)).log10());
    }
    // Individual unisons beat. Check a typical key rather than insisting
    // that every second partial follow the same envelope.
    changes.sort_by(f32::total_cmp);
    assert!((-11.0..0.).contains(&changes[3]), "{changes:?}");
}

#[test]
fn hard_restrikes_bring_out_the_third_partial() {
    let mut piano = Piano::new();
    for note in [79, 84] {
        piano.silence();
        let pitch = 440. * ((note - 69) as f32 / 12.).exp2();
        let mut ratios = Vec::new();
        for velocity in [40, 40, 75, 75, 114, 114, 114] {
            piano.note_on(note, velocity);
            let hit = play(&mut piano, RATE * 7 / 60);
            piano.note_off(note);
            play(&mut piano, RATE * 7 / 120);
            // Integrate a narrow band around each partial using an 80 ms
            // Hann window. The ratio cancels any change in master gain.
            let onset = &hit[..RATE * 80 / 1000];
            ratios.push(band(onset, 3. * pitch) / band(onset, pitch));
        }
        let medium = (ratios[2] + ratios[3]) / 2.;
        let hard = ratios[4..].iter().sum::<f32>() / 3.;
        // One strike can meet the ringing string out of phase.
        assert!(hard > medium * 2., "note {note}: {ratios:?}");
    }
}

#[test]
fn top_octave_reserves_its_full_voice_for_accents_at_the_bench() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        lid: 1.,
        room: 0.,
        felt: 1.,
        volume: 0.76,
        ..Settings::default()
    });
    let mut range = Vec::new();
    for note in 96..=HIGH {
        let [medium, hard] = [70, 127].map(|velocity| {
            piano.silence();
            piano.note_on(note, velocity);
            let signal = play(&mut piano, RATE / 8);
            power(&signal[RATE / 100..])
        });
        range.push(10. * (hard / medium).log10());
    }
    // Check the usable span, independent of a change in master volume.
    // Keep ordinary blows playable as well as leaving room at the top.
    range.sort_by(f32::total_cmp);
    assert!((15.0..19.0).contains(&range[range.len() / 2]), "{range:?}");
}

#[test]
fn each_top_octave_strike_settles_into_a_ring_without_room_or_key_up() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        lid: 1.,
        room: 0.,
        felt: 1.,
        volume: 0.76,
        ..Settings::default()
    });
    let ms = RATE / 1000;
    for note in 96..=HIGH {
        piano.silence();
        piano.note_on(note, 70);
        let sound = play(&mut piano, 300 * ms);
        let strike = power(&sound[10 * ms..70 * ms]);
        let early = power(&sound[70 * ms..190 * ms]) / strike;
        let ring = power(&sound[180 * ms..]) / strike;
        // A single sympathetic resonance used to make E7 swell after
        // the attack even though the median of the octave sounded fine.
        assert!(early < 0.72, "MIDI {note} early power ratio {early}");
        // Recorded notes of this octave reach 0.01 to 0.035.
        assert!(
            (0.015..0.2).contains(&ring),
            "MIDI {note} ring ratio {ring}"
        );
    }
}

#[test]
fn undamped_treble_settles_after_a_hard_strike_at_the_bench() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Player,
        felt: 1.,
        lid: 1.,
        room: 0.,
        ..Default::default()
    });
    let ms = RATE / 1000;
    let mut drops = Vec::new();
    for note in 89..=100 {
        piano.silence();
        piano.note_on(note, 102);
        // Keep the key down. The changing tone must come from the
        // instrument itself, independent of the release mechanism.
        let x = play(&mut piano, 425 * ms);
        let hit = power(&x[10 * ms..70 * ms]);
        drops.push(10. * (power(&x[365 * ms..]) / hit).log10());
    }
    // Allow individual unisons to beat. Avoid both the old sustained
    // whistle and losing the whole undamped register after the attack.
    drops.sort_by(f32::total_cmp);
    let median = (drops[5] + drops[6]) * 0.5;
    assert!((-25.0..-12.0).contains(&median), "{drops:?}");
}

#[test]
fn treble_attack_leaves_an_audible_sustain() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        room: 0.,
        ..Default::default()
    });
    for note in 84..=HIGH {
        piano.silence();
        piano.note_on(note, 80);
        let signal = play(&mut piano, RATE * 3 / 10);
        let onset = power(&signal[..RATE * 3 / 100]);
        let sustain = power(&signal[RATE / 5..]);
        // Recorded notes keep between 0.6% and 7% of the onset here.
        assert!(sustain > onset * 0.012, "short treble sustain at {note}");
        assert!(onset < 0.006, "excessive onset at {note}");
    }
}

#[test]
fn soft_treble_keeps_the_played_octave() {
    let mut piano = Piano::new();
    for note in 84..=HIGH {
        piano.silence();
        piano.note_on(note, 40);
        let signal = play(&mut piano, RATE * 120 / 1000);
        let ring = &signal[RATE * 40 / 1000..];
        // Half a cycle shifts the fundamental by 180 degrees but leaves
        // the octave in phase. Allow for stretch and whole-sample lag.
        let hz = 440. * ((note - 69) as f32 / 12.).exp2();
        let lag = (RATE as f32 / (2. * hz)).round() as usize;
        let a = &ring[..ring.len() - lag];
        let b = &ring[lag..];
        let cross = a
            .iter()
            .flatten()
            .zip(b.iter().flatten())
            .map(|(x, y)| x * y)
            .sum::<f32>()
            / (2 * a.len()) as f32;
        assert!(cross < -0.6 * (power(a) * power(b)).sqrt(), "note {note}");
    }
}

#[test]
fn close_treble_remains_present_on_a_mono_speaker() {
    let mut piano = Piano::new();
    piano.configure(Settings {
        position: Position::Strings,
        ..Settings::default()
    });
    for note in 84..=HIGH {
        piano.silence();
        piano.note_on(note, 85);
        let ring = play(&mut piano, RATE / 4);
        let mono = ring
            .iter()
            .map(|[l, r]| ((l + r) * 0.5).powi(2))
            .sum::<f32>()
            / ring.len() as f32;
        assert!(mono > 0.5 * power(&ring), "mono cancellation on {note}");
    }
}

#[test]
fn close_treble_does_not_drop_out_over_a_short_run() {
    let mut piano = Piano::new();
    // A trough can span several keys without a big adjacent-key step.
    // Also check quiet blows in the transition to the short hammers.
    // Allow about 6 dB in six keys, or 8 dB at minimum felt and pp.
    for (first, velocity, felt, limit) in [
        (72, 75, 0.5, 4.),
        (78, 22, 0.5, 4.),
        (78, 22, 0., 6.31),
        (72, 46, 0., 5.), // the softest felt darkens the treble on purpose
    ] {
        let settings = Settings {
            position: Position::Strings,
            felt,
            ..Settings::default()
        };
        let mut levels = Vec::new();
        for note in first..=96 {
            piano.silence();
            piano.configure(settings);
            piano.note_on(note, velocity);
            let sound = play(&mut piano, RATE * 115 / 1000);
            levels.push(power(&sound[RATE / 100..]));
        }
        for (note, group) in (first..).zip(levels.windows(6)) {
            let low = group.iter().copied().fold(f32::INFINITY, f32::min);
            let high = group.iter().copied().fold(0., f32::max);
            assert!(
                high < limit * low,
                "uneven run from {note}, v{velocity}, felt {felt}: {group:?}"
            );
        }
    }
}

#[test]
fn adjacent_keys_have_consistent_attack_levels() {
    let mut piano = Piano::new();
    let mut previous: Option<f32> = None;
    for note in 21..=HIGH {
        piano.silence();
        piano.note_on(note, 70);
        let signal = play(&mut piano, RATE / 10);
        let level = power(&signal[RATE / 100..]);
        if let Some(last) = previous {
            // A deep notch in the plate response once produced a 10 dB
            // step from D#5 to E5. Keep adjacent keys within about 6 dB.
            assert!((0.25..4.).contains(&(level / last)), "note {note}");
        }
        previous = Some(level);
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

#[test]
fn pickups_change_arrival_time_and_room_balance() {
    let mut arrivals = Vec::new();
    let mut ambience = Vec::new();
    for position in [Position::Strings, Position::Player, Position::Hall] {
        let record = |room| {
            struck(
                83,
                Settings {
                    position,
                    room,
                    ..Default::default()
                },
            )
        };
        let dry = record(0.);
        let mut wet = record(1.);
        arrivals.push(
            dry.iter()
                .position(|[l, r]| l.abs() + r.abs() > 1e-6)
                .unwrap(),
        );
        for (sample, reference) in wet.iter_mut().flatten().zip(dry.iter().flatten()) {
            *sample -= reference;
        }
        ambience.push(power(&wet) / power(&dry));
    }
    assert!(
        arrivals[0] < arrivals[1] && arrivals[1] + RATE / 150 < arrivals[2],
        "{arrivals:?}"
    );
    assert!(
        ambience[0] < ambience[1] && ambience[1] < ambience[2],
        "{ambience:?}"
    );
}

#[test]
fn switching_pickups_preserves_the_held_note_and_room() {
    let mut piano = Piano::new();
    piano.note_on(69, 80);
    let player = play(&mut piano, RATE / 5);
    let hall = Settings {
        position: Position::Hall,
        ..Default::default()
    };
    piano.configure(hall);
    let switched = play(&mut piano, RATE / 5);
    let always_player = struck(80, Settings::default());
    let always_hall = struck(80, hall);
    assert_eq!(player, always_player[..RATE / 5]);
    for channel in 0..2 {
        assert!((switched[0][channel] - always_player[RATE / 5][channel]).abs() < 0.001);
    }
    // The tone shelves remember a little of the earlier position.
    let settled = always_hall[RATE / 5 + RATE / 6..].iter().flatten();
    for (a, b) in switched[RATE / 6..].iter().flatten().zip(settled) {
        assert!((a - b).abs() < 4e-6, "{a} {b}");
    }
    piano.silence();
    piano.note_on(69, 80);
    assert_eq!(play(&mut piano, RATE / 5), always_hall[..RATE / 5]);
}

#[test]
fn pedal_travel_excites_the_idle_case_and_slow_lifts_are_quieter() {
    let mut p = Piano::new();
    for cc in [64, 66, 67] {
        p.silence();
        p.pedal(cc, 127);
        let down = power(&play(&mut p, RATE / 8));
        p.pedal(cc, 0);
        let up = power(&play(&mut p, RATE / 8));
        assert!((1e-10..1e-5).contains(&down), "down {cc} {down}");
        assert!((1e-10..1e-5).contains(&up), "up {cc} {up}");
        p.silence();
        assert_eq!(power(&play(&mut p, 1024)), 0.);
    }
    p.pedal(64, 127);
    let fast = play(&mut p, RATE / 2);
    p.silence();
    let mut slow = vec![[0.; 2]; RATE / 2];
    for (i, chunk) in slow.chunks_mut(150).enumerate() {
        p.pedal(64, (i + 1).min(127) as u8);
        p.render(chunk);
    }
    assert!(power(&fast) > 8. * power(&slow));
}

#[test]
fn repeated_controller_values_do_not_retrigger_mechanics() {
    let mut p = Piano::new();
    let mut q = Piano::new();
    p.pedal(64, 127);
    for _ in 0..80 {
        q.pedal(64, 127);
        assert_eq!(play(&mut p, 256), play(&mut q, 256));
    }
}

#[test]
fn half_pedal_and_lid_sweeps_let_a_dense_chord_decay() {
    let mut p = Piano::new();
    p.pedal(64, 127);
    for n in [28, 40, 47, 52, 56, 59, 64, 68, 71, 76, 83, 88] {
        p.note_on(n, 106);
    }
    let attack = power(&play(&mut p, RATE / 8));
    assert!((0.001..0.5).contains(&attack));
    p.pedal(123, 0);
    for i in 0..24 {
        p.configure(Settings {
            lid: (i % 3) as f32 / 2.,
            position: Position::Strings,
            ..Default::default()
        });
        p.pedal(64, 78 - i);
        let block = play(&mut p, RATE / 24);
        assert!((1e-12..0.45).contains(&power(&block)));
    }
    p.pedal(64, 0);
    let tail = play(&mut p, RATE * 2);
    assert!(power(&tail[RATE * 3 / 2..]) < attack * 1e-5);
}

#[test]
fn a_held_g5_no_longer_drops_out_and_surges_back() {
    let mut p = Piano::new();
    p.configure(Settings {
        position: Position::Strings,
        ..Default::default()
    });
    p.note_on(79, 120);
    let note = play(&mut p, RATE * 5);
    let window = |t: usize| power(&note[t * RATE..t * RATE + RATE / 5]);
    // In 0.7 the sound at 4 seconds was 8.7 dB louder than at 2 s.
    // Keep room for beats while retaining a distinct, audible tail.
    assert!(window(2) > window(0) * 0.0005);
    assert!(window(4) > window(0) * 1e-6);
    assert!(window(4) < 2. * window(2));
}

#[test]
fn bass_accents_change_colour_as_well_as_level() {
    // The first difference weights short wavelengths. Divide by the
    // signal energy before comparing a light touch with a hard blow.
    let mut p = Piano::new();
    let mut ratios = Vec::new();
    for key in [28, 33, 35, 36, 38, 40, 41, 45] {
        let [light, hard] = [55, 116].map(|v| {
            p.silence();
            p.note_on(key, v);
            let frames = play(&mut p, RATE * 235 / 1000);
            let ring = &frames[RATE / 100..];
            let high = ring
                .windows(2)
                .map(|w| (w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2))
                .sum::<f32>();
            high / power(ring)
        });
        ratios.push(hard / light);
    }
    ratios.sort_by(f32::total_cmp);
    assert!(ratios[3] > 2.3, "{ratios:?}");
}

#[test]
fn walking_around_a_ringing_piano_neither_clicks_nor_bends_the_pitch() {
    let play = |walk: bool| {
        let mut piano = Piano::new();
        let mut settings = Settings {
            position: Position::Free,
            spot: [-1.5, -1.5],
            room: 0.22,
            ..Settings::default()
        };
        piano.configure(settings);
        piano.note_on(57, 90);
        let mut sound = play(&mut piano, RATE / 2);
        for i in 0..200 {
            if walk {
                // Two seconds of a hand on the head, around the keyboard.
                let t = i as f32 / 200.;
                settings.spot = [-1.5 + 3. * t, -1.5 - (t * 3.1).sin()];
            }
            piano.configure(settings);
            sound.extend(play(&mut piano, RATE / 100));
        }
        sound
    };
    let (still, moving) = (play(false), play(true));
    let jump = |s: &[[f32; 2]]| {
        s[RATE / 2..]
            .windows(3)
            .flat_map(|w| [0, 1].map(|c| (w[2][c] - 2. * w[1][c] + w[0][c]).abs()))
            .fold(0., f32::max)
    };
    assert!(jump(&moving) < 2.5 * jump(&still));
    // A pitch bend would spread the fundamental to a third of a semitone.
    let level = |s: &[[f32; 2]], hz: f32| {
        let s = &s[RATE / 2..];
        let (mut re, mut im) = (0., 0.);
        for (i, [l, r]) in s.iter().enumerate() {
            let t = i as f32 / s.len() as f32;
            let fade = 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
            let turn = std::f32::consts::TAU * (hz * i as f32 / RATE as f32).fract();
            re += fade * (l + r) * turn.cos();
            im += fade * (l + r) * turn.sin();
        }
        10. * (re * re + im * im).log10()
    };
    let bent = 220. * (1_f32 / 36.).exp2();
    assert!(level(&moving, 220.) - level(&moving, bent) > 20.);
}

#[test]
fn every_piano_plays_all_of_its_keys_and_settles() {
    for make in Make::ALL {
        let mut piano = Piano::of(make, 440.);
        assert_eq!(piano.motion().count(), make.keys());
        for note in make.low()..=HIGH {
            piano.silence();
            piano.note_on(note, 100);
            let mut out = vec![[0.; 2]; RATE / 5];
            piano.render(&mut out);
            let peak = out.iter().flatten().fold(0_f32, |a, x| a.max(x.abs()));
            assert!(
                (0.02..0.95).contains(&peak),
                "{make:?}, note {note}: {peak}"
            );
        }
        // The keys below the lowest one do nothing.
        piano.silence();
        piano.note_on(make.low() - 1, 100);
        let mut out = vec![[1.; 2]; 64];
        piano.render(&mut out);
        assert!(out.iter().flatten().all(|&x| x == 0.));
    }
}

#[test]
fn all_pianos_are_in_tune_and_equally_loud() {
    let level = |make| {
        let mut sum = 0.;
        for note in [28, 36, 43, 50, 57, 64, 71, 78, 85] {
            let mut piano = Piano::of(make, 440.);
            piano.note_on(note, 80);
            let mut out = vec![[0.; 2]; RATE / 2];
            piano.render(&mut out);
            sum += out.iter().flatten().map(|x| x * x).sum::<f32>();
        }
        10. * sum.log10()
    };
    let reference = level(Make::Yamaha);
    for make in Make::ALL {
        let difference = level(make) - reference;
        assert!(difference.abs() < 2., "{make:?}: {difference} dB");
        let mut piano = Piano::of(make, 440.);
        piano.note_on(69, 80);
        let mut out = vec![[0.; 2]; 2 * RATE];
        piano.render(&mut out);
        let power = |hertz: f32| {
            let (mut re, mut im) = (0., 0.);
            for (i, x) in out[RATE / 2..].iter().enumerate() {
                let phase = std::f64::consts::TAU * f64::from(hertz) * i as f64 / RATE as f64;
                re += f64::from(x[0]) * phase.cos();
                im += f64::from(x[0]) * phase.sin();
            }
            re.hypot(im)
        };
        let best = (-20..=20)
            .map(|k| 440. + k as f32 / 10.)
            .max_by(|&a, &b| power(a).total_cmp(&power(b)))
            .unwrap();
        assert!((best - 440.).abs() < 1.2, "{make:?}: {best} Hz");
    }
}

#[test]
fn changing_the_piano_neither_clicks_nor_leaves_the_old_sound() {
    let mut piano = Piano::of(Make::Steinway, 440.);
    piano.pedal(64, 127);
    for note in [40, 52, 64, 71] {
        piano.note_on(note, 100);
    }
    let mut before = vec![[0.; 2]; RATE / 2];
    piano.render(&mut before);
    let step = |frames: &[[f32; 2]]| {
        frames
            .windows(2)
            .flat_map(|w| [w[1][0] - w[0][0], w[1][1] - w[0][1]])
            .fold(0_f32, |a, x| a.max(x.abs()))
    };
    let usual = step(&before[RATE / 4..]);
    let mut next = Piano::of(Make::Boesendorfer, 440.);
    piano.replace(&mut next);
    assert_eq!(piano.make(), Make::Boesendorfer);
    assert_eq!(next.make(), Make::Steinway);
    let mut after = vec![[0.; 2]; RATE / 4];
    piano.render(&mut after);
    let mut seam = vec![*before.last().unwrap()];
    seam.extend_from_slice(&after);
    assert!(step(&seam) < 1.2 * usual, "{} {usual}", step(&seam));
    let rest = after[RATE / 10..].iter().flatten().map(|x| x.abs());
    assert!(rest.fold(0., f32::max) < 1e-3);
    // The pedal is still down: a short note keeps ringing.
    piano.note_on(16, 100);
    piano.render(&mut after);
    piano.note_off(16);
    let mut tail = vec![[0.; 2]; RATE];
    piano.render(&mut tail);
    assert!(tail[RATE / 2..].iter().flatten().any(|x| x.abs() > 0.02));
}

#[test]
fn a_held_key_rings_on_after_a_related_lower_note() {
    // Remove both notes on their own, leaving what one adds to the other.
    let resonance = |make: Make, low: u8, held: u8| {
        let take = |held: Option<u8>, low: Option<u8>| {
            let mut p = Piano::of(make, 440.);
            if let Some(key) = held {
                p.note_on(key, 1);
            }
            play(&mut p, RATE / 2);
            if let Some(key) = low {
                p.note_on(key, 90);
            }
            let sounding = power(&play(&mut p, RATE / 2));
            if let Some(key) = low {
                p.note_off(key);
            }
            play(&mut p, RATE * 3 / 10);
            (play(&mut p, RATE * 7 / 10), sounding)
        };
        let (both, _) = take(Some(held), Some(low));
        let (above, _) = take(Some(held), None);
        let (below, sounding) = take(None, Some(low));
        let rest: Vec<_> = (both.iter().zip(&above).zip(&below))
            .map(|((x, a), b)| [x[0] - a[0] - b[0], x[1] - a[1] - b[1]])
            .collect();
        10. * (power(&rest) / sounding).log10()
    };
    for make in Make::ALL {
        let [fifth, octave, stranger] =
            [(36, 55), (48, 60), (48, 61)].map(|(low, held)| resonance(make, low, held));
        assert!(fifth > -34., "{}: fifth {fifth}", make.name());
        assert!(octave > -36., "{}: octave {octave}", make.name());
        assert!(
            stranger < octave - 20.,
            "{}: {stranger} against {octave}",
            make.name()
        );
    }
}
