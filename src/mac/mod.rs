//! macOS is the first host. The library has no platform or UI imports.
mod audio;
mod canvas;
mod grand;
mod midi;
mod ui;
mod window;

use crate::input;
use openps::{Piano, Settings};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

static CONTROLS: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU32 = AtomicU32::new(0);

fn set(s: Settings) {
    let mut packed = 0;
    for f in [s.lid, s.felt, s.room, s.volume] {
        packed = (packed << 16) | (f * 10_000.).round() as u64;
    }
    CONTROLS.store(packed, Relaxed);
}

fn render(piano: &mut Piano, buffer: &mut [[f32; 2]]) {
    let packed = CONTROLS.load(Relaxed);
    let [lid, felt, room, volume] =
        [48, 32, 16, 0].map(|shift| ((packed >> shift) & 0xffff_u64) as f32 / 10_000.);
    piano.configure(Settings {
        lid,
        felt,
        room,
        volume,
    });
    input::drain(piano);
    piano.render(buffer);
    let peak = buffer
        .iter()
        .fold(0_f32, |a, [l, r]| a.max(l.abs()).max(r.abs()));
    PEAK.fetch_max(peak.to_bits(), Relaxed);
}

pub fn run(preview: bool) -> Result<(), String> {
    let mut ui = ui::Ui::new();
    set(ui.settings);
    if preview {
        return window::run(move |e| ui.handle(e), true);
    }
    ui.load_curve();
    let mut piano = Piano::new();
    let _audio = audio::start(move |out| render(&mut piano, out))?;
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
    #[ignore = "uses the actual default output and CoreMIDI service, writing silence"]
    fn native_host_callbacks() {
        use std::sync::{Arc, atomic::AtomicUsize};
        let mut midi = midi::start().unwrap();
        println!("MIDI input count: {}", midi.refresh());
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let mut piano = Piano::new();
        set(Settings::default());
        let audio = audio::start(move |out| {
            render(&mut piano, out);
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
        assert!(calls.load(Relaxed) > 8000);
        assert!(f32::from_bits(PEAK.load(Relaxed)) > 0.01);
        println!("Rendered {} frames silently", calls.load(Relaxed));
    }
}
