//! Original performances for comparing successive model changes offline.
mod concert;

use openps::{Make, Piano, Position, RATE, Settings};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

// Keep the dry, close reference renders independent of the live preset.
fn close_settings() -> Settings {
    Settings {
        position: Position::Strings,
        ..Settings::default()
    }
}

fn wave(path: &Path, frames: usize) -> io::Result<BufWriter<File>> {
    let mut file = BufWriter::new(File::create(path)?);
    crate::wave::header(&mut file, frames, 16)?;
    Ok(file)
}

fn write_frames(file: &mut impl Write, frames: &[[f32; 2]]) -> io::Result<()> {
    for sample in frames.iter().flatten() {
        file.write_all(&((sample * 32767.).round() as i16).to_le_bytes())?;
    }
    Ok(())
}

pub fn demo(path: &Path, make: Make) -> io::Result<()> {
    const BEAT: usize = RATE * 3 / 8;
    let mut file = wave(path, BEAT * 40)?;
    let mut piano = Piano::of(make, 440.);
    piano.configure(close_settings());
    let mut buf = vec![[0.; 2]; BEAT];
    let sequence: [&[(u8, u8)]; 32] = [
        &[(38, 78), (57, 64)],
        &[(64, 72)],
        &[(65, 80)],
        &[(69, 83)],
        &[(76, 88)],
        &[(74, 79)],
        &[(57, 62), (65, 68), (72, 75)],
        &[(69, 65)],
        &[(34, 84), (53, 63), (62, 69)],
        &[(60, 59)],
        &[(65, 73), (69, 82)],
        &[(72, 69)],
        &[(77, 93)],
        &[(76, 74)],
        &[(69, 63), (74, 82)],
        &[],
        &[(41, 81), (57, 75), (64, 80)],
        &[(60, 64)],
        &[(67, 71)],
        &[(69, 82)],
        &[(72, 84), (76, 92)],
        &[(79, 88)],
        &[(69, 77), (77, 84)],
        &[(76, 70)],
        &[(36, 70), (55, 54), (64, 66), (74, 77)],
        &[(60, 51)],
        &[(67, 72)],
        &[(64, 60)],
        &[(38, 66), (50, 48), (57, 57), (65, 58), (69, 62), (76, 54)],
        &[],
        &[],
        &[],
    ];
    for beat in 0..40 {
        if [0, 8, 16, 24, 28, 34].contains(&beat) {
            piano.pedal(64, 0);
        }
        if let Some(notes) = sequence.get(beat) {
            for &(note, vel) in *notes {
                piano.note_on(note, vel);
            }
        }
        piano.render(&mut buf[..BEAT / 8]);
        if beat < 32 {
            piano.pedal(64, 127);
        }
        piano.render(&mut buf[BEAT / 8..]);
        if let Some(notes) = sequence.get(beat) {
            for &(note, _) in *notes {
                piano.note_off(note);
            }
        }
        write_frames(&mut file, &buf)?;
    }
    file.flush()
}

#[derive(Clone, Copy)]
enum Event {
    Key(u8, u8),
    Release(u8, u8),
    Pedal(u8, u8),
}

// A fixed score in milliseconds. Include unpedalled repeats, a run over
// held bass, spread chords with pedal changes and an exposed final decay.
fn score() -> Vec<(usize, Event)> {
    let mut events = Vec::new();
    let mut note = |ms, key, velocity, length: usize| {
        events.push((ms, Event::Key(key, velocity)));
        events.push((ms + length, Event::Release(key, 64)));
    };
    let opening = [
        (77, 45),
        (77, 69),
        (77, 98),
        (79, 83),
        (81, 75),
        (84, 95),
        (91, 88),
        (96, 104),
    ];
    for (i, (key, v)) in opening.into_iter().enumerate() {
        note(60 + i * 295, key, v, if i == 7 { 710 } else { 161 });
    }
    let run = [
        (33, 72),
        (52, 58),
        (60, 65),
        (64, 71),
        (71, 69),
        (76, 83),
        (79, 85),
        (83, 76),
        (84, 93),
        (88, 91),
        (86, 68),
        (83, 72),
        (79, 64),
        (76, 59),
        (71, 60),
        (67, 52),
    ];
    for (i, (key, v)) in run.into_iter().enumerate() {
        let rubato = [0, 8, 15, 7, 4, 9, 1, 4][i % 8];
        note(3175 + i * 172 + rubato, key, v, 230);
    }
    let chords = [
        (6190, [29, 48, 57, 64, 67, 72]),
        (7740, [36, 48, 55, 62, 64, 71]),
        (9360, [31, 50, 59, 62, 67, 69]),
        (11240, [33, 52, 60, 64, 71, 76]),
    ];
    for (ms, chord) in chords {
        for (i, key) in chord.into_iter().enumerate() {
            note(
                ms + [0, 24, 47, 77, 100, 117][i],
                key,
                [67, 51, 55, 52, 58, 76][i],
                850,
            );
        }
    }
    let descent = [
        (79, 94),
        (76, 85),
        (72, 78),
        (71, 69),
        (69, 67),
        (67, 64),
        (64, 55),
        (60, 49),
    ];
    for (i, (key, v)) in descent.into_iter().enumerate() {
        note(13150 + i * 219, key, v, 187);
    }
    for (i, key) in [33, 52, 59, 60, 64, 69].into_iter().enumerate() {
        note(15100 + i * 53, key, [52, 44, 39, 46, 49, 58][i], 1040);
    }
    for (down, up) in [
        (3140, 6140),
        (6270, 7760),
        (7810, 9370),
        (9420, 11250),
        (11310, 13000),
        (15210, 18100),
    ] {
        events.push((down, Event::Pedal(64, 127)));
        events.push((up, Event::Pedal(64, 0)));
    }
    events.sort_by_key(|e| e.0);
    events
}

// Leave a gap after each damper returns. Keep touch constant across
// registers, then repeat two pitches across the dynamic range.
fn isolated_keys() -> Vec<(usize, Event)> {
    let scale = [60, 64, 67, 69, 72, 76, 79, 84].map(|key| (key, 74));
    let touch = [69, 76]
        .into_iter()
        .flat_map(|key| [48, 74, 114].map(|v| (key, v)));
    let mut events = Vec::new();
    for (i, (key, velocity)) in scale.into_iter().chain(touch).enumerate() {
        let start = 180 + i * 1600;
        events.push((start, Event::Key(key, velocity)));
        events.push((start + 1050, Event::Release(key, 55)));
    }
    events
}

pub fn singles(path: &Path, make: Make, room: u8, lid: u8) -> io::Result<()> {
    perform(
        (path, make),
        isolated_keys(),
        24,
        Settings {
            position: Position::Player,
            felt: 1.,
            ..Settings::default()
        },
        room,
        lid,
    )
}

pub fn study(path: &Path, make: Make, room: u8, lid: u8) -> io::Result<()> {
    perform((path, make), score(), 19, close_settings(), room, lid)
}

pub fn concert(path: &Path, make: Make, room: u8, lid: u8) -> io::Result<()> {
    perform(
        (path, make),
        concert::score(),
        concert::SECONDS,
        Settings {
            position: Position::Player,
            volume: 0.92,
            ..Settings::default()
        },
        room,
        lid,
    )
}

fn perform(
    (path, make): (&Path, Make),
    events: Vec<(usize, Event)>,
    seconds: usize,
    settings: Settings,
    room: u8,
    lid: u8,
) -> io::Result<()> {
    let mut piano = Piano::of(make, 440.);
    piano.configure(Settings {
        room: f32::from(room) / 100.,
        lid: f32::from(lid) / 100.,
        ..settings
    });
    let mut frames = vec![[0.; 2]; seconds * RATE];
    let mut cursor = 0;
    for (ms, event) in events {
        let end = ms * RATE / 1000;
        piano.render(&mut frames[cursor..end]);
        match event {
            Event::Key(key, velocity) => piano.note_on(key, velocity),
            Event::Release(key, speed) => piano.note_off_with_velocity(key, speed),
            Event::Pedal(cc, value) => piano.pedal(cc, value),
        }
        cursor = end;
    }
    piano.render(&mut frames[cursor..]);
    let mut file = wave(path, frames.len())?;
    write_frames(&mut file, &frames)?;
    file.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_performance(events: Vec<(usize, Event)>, last_ms: usize) {
        let mut held = [false; 128];
        let mut pedals = [0; 128];
        let mut previous = 0;
        for (time, event) in events {
            assert!(time >= previous && time <= last_ms);
            previous = time;
            match event {
                Event::Key(key, v) | Event::Release(key, v) => {
                    assert!((openps::LOW..=openps::HIGH).contains(&key));
                    assert!((1..=127).contains(&v));
                    let down = &mut held[key as usize];
                    let press = matches!(event, Event::Key(..));
                    assert_ne!(*down, press, "MIDI {key} at {time} ms");
                    *down = press;
                }
                Event::Pedal(cc, value) => {
                    assert!(matches!(cc, 64 | 66 | 67) && value <= 127);
                    let current = &mut pedals[cc as usize];
                    assert_ne!(*current, value, "pedal {cc} at {time} ms");
                    *current = value;
                }
            }
        }
        assert!(!held.into_iter().any(|down| down));
        assert_eq!(pedals, [0; 128]);
    }

    #[test]
    fn isolated_keys_have_no_pedal_or_overlapping_strikes() {
        let events = isolated_keys();
        assert_eq!(events.len(), 28);
        let mut last = 0;
        for pair in events.as_chunks::<2>().0 {
            let [
                (start, Event::Key(key, _)),
                (end, Event::Release(released, _)),
            ] = pair
            else {
                panic!("expected one press and release");
            };
            assert_eq!(key, released);
            assert!(*start > last && end > start);
            last = *end;
        }
        check_performance(events, 23_000);
    }

    #[test]
    fn study_releases_every_key_and_leaves_time_for_the_tail() {
        check_performance(score(), 18100);
    }

    #[test]
    fn concert_releases_each_key_and_pedal_before_the_tail() {
        check_performance(concert::score(), concert::SECONDS * 1000 - 900);
    }
}
