//! UI and CoreMIDI producers, one audio consumer. The callback applies events
//! in order, so sostenuto captures exactly the keys down at the pedal edge.
#![forbid(unsafe_code)]

use openps::{HIGH, LOW, Piano};
use std::sync::atomic::{
    AtomicBool, AtomicI8, AtomicU8, AtomicU16, AtomicU32, AtomicUsize, Ordering::*,
};

// A message is [source bit, command, note/controller, value]. Zero represents
// a slot that hasn't been published yet.
const KEY: u8 = 1;
const MOUSE: u8 = 2;
const MIDI: u8 = 4;
const NOTE: u8 = 0x90;
const CC: u8 = 0xb0;
const PANIC: [u8; 4] = [MIDI, CC, 120, 0];
const CAPACITY: usize = 512;

struct Queue {
    slots: [AtomicU32; CAPACITY],
    read: AtomicUsize,
    write: AtomicUsize,
    overflow: AtomicBool,
}

impl Queue {
    const fn new() -> Self {
        Self {
            slots: [const { AtomicU32::new(0) }; CAPACITY],
            read: AtomicUsize::new(0),
            write: AtomicUsize::new(0),
            overflow: AtomicBool::new(false),
        }
    }

    fn push(&self, message: [u8; 4]) {
        // Reserve a unique position before publishing the payload. Bound
        // contention retries too, since CoreMIDI uses a real-time thread.
        for _ in 0..8 {
            let oldest = self.read.load(SeqCst);
            let at = self.write.load(SeqCst);
            if at.wrapping_sub(oldest) >= CAPACITY {
                // The consumer may have advanced between our two loads.
                if oldest != self.read.load(SeqCst) {
                    continue;
                }
                break;
            }
            if self
                .write
                .compare_exchange(at, at.wrapping_add(1), SeqCst, SeqCst)
                .is_ok()
            {
                self.slots[at % CAPACITY].store(u32::from_be_bytes(message), SeqCst);
                return;
            }
        }
        // A lost key-up must never leave a string held indefinitely.
        self.overflow.store(true, SeqCst);
    }

    fn drain(&self, mut accept: impl FnMut([u8; 4])) {
        // Snapshot the end once. Producers can't extend this audio callback.
        let discard = self.overflow.swap(false, SeqCst);
        let end = self.write.load(SeqCst);
        let mut at = self.read.load(SeqCst);
        if discard {
            accept(PANIC);
        }
        while at != end {
            let word = self.slots[at % CAPACITY].swap(0, SeqCst);
            if word == 0 {
                // A producer was preempted after reservation. Never wait on
                // audio, and keep discarding stale attacks after overflow.
                if discard {
                    self.overflow.store(true, SeqCst);
                }
                break;
            }
            if !discard {
                accept(word.to_be_bytes());
            }
            at = at.wrapping_add(1);
        }
        self.read.store(at, SeqCst);
    }
}

// Only audio writes these snapshots. The view reads each independently.
struct Holds {
    notes: [AtomicU8; 128],
    pedals: [AtomicU16; 4], // CC64..67, one byte each for UI and MIDI
}

impl Holds {
    const fn new() -> Self {
        Self {
            notes: [const { AtomicU8::new(0) }; 128],
            pedals: [const { AtomicU16::new(0) }; 4],
        }
    }

    fn note(&self, source: u8, note: u8, velocity: u8, piano: &mut Piano) {
        let mask = &self.notes[note as usize];
        let before = mask.load(Relaxed);
        if velocity > 0 {
            mask.store(before | source, Relaxed);
            piano.note_on(note, velocity);
        } else if before & source != 0 {
            mask.store(before & !source, Relaxed);
            if before == source {
                piano.note_off(note);
            }
        }
    }

    fn pedal(&self, source: u8, cc: u8, value: u8, piano: &mut Piano) {
        let pedal = &self.pedals[(cc - 64) as usize];
        let mut values = pedal.load(Relaxed).to_ne_bytes();
        values[usize::from(source == MIDI)] = value;
        pedal.store(u16::from_ne_bytes(values), Relaxed);
        piano.pedal(cc, values[0].max(values[1]));
    }

    fn apply(&self, [source, command, number, value]: [u8; 4], piano: &mut Piano) {
        match (command, number) {
            (NOTE, LOW..=HIGH) => self.note(source, number, value, piano),
            (CC, 64 | 66 | 67) => self.pedal(source, number, value, piano),
            (CC, 120) => {
                for mask in &self.notes {
                    mask.store(0, Relaxed);
                }
                for pedal in &self.pedals {
                    pedal.store(0, Relaxed);
                }
                piano.silence();
            }
            (CC, 121) => {
                for cc in [64, 66, 67] {
                    self.pedal(source, cc, 0, piano);
                }
            }
            (CC, 123) => {
                for note in LOW..=HIGH {
                    self.note(source, note, 0, piano);
                }
            }
            _ => {}
        }
    }
}

static QUEUE: Queue = Queue::new();
static HOLDS: Holds = Holds::new();
static CURVE: AtomicI8 = AtomicI8::new(0);
static LAST_STRIKE: AtomicU8 = AtomicU8::new(0);

pub fn set_curve(percent: i8) {
    CURVE.store(percent.clamp(-100, 100), Relaxed);
}

pub fn last_strike() -> u8 {
    LAST_STRIKE.load(Relaxed)
}

// Negative settings give a quieter strike. Keep zero reserved for release
// and retain the full dynamic range even at the extremes of the knob.
pub fn velocity(raw: u8, percent: i8) -> u8 {
    if raw == 0 || percent == 0 {
        return raw;
    }
    let exponent = (-f32::from(percent) / 100.).exp2();
    (1. + 126. * (f32::from(raw - 1) / 126.).powf(exponent)).round() as u8
}

pub fn midi(status: u8, a: u8, b: u8) {
    match status & 0xf0 {
        0x80 => QUEUE.push([MIDI, NOTE, a, 0]),
        NOTE if (LOW..=HIGH).contains(&a) => {
            if b > 0 {
                LAST_STRIKE.store(b, Relaxed);
            }
            QUEUE.push([MIDI, NOTE, a, velocity(b, CURVE.load(Relaxed))]);
        }
        CC if matches!(a, 64 | 66 | 67 | 120 | 121 | 123) => QUEUE.push([MIDI, CC, a, b]),
        _ => {}
    }
}

pub fn key(note: u8, velocity: u8) {
    QUEUE.push([KEY, NOTE, note, velocity]);
}

pub fn mouse(note: u8, velocity: u8) {
    QUEUE.push([MOUSE, NOTE, note, velocity]);
}

pub fn pedal(cc: u8, value: u8) {
    QUEUE.push([KEY, CC, cc, value]);
}

pub fn panic_off() {
    QUEUE.push(PANIC);
}

pub fn held(note: u8) -> bool {
    HOLDS
        .notes
        .get(note as usize)
        .is_some_and(|v| v.load(Relaxed) != 0)
}

pub fn pedal_value(cc: u8) -> u8 {
    let Some(value) = HOLDS.pedals.get(cc.wrapping_sub(64) as usize) else {
        return 0;
    };
    let [ui, midi] = value.load(Relaxed).to_ne_bytes();
    ui.max(midi)
}

pub fn drain(piano: &mut Piano) {
    QUEUE.drain(|message| HOLDS.apply(message, piano));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_are_monotone_and_preserve_releases_and_endpoints() {
        for curve in -100..=100 {
            assert_eq!(velocity(0, curve), 0);
            assert_eq!(velocity(1, curve), 1);
            assert_eq!(velocity(127, curve), 127);
            for v in 1..127 {
                assert_eq!(velocity(v, 0), v);
                assert!(velocity(v, curve) <= velocity(v + 1, curve));
                assert!(velocity(v, curve) >= 1);
            }
        }
        assert_eq!(velocity(64, -50), 48);
        assert!(velocity(64, 50) > 64);
    }

    #[test]
    fn holds_survive_another_sources_release_and_reset() {
        let mut p = Piano::new();
        key(60, 90);
        mouse(60, 100);
        midi(0x9e, 60, 110);
        pedal(64, 53);
        midi(0xb1, 64, 92);
        drain(&mut p);
        assert_eq!(pedal_value(64), 92);
        key(60, 0);
        midi(0xb0, 123, 0);
        midi(0xb0, 121, 0);
        drain(&mut p);
        assert!(held(60));
        assert_eq!(pedal_value(64), 53);
        mouse(60, 0);
        midi(0x90, 61, 80);
        midi(0x90, 61, 0);
        midi(0x92, 62, 70);
        midi(0x82, 62, 65);
        drain(&mut p);
        assert!(!held(60) && !held(61) && !held(62));
        key(65, 127);
        panic_off();
        drain(&mut p);
        assert!(!held(65));
        assert_eq!(pedal_value(64), 0);
        let mut frames = [[1.; 2]; 64];
        p.render(&mut frames);
        assert_eq!(frames, [[0.; 2]; 64]);
    }

    #[test]
    fn retriggers_and_sostenuto_edges_keep_their_order_across_wrap() {
        let queue = Queue::new();
        let strike = [KEY, NOTE, 60, 100];
        let events = [
            strike,
            [MIDI, CC, 66, 127],
            [KEY, NOTE, 60, 0],
            strike,
            [MIDI, CC, 66, 0],
        ];
        for _ in 0..CAPACITY {
            for event in events {
                queue.push(event);
            }
            let mut received = Vec::new();
            queue.drain(|event| received.push(event));
            assert_eq!(received, events);
        }
    }

    #[test]
    fn overflow_discards_in_flight_attacks_before_recovering() {
        let queue = Queue::new();
        let strike = [MOUSE, NOTE, 60, 80];
        queue.write.store(1, SeqCst); // producer paused just after reserving
        for _ in 1..CAPACITY {
            queue.push(strike);
        }
        queue.push([MOUSE, NOTE, 60, 0]);
        let mut received = Vec::new();
        queue.drain(|event| received.push(event));
        queue.slots[0].store(u32::from_be_bytes(strike), SeqCst);
        queue.drain(|event| received.push(event));
        queue.push(strike);
        queue.drain(|event| received.push(event));
        assert_eq!(received, [PANIC, PANIC, strike]);
    }
}
