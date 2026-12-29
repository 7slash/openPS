//! The UI prepares a complete playback cursor. The audio thread advances it by
//! rendered samples, independently of the run loop and hardware buffer size.
#![forbid(unsafe_code)]
mod smf;

use super::slot::Slot;
use crate::input;
use openps::Piano;
use smf::Song;
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicU32, AtomicU64, Ordering::*},
};
use std::thread::JoinHandle;

struct Cursor {
    song: Arc<Song>,
    index: usize,
    // Hundredths of a frame. A rate of 100 advances one frame per sample.
    time: u64,
    playing: bool,
    generation: u32,
    restore: Vec<[u8; 3]>,
}

struct Shared {
    pending: Slot<Cursor>,
    retired: Slot<Cursor>,
    // Upper word identifies the command. Ignore progress from an older song or seek.
    progress: AtomicU64,
    speed: AtomicU32,
}

type Load = JoinHandle<Result<Song, &'static str>>;
pub struct Controller {
    shared: Arc<Shared>,
    song: Option<Arc<Song>>,
    loading: Option<(String, Load)>,
    generation: u32,
    pub title: String,
    pub error: Option<&'static str>,
    pub frame: u32,
    pub playing: bool,
}

pub struct Player {
    shared: Arc<Shared>,
    current: Option<Box<Cursor>>,
}

pub fn pair() -> (Controller, Player) {
    let shared = Arc::new(Shared {
        pending: Slot::new(),
        retired: Slot::new(),
        progress: AtomicU64::new(0),
        speed: AtomicU32::new(100),
    });
    (
        Controller {
            shared: shared.clone(),
            song: None,
            loading: None,
            generation: 0,
            title: String::new(),
            error: None,
            frame: 0,
            playing: false,
        },
        Player {
            shared,
            current: None,
        },
    )
}

impl Controller {
    pub fn load(&mut self, path: PathBuf) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.error = None;
        self.loading = None;
        match std::thread::Builder::new()
            .name("MIDI file".into())
            .spawn(move || smf::load(&path))
        {
            Ok(job) => self.loading = Some((name, job)),
            Err(_) => self.error = Some("Cannot load MIDI file"),
        }
    }
    pub fn loading(&self) -> bool {
        self.loading.is_some()
    }
    pub fn end(&self) -> u32 {
        self.song.as_ref().map_or(0, |s| s.end)
    }
    pub fn speed(&self) -> u32 {
        self.shared.speed.load(Relaxed)
    }
    pub fn speed_by(&self, delta: i32) {
        self.shared.speed.store(
            if delta == 0 {
                100
            } else {
                (self.speed() as i32 + delta).clamp(50, 150) as u32
            },
            Relaxed,
        );
    }
    fn start(&mut self, name: String, song: Song) {
        self.song = Some(Arc::new(song));
        self.title = name;
        self.command(0, true);
    }
    pub fn tick(&mut self) -> bool {
        self.shared.retired.swap(None);
        if self
            .loading
            .as_ref()
            .is_some_and(|(_, job)| job.is_finished())
        {
            let (name, job) = self.loading.take().unwrap();
            match job.join().unwrap_or(Err("Cannot load MIDI file")) {
                Ok(song) => self.start(name, song),
                Err(e) => self.error = Some(e),
            }
            return true;
        }
        let progress = self.shared.progress.load(Acquire);
        if self.playing && (progress >> 32) as u32 == self.generation {
            self.frame = progress as u32;
            if self.frame >= self.end() {
                self.playing = false;
            }
            return true;
        }
        false
    }
    pub fn stop(&mut self) {
        self.loading = None;
        self.command(0, false);
    }
    pub fn toggle(&mut self) {
        self.tick();
        let frame = if self.frame == self.end() {
            0
        } else {
            self.frame
        };
        self.command(frame, !self.playing);
    }
    pub fn seek(&mut self, frame: u32) {
        self.command(frame.min(self.end()), self.playing && frame < self.end());
    }
    fn command(&mut self, frame: u32, playing: bool) {
        self.error = None;
        let Some(song) = &self.song else { return };
        self.frame = frame;
        self.playing = playing;
        self.generation = self.generation.wrapping_add(1);
        let index = song.events.partition_point(|&(t, _)| t < frame);
        // Chase keys and pedal positions on the UI thread, never by
        // replaying the prefix in the audio callback.
        let mut restore = Vec::new();
        if playing && index != 0 {
            let mut keys = [0; 128];
            let mut captured = [false; 128];
            let mut pedals = [0; 128];
            for &(_, [status, n, v]) in &song.events[..index] {
                let i = n as usize;
                match status {
                    0xb0 => {
                        if n == 66 && v >= 64 && pedals[i] < 64 {
                            captured = keys.map(|value| value != 0);
                        }
                        pedals[i] = v;
                    }
                    0x90 => keys[i] = v,
                    _ => keys[i] = 0,
                }
            }
            // Don't re-strike a key whose release or replacement falls
            // exactly on the seek boundary. The scheduler owns that frame.
            for &(t, [status, n, _]) in &song.events[index..] {
                if t != frame {
                    break;
                }
                if status == 0x80 || status == 0x90 {
                    keys[n as usize] = 0;
                }
            }
            for cc in [64, 67] {
                let v = pedals[cc as usize];
                if v != 0 {
                    restore.push([0xb0, cc, v]);
                }
            }
            // Place the sostenuto edge between the two sets of held keys.
            // Otherwise notes first played after that edge would latch too.
            for before in [true, false] {
                if !before && pedals[66] > 0 {
                    restore.push([0xb0, 66, pedals[66]]);
                }
                for (i, &v) in keys.iter().enumerate() {
                    if v != 0 && captured[i] == before {
                        restore.push([0x90, i as u8, v]);
                    }
                }
            }
        }
        let next = Cursor {
            song: song.clone(),
            index,
            time: u64::from(frame) * 100,
            playing,
            generation: self.generation,
            restore,
        };
        self.shared.pending.swap(Some(Box::new(next)));
        self.shared.retired.swap(None);
    }
}

impl Player {
    pub fn begin(&mut self, piano: &mut Piano) {
        if self.shared.retired.empty()
            && let Some(next) = self.shared.pending.swap(None)
        {
            input::release_file(piano);
            for &message in &next.restore {
                input::file(message, piano);
            }
            // Only audio writes retired, and only when empty. All heap
            // reclamation consequently happens on the application thread.
            self.shared.retired.swap(self.current.replace(next));
        }
    }
    pub fn render(&mut self, piano: &mut Piano, buffer: &mut [[f32; 2]]) {
        let Some(cursor) = self.current.as_mut().filter(|c| c.playing) else {
            piano.render(buffer);
            return;
        };
        let speed = u64::from(self.shared.speed.load(Relaxed));
        let until = cursor.time + speed * buffer.len() as u64;
        let mut pos = 0;
        while let Some(&(at, msg)) = cursor.song.events.get(cursor.index) {
            let offset = (u64::from(at) * 100)
                .saturating_sub(cursor.time)
                .div_ceil(speed) as usize;
            if offset >= buffer.len() {
                break;
            }
            if offset > pos {
                piano.render(&mut buffer[pos..offset]);
                pos = offset;
            }
            input::file(msg, piano);
            cursor.index += 1;
        }
        let end = u64::from(cursor.song.end) * 100;
        if until >= end {
            let last = end.saturating_sub(cursor.time).div_ceil(speed) as usize;
            piano.render(&mut buffer[pos..last]);
            // Releases may share the end-of-track timestamp.
            for &(_, msg) in &cursor.song.events[cursor.index..] {
                input::file(msg, piano);
            }
            input::release_file(piano);
            cursor.playing = false;
            pos = last;
        }
        piano.render(&mut buffer[pos..]);
        cursor.time = until.min(end);
        self.shared.progress.store(
            (u64::from(cursor.generation) << 32) | (cursor.time / 100),
            Release,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_matches_direct_sample_offsets_across_buffers_and_end() {
        let _host = input::TEST_HOST.lock().unwrap();
        let (mut ui, mut player) = pair();
        let mut actual = vec![[0.; 2]; 6048];
        let mut expected = actual.clone();
        let mut piano = Piano::new();
        let mut reference = Piano::new();
        ui.start(
            "offsets".into(),
            Song {
                events: vec![
                    (17, [0x90, 60, 110]),
                    (997, [0xb0, 64, 127]),
                    (1301, [0x80, 60, 82]),
                    (4096, [0xb0, 64, 0]),
                ],
                end: 4096,
            },
        );
        for block in actual.chunks_mut(128) {
            player.begin(&mut piano);
            player.render(&mut piano, block);
        }
        reference.render(&mut expected[..17]);
        reference.note_on(60, 110);
        reference.render(&mut expected[17..997]);
        reference.pedal(64, 127);
        reference.render(&mut expected[997..1301]);
        reference.note_off_with_velocity(60, 82);
        reference.render(&mut expected[1301..4096]);
        reference.pedal(64, 0);
        reference.render(&mut expected[4096..]);
        assert!(actual.iter().flatten().any(|x| x.abs() > 0.01));
        assert!(actual == expected);
        assert!(ui.tick() && !ui.playing && ui.frame == 4096);
        ui.toggle();
        assert!(ui.playing && ui.frame == 0);
    }

    #[test]
    fn seek_rebuilds_sostenuto_in_order_without_restriking_boundary_releases() {
        let (mut ui, _) = pair();
        ui.start(
            "pedals".into(),
            Song {
                events: vec![
                    (0, [0x90, 60, 80]),
                    (0, [0x90, 61, 80]),
                    (20, [0xb0, 66, 127]),
                    (30, [0x90, 62, 100]),
                    (60, [0x80, 61, 90]),
                ],
                end: 100,
            },
        );
        ui.seek(60);
        let cursor = ui.shared.pending.swap(None).unwrap();
        assert_eq!(
            cursor.restore,
            [[0x90, 60, 80], [0xb0, 66, 127], [0x90, 62, 100]]
        );
        assert_eq!(cursor.index, 4);
    }

    #[test]
    fn transport_respects_live_keys_pedals_and_latest_command() {
        let _host = input::TEST_HOST.lock().unwrap();
        let (mut ui, mut player) = pair();
        let mut piano = Piano::new();
        let mut step = || {
            player.begin(&mut piano);
            input::render(&mut piano, &mut [[0.; 2]; 128], 0, 1., |p, b| {
                player.render(p, b)
            });
        };
        input::key(60, 75);
        input::pedal(64, 80);
        ui.start(
            "test".into(),
            Song {
                events: vec![
                    (0, [0x90, 60, 100]),
                    (1, [0xb0, 64, 111]),
                    (99, [0x90, 61, 65]),
                    (201, [0x80, 61, 80]),
                ],
                end: 500,
            },
        );
        ui.speed_by(-50);
        step();
        ui.tick();
        assert_eq!(ui.frame, 64);
        assert!(input::held(60) && !input::held(61));
        assert_eq!(input::pedal_value(64), 111);
        ui.toggle();
        step();
        assert!(input::held(60));
        assert_eq!(input::pedal_value(64), 80);
        ui.seek(125);
        ui.toggle();
        step();
        assert!(input::held(61));
        assert_eq!(input::pedal_value(64), 111);
        ui.speed_by(0);
        ui.seek(300);
        ui.seek(10);
        ui.stop();
        step();
        assert!(input::held(60) && !input::held(61));
        assert_eq!(input::pedal_value(64), 80);
        input::key(60, 0);
        input::pedal(64, 0);
        ui.toggle();
        ui.speed_by(50);
        step();
        ui.tick();
        assert_eq!(ui.frame, 192);
        step();
        step();
        assert!(!input::held(60));
        assert_eq!(input::pedal_value(64), 0);
    }
}
