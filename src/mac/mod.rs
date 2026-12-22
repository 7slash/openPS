//! macOS is the first host. The library has no platform or UI imports.
mod audio;
mod canvas;
mod grand;
mod midi;
mod player;
mod recording;
mod ui;
mod window;

use crate::input;
use openps::{Piano, Position, Settings};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

static CONTROLS: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU32 = AtomicU32::new(0);

fn play_settings() -> Settings {
    Settings {
        position: Position::Player,
        felt: 1.,
        ..Settings::default()
    }
}

// A single snapshot per audio buffer. Each normalized value fits in
// 14 bits (0..=10_000), leaving space for the pickup selector.
fn pack(s: Settings) -> u64 {
    let mut packed = match s.position {
        Position::Player => 0,
        Position::Strings => 1,
        Position::Hall => 2,
    };
    for f in [s.lid, s.felt, s.room, s.volume] {
        packed = (packed << 14) | (f * 10_000.).round() as u64;
    }
    packed
}

fn unpack(packed: u64) -> Settings {
    let [lid, felt, room, volume] =
        [42, 28, 14, 0].map(|shift| ((packed >> shift) & 0x3fff_u64) as f32 / 10_000.);
    Settings {
        position: match packed >> 56 {
            1 => Position::Strings,
            2 => Position::Hall,
            _ => Position::Player,
        },
        lid,
        felt,
        room,
        volume,
    }
}

fn set(s: Settings) {
    CONTROLS.store(pack(s), Relaxed);
}

fn render(
    piano: &mut Piano,
    player: &mut player::Player,
    tap: &mut recording::Tap,
    buffer: &mut [[f32; 2]],
) {
    piano.configure(unpack(CONTROLS.load(Relaxed)));
    let (now, frames_per_tick) = audio::host_clock();
    player.begin(piano);
    input::render(piano, buffer, now, frames_per_tick, |p, out| {
        player.render(p, out)
    });
    tap.capture(buffer);
    let peak = buffer
        .iter()
        .fold(0_f32, |a, [l, r]| a.max(l.abs()).max(r.abs()));
    PEAK.fetch_max(peak.to_bits(), Relaxed);
}

pub fn run(preview: bool) -> Result<(), String> {
    let folder = std::env::home_dir().map(|home| home.join("Music/openPS"));
    let (recorder, mut tap) = recording::Recorder::new(folder);
    let (transport, mut player) = player::pair();
    let mut ui = ui::Ui::new(recorder, transport);
    set(ui.settings);
    if preview {
        return window::run(move |e| ui.handle(e), true);
    }
    ui.load_curve();
    let mut piano = Piano::new();
    let _audio = audio::start(move |out| render(&mut piano, &mut player, &mut tap, out))?;
    let mut midi = midi::start().map_err(|e| eprintln!("{e}")).ok();
    ui.devices = midi.as_mut().map(midi::Midi::refresh);
    let mut ticks = 0;
    window::run(
        move |event| {
            if matches!(event, window::Event::Tick) {
                ticks += 1;
                if ticks == 30 {
                    ticks = 0;
                    let now = midi.as_mut().map(midi::Midi::refresh);
                    if now != ui.devices {
                        ui.devices = now;
                        window::redraw();
                    }
                }
            }
            ui.handle(event);
        },
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_snapshot_retains_pickup_and_all_four_values() {
        for position in [Position::Player, Position::Strings, Position::Hall] {
            let s = Settings {
                position,
                lid: 1.,
                felt: 0.5,
                room: 0.8342,
                volume: 0.9261,
            };
            let r = unpack(pack(s));
            assert_eq!(position, r.position);
            assert_eq!(
                [s.lid, s.felt, s.room, s.volume],
                [r.lid, r.felt, r.room, r.volume]
            );
        }
    }

    #[test]
    fn recorded_midi_matches_the_same_performance_rendered_offline() {
        let _host = input::TEST_HOST.lock().unwrap();
        let (_, mut player) = player::pair();
        let dir = recording::test_folder("performance");
        let (mut recorder, mut tap) = recording::Recorder::new(Some(dir.clone()));
        let mut live = Piano::new();
        let mut offline = Piano::new();
        input::set_curve(0);
        recorder.toggle();
        let mut expected = Vec::new();
        let mut block = [[0.; 2]; 128];
        // Switch complete pickups, then open the lid while a note is
        // ringing. The host must capture exactly the same transitions
        // even when MIDI events fall between callback boundaries.
        let mut perform = |settings: Settings, events: &[(u8, u8, u8, usize)]| {
            set(settings);
            offline.configure(settings);
            for &(status, key, value, frames) in events {
                input::midi(status, key, value);
                match status {
                    0x90 => offline.note_on(key, value),
                    0x80 => offline.note_off_with_velocity(key, value),
                    _ => offline.pedal(key, value),
                }
                let start = expected.len();
                expected.resize(start + frames, [0.; 2]);
                offline.render(&mut expected[start..]);
                for chunk in expected[start..].chunks(128) {
                    let out = &mut block[..chunk.len()];
                    render(&mut live, &mut player, &mut tap, out);
                    assert_eq!(out, chunk);
                }
            }
        };
        perform(
            play_settings(),
            &[
                (0x90, 60, 82, 4931),
                (0xb0, 64, 122, 1200),
                (0x80, 60, 73, 2830),
                (0x90, 60, 102, 4721),
                (0x80, 60, 49, 886),
                (0xb0, 64, 0, 6091),
            ],
        );
        let bench = Settings {
            position: Position::Player,
            lid: 0.,
            room: 0.38,
            ..Settings::default()
        };
        perform(
            bench,
            &[
                (0x90, 72, 61, 8507),
                (0x80, 72, 64, 6213),
                (0x90, 79, 66, 5461),
            ],
        );
        perform(
            Settings {
                position: Position::Strings,
                lid: 1.,
                ..bench
            },
            &[
                (0x80, 79, 64, 5017),
                (0x90, 66, 63, 2007),
                (0x80, 66, 57, 5599),
            ],
        );
        recorder.finish();
        let take = std::fs::read(recorder.location().unwrap()).unwrap();
        assert_eq!(take.len(), 68 + expected.len() * 6);
        assert!(expected.iter().flatten().any(|x| x.abs() > 0.01));
        let (triples, remainder) = take[68..].as_chunks::<3>();
        assert!(remainder.is_empty());
        for (&[a, b, c], sample) in triples.iter().zip(expected.iter().flatten()) {
            let pcm = i32::from_le_bytes([0, a, b, c]) >> 8;
            assert!((pcm as f32 - sample * 8_388_608.).abs() <= 0.5);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "requires OPENPS_TEST_MIDI and the default output device, writing silence"]
    fn native_midi_file_playback() {
        use std::sync::Arc;
        use std::time::{Duration, Instant};
        let _host = input::TEST_HOST.lock().unwrap();
        let (mut controls, mut player) = player::pair();
        controls.load(
            std::env::var_os("OPENPS_TEST_MIDI")
                .expect("Set OPENPS_TEST_MIDI to a local MIDI file")
                .into(),
        );
        while controls.loading() {
            std::thread::sleep(Duration::from_millis(10));
            controls.tick();
        }
        assert!(controls.playing, "{:?}", controls.error);
        let mut piano = Piano::new();
        set(play_settings());
        PEAK.store(0, Relaxed);
        let (_recorder, mut tap) = recording::Recorder::new(None);
        let counts = Arc::new([const { AtomicU64::new(0) }; 3]);
        let stats = counts.clone();
        let duration = Duration::from_secs_f64(f64::from(controls.end()) / openps::RATE as f64);
        let audio = audio::start(move |out| {
            let t = Instant::now();
            render(&mut piano, &mut player, &mut tap, out);
            let ns = t.elapsed().as_nanos() as u64;
            let budget = out.len() as u64 * 1_000_000_000 / openps::RATE as u64;
            stats[0].fetch_add(1, Relaxed);
            stats[1].fetch_max(ns, Relaxed);
            stats[2].fetch_add(u64::from(ns > budget), Relaxed);
            out.fill([0.; 2]);
        })
        .unwrap();
        let start = Instant::now();
        while controls.playing {
            std::thread::sleep(Duration::from_millis(16));
            controls.tick();
            assert!(start.elapsed() < duration + Duration::from_secs(10));
        }
        drop(audio);
        let [calls, peak, late] = counts.each_ref().map(|v| v.load(Relaxed));
        println!(
            "Played {duration:?} in {:?}, {late}/{calls} late callbacks, peak {:?}",
            start.elapsed(),
            Duration::from_nanos(peak)
        );
        assert_eq!(controls.frame, controls.end());
        assert!(PEAK.load(Relaxed) > 0);
        assert!(!(21..=108).any(input::held));
        assert!(
            [64, 66, 67]
                .into_iter()
                .all(|cc| input::pedal_value(cc) == 0)
        );
    }

    #[test]
    #[ignore = "uses the actual default output and CoreMIDI service, writing silence"]
    fn native_host_callbacks() {
        use std::sync::{Arc, atomic::AtomicUsize};
        let _host = input::TEST_HOST.lock().unwrap();
        let (_, mut player) = player::pair();
        PEAK.store(0, Relaxed);
        let mut midi = midi::start().unwrap();
        println!("MIDI input count: {}", midi.refresh());
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let mut piano = Piano::new();
        set(play_settings());
        let dir = recording::test_folder("native");
        let (mut recorder, mut tap) = recording::Recorder::new(Some(dir.clone()));
        recorder.toggle();
        let audio = audio::start(move |out| {
            render(&mut piano, &mut player, &mut tap, out);
            out.fill([0.; 2]);
            count.fetch_add(out.len(), Relaxed);
        })
        .unwrap();
        input::midi(0x90, 69, 96);
        for _ in 0..100 {
            if calls.load(Relaxed) > 8000 && PEAK.load(Relaxed) > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        drop(audio);
        recorder.finish();
        assert!(calls.load(Relaxed) > 8000);
        assert!(f32::from_bits(PEAK.load(Relaxed)) > 0.01);
        let take = std::fs::read(recorder.location().unwrap()).unwrap();
        assert_eq!(take.len(), 68 + calls.load(Relaxed) * 6);
        assert!(take[68..].iter().any(|&byte| byte != 0));
        std::fs::remove_dir_all(dir).unwrap();
        println!(
            "Rendered and recorded {} frames silently",
            calls.load(Relaxed)
        );
    }
}
