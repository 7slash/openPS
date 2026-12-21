//! CoreMIDI input on macOS 11+. Only the OS boundary needs unsafe Rust.
//! The high-priority receive thread borrows the event list for one callback
//! and never accesses the UI thread's connection state.

use std::ffi::{c_char, c_void};
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

type CFString = *const c_void;
type Notify = unsafe extern "C" fn(*const c_void, *mut c_void);

// Signatures from CoreFoundation/CFString.h and CoreMIDI/MIDIServices.h.
// MIDIObjectRef and its client, port and endpoint aliases are UInt32.
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(alloc: *const c_void, s: *const c_char, encoding: u32)
    -> CFString;
    fn CFRelease(object: *const c_void);
}

#[link(name = "CoreMIDI", kind = "framework")]
unsafe extern "C" {
    static kMIDIPropertyOffline: CFString;
    fn MIDIClientCreate(
        name: CFString,
        notify: Option<Notify>,
        context: *mut c_void,
        client: *mut u32,
    ) -> i32;
    fn MIDIInputPortCreateWithProtocol(
        client: u32,
        name: CFString,
        protocol: i32,
        port: *mut u32,
        block: *const ReceiveBlock,
    ) -> i32;
    fn MIDIGetNumberOfSources() -> usize;
    fn MIDIGetSource(index: usize) -> u32;
    fn MIDIObjectGetIntegerProperty(object: u32, key: CFString, value: *mut i32) -> i32;
    fn MIDIPortConnectSource(port: u32, source: u32, context: *mut c_void) -> i32;
    fn MIDIPortDisconnectSource(port: u32, source: u32) -> i32;
    fn MIDIPortDispose(port: u32) -> i32;
}

// The nondeprecated input API requires a C block, not a function pointer.
// A capture-free global block needs no copy/dispose helpers or signature.
// https://clang.llvm.org/docs/Block-ABI-Apple.html
unsafe extern "C" {
    static _NSConcreteGlobalBlock: [*mut c_void; 32];
}

#[repr(C)]
struct ReceiveBlock {
    isa: *const [*mut c_void; 32],
    flags: i32,
    reserved: i32,
    invoke: unsafe extern "C" fn(*const ReceiveBlock, *const u32, *mut c_void),
    descriptor: &'static [usize; 2],
}

// SAFETY: The only instance is immutable and points to the system's global
// block class. Both the descriptor and callback live for the entire process.
unsafe impl Sync for ReceiveBlock {}

static RECEIVER: ReceiveBlock = ReceiveBlock {
    isa: &raw const _NSConcreteGlobalBlock,
    flags: 1 << 28, // BLOCK_IS_GLOBAL
    reserved: 0,
    invoke: receive,
    descriptor: &[0, size_of::<ReceiveBlock>()],
};

unsafe extern "C" fn receive(_: *const ReceiveBlock, list: *const u32, _: *mut c_void) {
    // SAFETY: CoreMIDI supplies a valid, nonnull MIDIEventList for this call.
    // MIDIServices.h packs it on 4-byte boundaries. After protocol and
    // packet count, each packet has two timestamp words, wordCount, then
    // exactly that many native-endian words (MIDIEventPacketNext).
    unsafe {
        let mut packet = list.add(2);
        for _ in 0..*list.add(1) {
            let count = *packet.add(2) as usize;
            let words = packet.add(3);
            // MIDITimeStamp is a UInt64, only 4-byte aligned here.
            let stamp = packet.cast::<u64>().read_unaligned();
            decode(std::slice::from_raw_parts(words, count), |status, a, b| {
                crate::input::midi_at(status, a, b, stamp)
            });
            packet = words.add(count);
        }
    }
}

fn decode(mut words: &[u32], mut send: impl FnMut(u8, u8, u8)) {
    // MIDIMessages.h gives lengths in 32-bit words for all UMP types,
    // including reserved ones. Never treat a SysEx payload as a note.
    const LENGTHS: [usize; 16] = [1, 1, 1, 2, 2, 4, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4];
    while let Some(&word) = words.first() {
        let kind = (word >> 28) as usize;
        let Some(rest) = words.get(LENGTHS[kind]..) else {
            return;
        };
        if kind == 2 {
            let [_, status, a, b] = word.to_be_bytes();
            if matches!(status >> 4, 8 | 9 | 11) && a < 128 && b < 128 {
                // Preserve a zero-velocity Note On so input can distinguish
                // it from an explicit Note Off with release velocity zero.
                send(status, a, b);
            }
        }
        words = rest;
    }
}

pub struct Midi {
    port: u32,
    sources: Vec<u32>,
}

pub fn start() -> Result<Midi, String> {
    // MIDIClientDispose's documentation advises keeping the last client
    // alive until process exit. The individual input port is owned by Midi.
    static CLIENT: OnceLock<Result<u32, i32>> = OnceLock::new();
    const UTF8: u32 = 0x0800_0100;
    const MIDI_1: i32 = 1; // CoreMIDI converts other protocols automatically.
    let mut port = 0;
    // SAFETY: The C string is terminated, both output pointers are writable,
    // and the block outlives any port. Release our CF name on every path.
    let status = unsafe {
        let name = CFStringCreateWithCString(null(), c"openPS".as_ptr(), UTF8);
        if name.is_null() {
            return Err("Could not create MIDI client name".into());
        }
        let client = CLIENT.get_or_init(|| {
            let mut id = 0;
            match MIDIClientCreate(name, None, null_mut(), &mut id) {
                0 => Ok(id),
                error => Err(error),
            }
        });
        let status = match *client {
            Ok(id) => MIDIInputPortCreateWithProtocol(id, name, MIDI_1, &mut port, &RECEIVER),
            Err(error) => error,
        };
        CFRelease(name);
        status
    };
    if status != 0 {
        return Err(format!("CoreMIDI input failed (OSStatus {status})"));
    }
    Ok(Midi {
        port,
        sources: Vec::new(),
    })
}

impl Midi {
    /// Poll from the UI thread at startup and periodically for hot-plugging.
    pub fn refresh(&mut self) -> usize {
        // SAFETY: self owns a live input port. Endpoint IDs are opaque
        // numbers, so disappearing devices cause an OSStatus error. No
        // borrowed context is installed, even if the port outlives this call.
        unsafe {
            let mut online = Vec::new();
            for index in 0..MIDIGetNumberOfSources() {
                let source = MIDIGetSource(index);
                let mut offline = 0;
                if source != 0
                    && (MIDIObjectGetIntegerProperty(source, kMIDIPropertyOffline, &mut offline)
                        != 0
                        || offline == 0)
                {
                    online.push(source);
                }
            }
            let old_count = self.sources.len();
            self.sources.retain(|&source| {
                if online.contains(&source) {
                    true
                } else {
                    MIDIPortDisconnectSource(self.port, source);
                    false
                }
            });
            if self.sources.len() < old_count {
                // Unplugged controllers can't send releases. All devices
                // and channels share one piano, so reset all MIDI holds.
                for cc in [64, 66, 67, 123] {
                    crate::input::midi(0xb0, cc, 0);
                }
            }
            for source in online {
                if !self.sources.contains(&source)
                    && MIDIPortConnectSource(self.port, source, null_mut()) == 0
                {
                    self.sources.push(source);
                }
            }
        }
        self.sources.len()
    }
}

impl Drop for Midi {
    fn drop(&mut self) {
        // SAFETY: This is the sole owner. No in-flight callback borrows self.
        unsafe { MIDIPortDispose(self.port) };
    }
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn preserves_channels_and_pedal_values_and_skips_payloads() {
        let words = [
            0x229f_3c5c,
            0x30ab_1234,
            0x2090_3c40,
            0x20b4_4041,
            0x209f_3c00,
            0x2083_4334,
            0x2090_8091,
            0x5000_0000,
            0x2090_3c40,
        ];
        let mut events = Vec::new();
        decode(&words, |s, a, b| events.push((s, a, b)));
        assert_eq!(
            events,
            [
                (0x9f, 60, 92),
                (0xb4, 64, 65),
                (0x9f, 60, 0),
                (0x83, 67, 52)
            ]
        );
    }
}
