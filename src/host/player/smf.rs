//! Standard MIDI Files (RP-001). Parse on a worker, merge by tick and
//! convert once to the piano's sample clock, retaining fractional frames.
#![forbid(unsafe_code)]
use openps::{HIGH, KEYS, LOW, RATE};
use std::{fs::File, io::Read, path::Path};

const INVALID: &str = "Invalid MIDI file";
const LARGE: &str = "MIDI file too large";
const MAX_BYTES: u64 = 32 << 20;
type Result<T> = std::result::Result<T, &'static str>;

pub(super) struct Song {
    pub events: Vec<(u32, [u8; 3])>,
    pub end: u32,
}

pub(super) fn load(path: &Path) -> Result<Song> {
    let file = File::open(path).map_err(|_| "Cannot open MIDI file")?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(INVALID);
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read MIDI file")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(LARGE);
    }
    parse(&bytes)
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        self.0.split_off(..n).ok_or(INVALID)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn word(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn var(&mut self) -> Result<u32> {
        let mut v = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            v = v << 7 | u32::from(b & 127);
            if b < 128 {
                return Ok(v);
            }
        }
        Err(INVALID)
    }
    fn chunk(&mut self) -> Result<(&'a [u8], &'a [u8])> {
        let tag = self.take(4)?;
        let len = u32::from_be_bytes(self.take(4)?.try_into().unwrap());
        Ok((tag, self.take(len as usize)?))
    }
}

enum Event {
    Tempo(u32),
    Message([u8; 3]),
}

fn track(mut r: Reader, out: &mut Vec<(u64, Event)>) -> Result<u64> {
    let mut tick = 0;
    let mut status = 0;
    while !r.0.is_empty() {
        tick += u64::from(r.var()?);
        if *r.0.first().ok_or(INVALID)? >= 128 {
            status = r.byte()?;
        }
        let ev = match status {
            0x80..=0xef => {
                let a = r.byte()?;
                let b = if matches!(status, 0xc0..=0xdf) {
                    0
                } else {
                    r.byte()?
                };
                if a >= 128 || b >= 128 {
                    return Err(INVALID);
                }
                match status & 0xf0 {
                    0x80 | 0x90 if (LOW..=HIGH).contains(&a) => {}
                    0xb0 if matches!(a, 64 | 66 | 67 | 120 | 121 | 123) => {}
                    _ => continue,
                }
                Event::Message([status, a, b])
            }
            0xff | 0xf0 | 0xf7 => {
                let meta = if status == 0xff {
                    Some(r.byte()?)
                } else {
                    None
                };
                status = 0;
                let len = r.var()?;
                let data = r.take(len as usize)?;
                match (meta, data) {
                    (Some(0x2f), []) => break,
                    (Some(0x51), &[a, b, c]) if a | b | c != 0 => {
                        Event::Tempo(u32::from_be_bytes([0, a, b, c]))
                    }
                    (Some(0x51 | 0x2f), _) => return Err(INVALID),
                    _ => continue,
                }
            }
            _ => return Err(INVALID),
        };
        if out.len() >= 1_000_000 {
            return Err(LARGE);
        }
        out.push((tick, ev));
    }
    Ok(tick)
}

// A single piano has one damper per key. Lift only after the last
// overlapping part releases, and combine each pedal across channels.
struct Parts {
    keys: [[u32; 16]; KEYS],
    pedals: [[u8; 16]; 4],
}
impl Parts {
    fn apply(&mut self, [status, n, v]: [u8; 3], mut emit: impl FnMut([u8; 3])) {
        let ch = (status & 15) as usize;
        match status & 0xf0 {
            0x80 | 0x90 => {
                let key = &mut self.keys[(n - LOW) as usize];
                if status & 0xf0 == 0x90 && v != 0 {
                    key[ch] += 1;
                    emit([0x90, n, v]);
                } else if key[ch] > 0 {
                    key[ch] -= 1;
                    if key.iter().all(|&count| count == 0) {
                        emit([0x80, n, if status & 0xf0 == 0x80 { v } else { 64 }]);
                    }
                }
            }
            _ => {
                if matches!(n, 120 | 123) {
                    for (i, key) in self.keys.iter_mut().enumerate() {
                        if std::mem::take(&mut key[ch]) > 0 && key.iter().all(|&count| count == 0) {
                            emit([0x80, LOW + i as u8, 64]);
                        }
                    }
                }
                for cc in [64, 66, 67] {
                    if n == cc || matches!(n, 120 | 121) {
                        let pedal = &mut self.pedals[(cc - 64) as usize];
                        let before = *pedal.iter().max().unwrap();
                        pedal[ch] = if n == cc { v } else { 0 };
                        let after = *pedal.iter().max().unwrap();
                        if after != before {
                            emit([0xb0, cc, after]);
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn parse(bytes: &[u8]) -> Result<Song> {
    let mut r = Reader(bytes);
    let (tag, h) = r.chunk()?;
    if tag != b"MThd" {
        return Err(INVALID);
    }
    let mut h = Reader(h);
    let (format, tracks, division) = (h.word()?, h.word()?, h.word()?);
    if format > 1 {
        return Err("Use MIDI format 0 or 1");
    }
    if tracks == 0 || (format == 0 && tracks != 1) || division == 0 {
        return Err(INVALID);
    }
    let mut raw = Vec::new();
    let mut last = 0;
    let mut count = 0;
    while count < tracks {
        let (tag, data) = r.chunk()?;
        if tag == b"MTrk" {
            last = last.max(track(Reader(data), &mut raw)?);
            count += 1;
        }
    }
    raw.sort_by_key(|&(t, _)| t);
    let smpte = division & 0x8000 != 0;
    let (mut units, denom) = if smpte {
        let [rate, ticks] = division.to_be_bytes();
        let (num, den) = match rate as i8 {
            -24 => (24, 1),
            -25 => (25, 1),
            -29 => (30000, 1001),
            -30 => (30, 1),
            _ => return Err(INVALID),
        };
        if ticks == 0 {
            return Err(INVALID);
        }
        (den, num * u128::from(ticks))
    } else {
        (500_000, 1_000_000 * u128::from(division))
    };
    let mut time = 0u128;
    let mut tick = 0;
    let frame = |time: u128| {
        u32::try_from((time * RATE as u128 + denom / 2) / denom).map_err(|_| "MIDI file too long")
    };
    let mut events = Vec::new();
    let mut parts = Parts {
        keys: [[0; 16]; KEYS],
        pedals: [[0; 16]; 4],
    };
    for (at, event) in raw {
        time += u128::from(at - tick) * units;
        tick = at;
        match event {
            Event::Tempo(us) => {
                if !smpte {
                    units = us.into()
                }
            }
            Event::Message(msg) => {
                let at = frame(time)?;
                parts.apply(msg, |data| events.push((at, data)));
            }
        }
    }
    if !events.iter().any(|(_, msg)| msg[0] == 0x90) {
        return Err("No playable piano notes");
    }
    // Bound work even for malformed piles of simultaneous events.
    if events.windows(513).any(|w| w[512].0 - w[0].0 < 480) {
        return Err("Too many simultaneous events");
    }
    let end = frame(time + u128::from(last - tick) * units)?.max(1);
    Ok(Song { events, end })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn midi(division: u16, tracks: &[&[u8]]) -> Vec<u8> {
        let mut bytes = b"MThd\0\0\0\x06\0".to_vec();
        bytes.extend([u8::from(tracks.len() > 1), 0, tracks.len() as u8]);
        bytes.extend(division.to_be_bytes());
        for track in tracks {
            bytes.extend(b"MTrk");
            bytes.extend((track.len() as u32).to_be_bytes());
            bytes.extend(*track);
        }
        bytes
    }

    #[test]
    fn merge_tracks_with_tempo_changes_running_status_and_trailing_rest() {
        let tempo = [0x83, 0x60, 0xff, 81, 3, 15, 66, 64, 0x83, 0x60, 0xff, 47, 0];
        let part = [
            0, 0xc1, 0, 0, 0x91, 60, 100, 0x81, 112, 62, 80, 0x81, 112, 60, 0, 0x81, 112, 0x81, 62,
            99, 0, 0xff, 47, 0,
        ];
        let song = parse(&midi(480, &[&tempo, &part])).unwrap();
        assert_eq!(
            song.events,
            [
                (0, [0x90, 60, 100]),
                (12000, [0x90, 62, 80]),
                (24000, [0x80, 60, 64]),
                (48000, [0x80, 62, 99]),
            ]
        );
        assert_eq!(song.end, 72000);
    }

    #[test]
    fn shared_keys_and_pedals_survive_another_channels_reset() {
        let track = [
            0, 0x90, 64, 88, 0, 0xb0, 64, 127, 1, 0x91, 64, 70, 0, 0xb1, 64, 90, 1, 0xb0, 120, 0,
            1, 0xb1, 123, 0, 1, 121, 0, 0, 0xff, 47, 0,
        ];
        let song = parse(&midi(240, &[&track])).unwrap();
        assert_eq!(
            song.events,
            [
                (0, [0x90, 64, 88]),
                (0, [0xb0, 64, 127]),
                (100, [0x90, 64, 70]),
                (200, [0xb0, 64, 90]),
                (300, [0x80, 64, 64]),
                (400, [0xb0, 64, 0]),
            ]
        );
    }

    #[test]
    fn timecode_ignores_tempo_and_handles_sysex() {
        let track = [
            0, 0xff, 81, 3, 7, 161, 32, 0, 0xf0, 2, 1, 247, 0, 0x90, 60, 64, 100, 0xff, 47, 0,
        ];
        let song = parse(&midi(u16::from_be_bytes([231, 40]), &[&track])).unwrap();
        assert_eq!(song.end, 4800);
    }

    #[test]
    fn rejects_incomplete_unsupported_and_empty_files() {
        let mut bytes = midi(96, &[&[0, 0x90, 60, 80, 96, 0xff, 47, 0]]);
        for i in 0..bytes.len() {
            assert!(parse(&bytes[..i]).is_err());
        }
        bytes[9] = 2;
        assert!(parse(&bytes).is_err());
        for t in [
            &[0, 60, 80][..],
            &[0, 0xff, 47, 0],
            &[128, 128, 128, 128, 0],
            &[0, 0x90, 128, 0],
        ] {
            assert!(parse(&midi(480, &[t])).is_err());
        }
    }
}
