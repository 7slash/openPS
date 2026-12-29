//! Record the post-mix piano signal. The audio callback only publishes
//! complete blocks to a bounded queue. One writer owns the file per take.
#![forbid(unsafe_code)]

use crate::wave;
use openps::RATE;
use std::fs::{self, File};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::*};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const BITS: u16 = 24;
const CAPACITY: usize = 1 << 18; // 5.46 seconds at 48 kHz.
const CHUNK: usize = 2048;
const POLL: Duration = Duration::from_millis(10);

// Low word = published frames. A new tag prevents a block interrupted
// by stop/start from entering the next take, even if both start at zero.
const ACTIVE: u64 = 1 << 32;
const OVERRUN: u64 = 1 << 33;
const LIMIT: u64 = 1 << 34;
const NEXT: u64 = 1 << 35;

struct Queue {
    frames: Box<[AtomicU64]>,
    published: AtomicU64,
    consumed: AtomicU32,
}

impl Queue {
    fn start(&self) {
        let tag = (self.published.load(Relaxed) & !(NEXT - 1)).wrapping_add(NEXT);
        self.consumed.store(0, Relaxed);
        self.published.store(tag | ACTIVE, Release);
    }

    fn stop(&self) {
        self.published.fetch_and(!ACTIVE, AcqRel);
    }
}

// Only one tap exists. The next callback cannot start until this one
// returns. A slow disk must never block the callback or overwrite a take.
pub(super) struct Tap(Arc<Queue>);

impl Tap {
    pub fn capture(&mut self, block: &[[f32; 2]]) {
        let queue = &self.0;
        let state = queue.published.load(Acquire);
        if state & ACTIVE == 0 || block.is_empty() {
            return;
        }
        let write = state as u32 as usize;
        let read = queue.consumed.load(Acquire) as usize;
        let next = if block.len() > wave::max_frames(BITS) - write {
            (state & !ACTIVE) | LIMIT
        } else if write + block.len() > read + CAPACITY {
            (state & !ACTIVE) | OVERRUN
        } else {
            for (i, &[l, r]) in block.iter().enumerate() {
                let pair = u64::from(l.to_bits()) | (u64::from(r.to_bits()) << 32);
                queue.frames[(write + i) % CAPACITY].store(pair, Relaxed);
            }
            state + block.len() as u64
        };
        // One attempt only. If stop won, none of this block was published.
        let _ = queue
            .published
            .compare_exchange(state, next, Release, Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Status {
    Ready,
    Recording(u32),
    Saving,
    Saved(u32),
    Error(&'static str),
}

pub(super) struct Recorder {
    queue: Arc<Queue>,
    folder: Option<PathBuf>,
    worker: Option<JoinHandle<io::Result<Option<u32>>>>,
    pub status: Status,
}

impl Recorder {
    pub fn new(folder: Option<PathBuf>) -> (Self, Tap) {
        let queue = Arc::new(Queue {
            frames: (0..CAPACITY).map(|_| AtomicU64::new(0)).collect(),
            published: AtomicU64::new(0),
            consumed: AtomicU32::new(0),
        });
        let tap = Tap(queue.clone());
        (
            Self {
                queue,
                folder,
                worker: None,
                status: Status::Ready,
            },
            tap,
        )
    }

    pub fn toggle(&mut self) {
        if self.worker.is_some() {
            self.queue.stop();
            self.status = Status::Saving;
            return;
        }
        let Some(folder) = self.folder.clone() else {
            self.status = Status::Error("No home folder");
            return;
        };
        self.queue.start();
        let queue = self.queue.clone();
        let worker = thread::Builder::new()
            .name("openPS WAV".into())
            .spawn(move || {
                let result = write_take(&queue, &folder);
                queue.stop();
                result
            });
        match worker {
            Ok(handle) => {
                self.worker = Some(handle);
                self.status = Status::Recording(0);
            }
            Err(e) => {
                self.queue.stop();
                eprintln!("Could not start recording: {e}");
                self.status = Status::Error("Start failed");
            }
        }
    }

    pub fn tick(&mut self) -> bool {
        let previous = self.status;
        if let Some(worker) = &self.worker {
            if worker.is_finished() {
                self.finish();
            } else {
                let state = self.queue.published.load(Acquire);
                self.status = if state & ACTIVE != 0 {
                    Status::Recording(state as u32 / RATE as u32)
                } else {
                    Status::Saving
                };
            }
        }
        self.status != previous
    }

    // Join on normal exit as well as after a completed background save.
    pub fn finish(&mut self) {
        let Some(worker) = self.worker.take() else {
            return;
        };
        self.queue.stop();
        let flags = self.queue.published.load(Acquire);
        self.status = match worker.join() {
            Ok(Err(e)) => {
                eprintln!("Could not save recording: {e}");
                Status::Error("Save failed")
            }
            Err(_) => Status::Error("Writer failed"),
            Ok(Ok(_)) if flags & OVERRUN != 0 => Status::Error("Disk too slow"),
            Ok(Ok(_)) if flags & LIMIT != 0 => Status::Error("WAV limit"),
            Ok(Ok(None)) => Status::Error("No audio"),
            Ok(Ok(Some(n))) => Status::Saved(n),
        };
    }

    pub fn location(&self) -> io::Result<PathBuf> {
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| io::Error::other("No home folder"))?;
        fs::create_dir_all(folder)?;
        if let Status::Saved(n) = self.status {
            let path = take_path(folder, n);
            if path.is_file() {
                return Ok(path);
            }
        }
        Ok(folder.clone())
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.finish();
    }
}

fn take_path(folder: &Path, n: u32) -> PathBuf {
    folder.join(format!("openPS Take {n:03}.wav"))
}

fn create_take(folder: &Path) -> io::Result<(File, u32)> {
    fs::create_dir_all(folder)?;
    let highest = fs::read_dir(folder)?
        .filter_map(|item| {
            let name = item.ok()?.file_name();
            name.to_str()?
                .strip_prefix("openPS Take ")?
                .strip_suffix(".wav")?
                .parse::<u32>()
                .ok()
        })
        .max()
        .unwrap_or(0);
    // Atomic exclusive creation also covers concurrent copies of the app.
    for n in highest.saturating_add(1)..=u32::MAX {
        match File::create_new(take_path(folder, n)) {
            Ok(file) => return Ok((file, n)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("No unused take number"))
}

fn write_take(queue: &Queue, folder: &Path) -> io::Result<Option<u32>> {
    // Don't leave empty takes when Record is tapped twice between callbacks.
    loop {
        let state = queue.published.load(Acquire);
        if state as u32 != 0 {
            break;
        }
        if state & ACTIVE == 0 {
            return Ok(None);
        }
        thread::sleep(POLL);
    }
    let (mut file, number) = create_take(folder)?;
    let mut bytes = [[[0u8; 3]; 2]; CHUNK];
    let mut written = 0;
    let mut checkpoint = 0;
    let mut header = Vec::with_capacity(68);
    loop {
        let state = queue.published.load(Acquire);
        let pending = state as u32 as usize - written;
        let done = pending == 0 && state & ACTIVE == 0;
        // Keep a long take playable through the last full second even
        // if the process is interrupted before the normal final rewrite.
        if written == 0 || written - checkpoint >= RATE || done {
            header.clear();
            wave::header(&mut header, written, BITS)?;
            file.rewind()?;
            file.write_all(&header)?;
            checkpoint = written;
            if done {
                file.sync_data()?;
                return Ok(Some(number));
            }
            file.seek(SeekFrom::End(0))?;
        }
        if pending == 0 {
            thread::sleep(POLL);
            continue;
        }
        let count = pending.min(CHUNK);
        for (i, frame) in bytes[..count].iter_mut().enumerate() {
            let pair = queue.frames[(written + i) % CAPACITY].load(Relaxed);
            for (dst, bits) in frame.iter_mut().zip([pair as u32, (pair >> 32) as u32]) {
                let sample = (f32::from_bits(bits) * 8_388_608.).round() as i32;
                dst.copy_from_slice(&sample.clamp(-8_388_608, 8_388_607).to_le_bytes()[..3]);
            }
        }
        file.write_all(bytes[..count].as_flattened().as_flattened())?;
        written += count;
        queue.consumed.store(written as u32, Release);
    }
}

#[cfg(test)]
pub(super) fn test_folder(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("openps-{label}-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_only_the_requested_frames_in_signed_stereo_without_overwrite() {
        let dir = test_folder("capture");
        let (mut recorder, mut tap) = Recorder::new(Some(dir.clone()));
        let old = take_path(&dir, 8);
        fs::write(&old, b"prior performance").unwrap();
        tap.capture(&[[0.2; 2]; 3]);
        recorder.toggle();
        tap.capture(&[[-1., 1.], [0.5, -0.25]]);
        tap.capture(&[[0., -1. / 8388608.]]);
        recorder.toggle();
        tap.capture(&[[0.8; 2]; 4]);
        recorder.finish();
        assert_eq!(recorder.status, Status::Saved(9));
        assert_eq!(fs::read(&old).unwrap(), b"prior performance");
        let path = recorder.location().unwrap();
        assert_eq!(path, take_path(&dir, 9));
        let data = fs::read(path).unwrap();
        assert_eq!(&data[..4], b"RIFF");
        assert_eq!(&data[8..16], b"WAVEfmt ");
        assert_eq!(&data[20..24], &[0xfe, 0xff, 2, 0]);
        assert_eq!(&data[24..28], &48000u32.to_le_bytes());
        assert_eq!(&data[32..36], &[6, 0, 24, 0]);
        assert_eq!(&data[60..68], b"data\x12\0\0\0");
        assert_eq!(
            data[68..],
            [
                0, 0, 128, 255, 255, 127, 0, 0, 64, 0, 0, 224, 0, 0, 0, 255, 255, 255
            ]
        );
        // Closing the piano without first pressing Stop must save as well.
        recorder.toggle();
        tap.capture(&[[0.; 2]; 9]);
        drop(recorder);
        assert_eq!(fs::read(take_path(&dir, 10)).unwrap()[68..], [0; 54]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn slow_writer_preserves_prefix_and_stops_before_overwriting_audio() {
        let dir = test_folder("overflow");
        let (recorder, mut tap) = Recorder::new(Some(dir.clone()));
        let queue = &recorder.queue;
        queue.start();
        let first = queue.published.load(Acquire);
        tap.capture(&vec![[0.5, -0.5]; CAPACITY - 2]);
        tap.capture(&[[1., 1.]; 3]);
        let end = queue.published.load(Acquire);
        assert_eq!(end & (ACTIVE | OVERRUN), OVERRUN);
        assert_eq!(end as u32 as usize, CAPACITY - 2);
        write_take(queue, &dir).unwrap();
        let bytes = fs::read(take_path(&dir, 1)).unwrap();
        assert_eq!(bytes.len(), 68 + 6 * (CAPACITY - 2));
        assert_eq!(&bytes[68..74], &[0, 0, 64, 0, 0, 192]);
        queue.start();
        assert_ne!(first, queue.published.load(Acquire));
        // A block crossing the RIFF boundary must not wrap either size.
        let before = wave::max_frames(BITS) - 1;
        queue.published.fetch_add(before as u64, Relaxed);
        queue.consumed.store(before as u32, Relaxed);
        tap.capture(&[[0.; 2]; 2]);
        let end = queue.published.load(Acquire);
        assert_eq!(end & (ACTIVE | LIMIT), LIMIT);
        assert_eq!(end as u32 as usize, before);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn timer_header_and_samples_survive_multiple_wraps_and_uneven_blocks() {
        let dir = test_folder("stream");
        let (mut recorder, mut tap) = Recorder::new(Some(dir.clone()));
        recorder.toggle();
        let expected = 2 * CAPACITY + 119;
        let mut n = 0;
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while n < expected {
            let count = (expected - n).min(799);
            while n + count > recorder.queue.consumed.load(Acquire) as usize + CAPACITY {
                assert!(std::time::Instant::now() < deadline);
                thread::sleep(Duration::from_millis(1));
            }
            let block: Vec<_> = (n..n + count).map(|i| [i as f32 / 8388608., 0.]).collect();
            tap.capture(&block);
            n += count;
        }
        recorder.tick();
        assert_eq!(recorder.status, Status::Recording((expected / RATE) as u32));
        recorder.toggle();
        while recorder.status == Status::Saving {
            assert!(std::time::Instant::now() < deadline);
            recorder.tick();
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(recorder.status, Status::Saved(1));
        let data = fs::read(recorder.location().unwrap()).unwrap();
        assert_eq!(data.len(), 68 + 6 * expected);
        assert_eq!(&data[64..68], &((6 * expected) as u32).to_le_bytes());
        for (i, frame) in data[68..].as_chunks::<6>().0.iter().enumerate() {
            assert_eq!(&frame[..3], &i.to_le_bytes()[..3]);
            assert_eq!(&frame[3..], &[0; 3]);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_or_failed_takes_do_not_claim_success_and_can_be_retried() {
        let dir = test_folder("retry");
        let folder = dir.join("takes");
        let (mut recorder, mut tap) = Recorder::new(Some(folder.clone()));
        recorder.toggle();
        recorder.finish();
        assert_eq!(recorder.status, Status::Error("No audio"));
        assert!(!folder.exists());
        fs::write(&folder, b"not a directory").unwrap();
        recorder.toggle();
        tap.capture(&[[0.; 2]]);
        recorder.finish();
        assert_eq!(recorder.status, Status::Error("Save failed"));
        fs::remove_file(folder).unwrap();
        recorder.toggle();
        tap.capture(&[[0.; 2]]);
        recorder.finish();
        assert_eq!(recorder.status, Status::Saved(1));
        fs::remove_dir_all(dir).unwrap();
    }
}
