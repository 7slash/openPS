//! WinMM input, available on every Windows version. The driver calls back on
//! its own thread, which only stamps the message and publishes it.

use std::ffi::c_void;
use std::ptr::null_mut;

type Handle = *mut c_void;

/// MIDIINCAPSW from mmeapi.h, which packs its structures to one byte.
#[repr(C, packed)]
struct Caps {
    maker: u16,
    product: u16,
    version: u32,
    name: [u16; 32],
    support: u32,
}

#[link(name = "winmm", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn midiInGetNumDevs() -> u32;
    fn midiInGetDevCapsW(id: usize, caps: *mut Caps, bytes: u32) -> u32;
    fn midiInOpen(handle: *mut Handle, id: u32, callback: usize, context: usize, flags: u32)
    -> u32;
    fn midiInStart(handle: Handle) -> u32;
    fn midiInReset(handle: Handle) -> u32;
    fn midiInClose(handle: Handle) -> u32;
}

unsafe extern "system" fn receive(_: Handle, message: u32, _: usize, data: usize, _: usize) {
    const MIM_DATA: u32 = 0x3c3;
    if message == MIM_DATA
        && let Some((status, a, b)) = decode(data as u32)
    {
        // WinMM's own time stamp has a resolution of 1 ms and an unrelated
        // epoch. The audio thread compares this one with the same counter.
        crate::input::midi_at(status, a, b, super::audio::host_clock().0);
    }
}

// The driver expands running status and passes SysEx separately.
fn decode(word: u32) -> Option<(u8, u8, u8)> {
    let [status, a, b, _] = word.to_le_bytes();
    (matches!(status >> 4, 8 | 9 | 11) && a < 128 && b < 128).then_some((status, a, b))
}

struct Input(Handle);

impl Input {
    fn open(id: u32) -> Option<Self> {
        const CALLBACK_FUNCTION: u32 = 0x30000;
        let mut handle: Handle = null_mut();
        // SAFETY: The callback is a static function that needs no context.
        // Drop closes the handle if the device refuses to start.
        unsafe {
            if midiInOpen(
                &mut handle,
                id,
                receive as *const () as usize,
                0,
                CALLBACK_FUNCTION,
            ) != 0
            {
                return None;
            }
            let input = Self(handle);
            (midiInStart(handle) == 0).then_some(input)
        }
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        // SAFETY: This is the only owner of the handle, on the UI thread.
        // Reset returns after the last callback, so Close cannot race it.
        unsafe {
            midiInReset(self.0);
            midiInClose(self.0);
        }
    }
}

type Name = [u16; 32];

fn devices() -> Vec<Name> {
    (0..midiInGetNumDevs())
        .map(|id| {
            let mut caps = Caps {
                maker: 0,
                product: 0,
                version: 0,
                name: [0; 32],
                support: 0,
            };
            // SAFETY: The buffer matches MIDIINCAPSW. A device removed since
            // the count was read reports an error and keeps its blank name.
            unsafe { midiInGetDevCapsW(id as usize, &mut caps, size_of::<Caps>() as u32) };
            caps.name
        })
        .collect()
}

pub struct Midi {
    names: Vec<Name>,
    inputs: Vec<Option<Input>>,
}

pub fn start() -> Result<Midi, String> {
    Ok(Midi {
        names: Vec::new(),
        inputs: Vec::new(),
    })
}

impl Midi {
    /// Poll from the UI thread at startup and periodically for hot-plugging.
    pub fn refresh(&mut self) -> usize {
        let names = devices();
        if names != self.names {
            // Device numbers shift when one disappears. Open them all again,
            // and release what an unplugged controller can no longer release.
            let connected = self.inputs.iter().any(Option::is_some);
            self.inputs.clear();
            if connected {
                for cc in [64, 66, 67, 123] {
                    crate::input::midi(0xb0, cc, 0);
                }
            }
            self.inputs.resize_with(names.len(), || None);
            self.names = names;
        }
        // Another program may hold a port exclusively. Keep trying.
        for (id, input) in self.inputs.iter_mut().enumerate() {
            if input.is_none() {
                *input = Input::open(id as u32);
            }
        }
        self.inputs.iter().flatten().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_channels_and_pedal_values_and_ignores_everything_else() {
        assert_eq!(size_of::<Caps>(), 76);
        assert_eq!(decode(0x005c_3c9f), Some((0x9f, 60, 92)));
        assert_eq!(decode(0x0041_40b4), Some((0xb4, 64, 65)));
        assert_eq!(decode(0x0000_3c9f), Some((0x9f, 60, 0)));
        assert_eq!(decode(0x0034_4383), Some((0x83, 67, 52)));
        for other in [0xf8, 0xfe, 0x0000_40e0, 0x0000_05c0, 0x0080_3c90] {
            assert_eq!(decode(other), None);
        }
    }
}
