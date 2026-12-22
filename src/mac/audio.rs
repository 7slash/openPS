//! AudioToolbox's default output unit. The system owns the audio thread and
//! handles device conversion. We never change the user's hardware settings.

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

type Frame = [f32; 2];
type Render = Box<dyn FnMut(&mut [Frame]) + Send>;
type Unit = *mut c_void;

// C layouts and IDs from the macOS SDK's AudioComponent.h, AUComponent.h,
// AudioUnitProperties.h and CoreAudioBaseTypes.h.
#[repr(C)]
struct Component {
    kind: u32,
    subtype: u32,
    vendor: u32,
    flags: u32,
    mask: u32,
}

#[repr(C)]
struct Stream {
    rate: f64,
    format: u32,
    flags: u32,
    bytes_per_packet: u32,
    frames_per_packet: u32,
    bytes_per_frame: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}

#[repr(C)]
struct Buffer {
    channels: u32,
    bytes: u32,
    data: *mut Frame,
}

#[repr(C)]
struct BufferList {
    count: u32,
    first: Buffer,
}

#[repr(C)]
struct Callback {
    function: unsafe extern "C" fn(
        *mut Context,
        *mut u32,
        *const c_void,
        u32,
        u32,
        *mut BufferList,
    ) -> i32,
    context: *mut Context,
}

// CoreAudio/HostTime.h uses the same clock as CoreMIDI. A Rust Instant
// has no public mapping to its ticks. These two real-time-safe queries
// take no pointers and have no caller preconditions.
#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    safe fn AudioGetCurrentHostTime() -> u64;
    safe fn AudioGetHostClockFrequency() -> f64;
}

pub(super) fn host_clock() -> (u64, f64) {
    (
        AudioGetCurrentHostTime(),
        openps::RATE as f64 / AudioGetHostClockFrequency(),
    )
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioComponentFindNext(previous: Unit, description: *const Component) -> Unit;
    fn AudioComponentInstanceNew(component: Unit, unit: *mut Unit) -> i32;
    fn AudioComponentInstanceDispose(unit: Unit) -> i32;
    fn AudioUnitSetProperty(
        unit: Unit,
        id: u32,
        scope: u32,
        bus: u32,
        data: *const c_void,
        bytes: u32,
    ) -> i32;
    fn AudioUnitInitialize(unit: Unit) -> i32;
    fn AudioUnitUninitialize(unit: Unit) -> i32;
    fn AudioOutputUnitStart(unit: Unit) -> i32;
    fn AudioOutputUnitStop(unit: Unit) -> i32;
}

struct Context {
    busy: AtomicBool,
    render: UnsafeCell<Render>,
}

unsafe extern "C" fn fill(
    context: *mut Context,
    _flags: *mut u32,
    _timestamp: *const c_void,
    _bus: u32,
    frames: u32,
    buffers: *mut BufferList,
) -> i32 {
    const PARAM_ERROR: i32 = -50;
    if frames == 0 {
        return 0;
    }
    // SAFETY: The output unit supplies a buffer list for this call, and
    // preserves our context pointer until disposal. Neither pointer escapes.
    let (Some(list), Some(state)) = (unsafe { buffers.as_ref() }, unsafe { context.as_ref() })
    else {
        return PARAM_ERROR;
    };
    let buffer = &list.first;
    let len = frames as usize;
    if list.count != 1
        || buffer.channels != 2
        || buffer.data.is_null()
        || !buffer.data.is_aligned()
        || len > buffer.bytes as usize / size_of::<Frame>()
    {
        return PARAM_ERROR;
    }

    // SAFETY: Core Audio lends us exclusive writable storage for this slice.
    // Initialize the checked extent before exposing it to safe Rust.
    let output = unsafe {
        buffer.data.write_bytes(0, len);
        std::slice::from_raw_parts_mut(buffer.data, len)
    };
    // Never wait on the audio thread. An overlapping call gets silence.
    if !state.busy.swap(true, Ordering::Acquire) {
        // SAFETY: Only the caller that changed false to true can access the
        // Send closure. Release publishes its mutations to the next caller.
        let render = unsafe { &mut *state.render.get() };
        render(output);
        state.busy.store(false, Ordering::Release);
    }
    0
}

#[must_use = "dropping the audio unit stops playback"]
pub struct Audio {
    unit: Unit,
    context: *mut Context,
    initialized: bool,
}

impl Drop for Audio {
    fn drop(&mut self) {
        // SAFETY: We own the instance and the stable allocation from open().
        // Stop and dispose before reclaiming it. If disposal fails, retain
        // the allocation since the system could still hold a callback.
        unsafe {
            if self.initialized {
                AudioOutputUnitStop(self.unit);
                AudioUnitUninitialize(self.unit);
            }
            if AudioComponentInstanceDispose(self.unit) == 0 {
                drop(Box::from_raw(self.context));
            }
        }
    }
}

fn check(status: i32, operation: &str) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!(
            "Core Audio could not {operation} (OSStatus {status})"
        ))
    }
}

fn open(render: Render) -> Result<Audio, String> {
    const INPUT: u32 = 1;
    const STREAM_FORMAT: u32 = 8;
    const SET_RENDER_CALLBACK: u32 = 23;
    let description = Component {
        kind: u32::from_be_bytes(*b"auou"),
        subtype: u32::from_be_bytes(*b"def "),
        vendor: u32::from_be_bytes(*b"appl"),
        flags: 0,
        mask: 0,
    };
    let format = Stream {
        rate: 48_000.0,
        format: u32::from_be_bytes(*b"lpcm"),
        flags: 1 | 8, // float, packed, native little endian, interleaved
        bytes_per_packet: size_of::<Frame>() as u32,
        frames_per_packet: 1,
        bytes_per_frame: size_of::<Frame>() as u32,
        channels: 2,
        bits: 32,
        reserved: 0,
    };
    let mut unit = ptr::null_mut();
    // SAFETY: A null search cursor starts enumeration. The descriptor and
    // out-parameter stay live throughout these synchronous calls.
    unsafe {
        let component = AudioComponentFindNext(ptr::null_mut(), &description);
        if component.is_null() {
            return Err("Core Audio default output unit unavailable".into());
        }
        check(
            AudioComponentInstanceNew(component, &mut unit),
            "create output",
        )?;
    }
    let mut audio = Audio {
        unit,
        context: Box::into_raw(Box::new(Context {
            busy: AtomicBool::new(false),
            render: UnsafeCell::new(render),
        })),
        initialized: false,
    };
    let callback = Callback {
        function: fill,
        context: audio.context,
    };
    // SAFETY: Property values are copied from the matching C structs before
    // initialization. Audio keeps the callback context alive on all paths.
    unsafe {
        check(
            AudioUnitSetProperty(
                unit,
                STREAM_FORMAT,
                INPUT,
                0,
                (&raw const format).cast(),
                size_of::<Stream>() as u32,
            ),
            "set stereo format",
        )?;
        check(
            AudioUnitSetProperty(
                unit,
                SET_RENDER_CALLBACK,
                INPUT,
                0,
                (&raw const callback).cast(),
                size_of::<Callback>() as u32,
            ),
            "install render callback",
        )?;
        check(AudioUnitInitialize(unit), "initialize output")?;
    }
    audio.initialized = true;
    Ok(audio)
}

/// Render 48 kHz stereo in device-sized blocks. The closure must be real-time
/// safe and must not panic across the C callback boundary.
pub fn start(render: impl FnMut(&mut [[f32; 2]]) + Send + 'static) -> Result<Audio, String> {
    let audio = open(Box::new(render))?;
    // SAFETY: open initialized this instance and installed a live callback.
    check(unsafe { AudioOutputUnitStart(audio.unit) }, "start output")?;
    Ok(audio)
}

/// Single-owner mailbox between the UI and render thread. Swapping in a
/// prebuilt playback state returns any superseded state to the caller.
pub(super) struct Slot<T: Send>(std::sync::atomic::AtomicPtr<T>);

impl<T: Send> Slot<T> {
    pub fn new() -> Self {
        Self(std::sync::atomic::AtomicPtr::new(ptr::null_mut()))
    }

    pub fn swap(&self, next: Option<Box<T>>) -> Option<Box<T>> {
        let old = self.0.swap(
            next.map_or(ptr::null_mut(), Box::into_raw),
            Ordering::AcqRel,
        );
        if old.is_null() {
            return None;
        }
        // SAFETY: Only this method publishes pointers, each from a unique
        // Box. Only the swap removing it can reclaim it. No borrowed pointer
        // ever escapes, and T can be transferred between threads.
        Some(unsafe { Box::from_raw(old) })
    }

    pub fn empty(&self) -> bool {
        self.0.load(Ordering::Acquire).is_null()
    }
}
impl<T: Send> Drop for Slot<T> {
    fn drop(&mut self) {
        self.swap(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_mailbox_transfers_ownership_and_reclaims_pending_values() {
        use std::sync::Arc;
        let value = Arc::new(());
        let slot = Slot::new();
        assert!(slot.swap(Some(Box::new(value.clone()))).is_none());
        let old = std::thread::scope(|scope| {
            scope
                .spawn(|| slot.swap(Some(Box::new(value.clone()))))
                .join()
                .unwrap()
        });
        assert!(Arc::ptr_eq(&value, &old.unwrap()));
        assert_eq!(Arc::strong_count(&value), 2);
        drop(slot);
        assert_eq!(Arc::strong_count(&value), 1);
    }

    #[test]
    fn renders_only_requested_frames_and_rejects_short_buffers() {
        let mut data = [[-1.0; 2]; 4];
        let mut list = BufferList {
            count: 1,
            first: Buffer {
                channels: 2,
                bytes: 32,
                data: data.as_mut_ptr(),
            },
        };
        let mut context = Context {
            busy: AtomicBool::new(false),
            render: UnsafeCell::new(Box::new(|out| out.fill([0.25, 0.75]))),
        };
        // SAFETY: The context, list and backing frames outlive both calls.
        let mut call =
            |n| unsafe { fill(&mut context, ptr::null_mut(), ptr::null(), 0, n, &mut list) };
        assert_eq!(call(3), 0);
        assert_ne!(call(5), 0);
        assert_eq!(data[..3], [[0.25, 0.75]; 3]);
        assert_eq!(data[3], [-1.0; 2]);
    }
}
