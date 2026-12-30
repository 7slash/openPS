//! WASAPI shared mode on the default output. Windows mixes and converts to
//! the device format. We never change the user's hardware settings.

use std::ffi::c_void;
use std::ptr::{NonNull, null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::thread::{self, JoinHandle};
use std::time::Duration;

type Frame = [f32; 2];
type Ptr = *mut c_void;

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(frequency: *mut i64) -> i32;
    fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> Ptr;
    fn WaitForSingleObject(handle: Ptr, ms: u32) -> u32;
    fn CloseHandle(handle: Ptr) -> i32;
}

#[link(name = "ole32", kind = "raw-dylib")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *const c_void, model: u32) -> i32;
    safe fn CoUninitialize();
    fn CoCreateInstance(
        class: *const Guid,
        outer: Ptr,
        context: u32,
        interface: *const Guid,
        object: *mut Ptr,
    ) -> i32;
    fn CoTaskMemFree(memory: *mut c_void);
}

#[link(name = "avrt", kind = "raw-dylib")]
unsafe extern "system" {
    fn AvSetMmThreadCharacteristicsW(task: *const u16, index: *mut u32) -> Ptr;
}

/// Performance counter ticks and the length of one tick in audio frames.
/// MIDI input stamps its events with the same clock.
pub(super) fn host_clock() -> (u64, f64) {
    let (mut now, mut frequency) = (0, 1);
    // SAFETY: Both calls only write the supplied integer and cannot fail on
    // any Windows version that runs this program.
    unsafe {
        QueryPerformanceCounter(&mut now);
        QueryPerformanceFrequency(&mut frequency);
    }
    (now as u64, openps::RATE as f64 / frequency as f64)
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const ENUMERATOR: Guid = Guid(
    0xbcde0395,
    0xe52f,
    0x467c,
    [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e],
);
const IMM_DEVICE_ENUMERATOR: Guid = Guid(
    0xa95664d2,
    0x9614,
    0x4f35,
    [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6],
);
const IAUDIO_CLIENT: Guid = Guid(
    0x1cb9ad4c,
    0xdbfa,
    0x4c32,
    [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2],
);
const IAUDIO_RENDER_CLIENT: Guid = Guid(
    0xf294acfc,
    0x3146,
    0x4483,
    [0xa7, 0xbf, 0xad, 0xdc, 0xa7, 0xc2, 0x60, 0xe2],
);

/// WAVEFORMATEX from mmreg.h, packed to one byte.
#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    bytes_per_frame: u16,
    bits: u16,
    extra: u16,
}

/// One owned COM reference.
struct Com(NonNull<c_void>);

// Each use names the method's slot in the interface's virtual table, as
// declared in mmdeviceapi.h and audioclient.h, and its exact signature.
macro_rules! call {
    ($object:expr, $slot:expr $(, $kind:ty => $value:expr)* $(,)?) => {{
        let this = $object.0.as_ptr();
        let method = *(*this.cast::<*const *const c_void>()).add($slot);
        std::mem::transmute::<
            *const c_void,
            unsafe extern "system" fn(Ptr $(, $kind)*) -> i32,
        >(method)(this $(, $value)*)
    }};
}

impl Com {
    /// Take the reference returned through an out-parameter.
    fn take(status: i32, object: Ptr) -> Result<Self, i32> {
        check(status)?;
        NonNull::new(object).map(Self).ok_or(-1)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: IUnknown::Release is slot 2 of every interface.
        unsafe { call!(self, 2) };
    }
}

fn check(status: i32) -> Result<(), i32> {
    if status < 0 { Err(status) } else { Ok(()) }
}

/// The current default output and a fingerprint of its system-wide name.
fn default_device() -> Result<(Com, u64), i32> {
    const ALL_CONTEXTS: u32 = 23;
    // SAFETY: Runs on threads that initialized COM. Every out-parameter
    // outlives its call, and the returned name is freed after the last read.
    unsafe {
        let mut object = null_mut();
        let status = CoCreateInstance(
            &ENUMERATOR,
            null_mut(),
            ALL_CONTEXTS,
            &IMM_DEVICE_ENUMERATOR,
            &mut object,
        );
        let enumerator = Com::take(status, object)?;
        let mut object = null_mut();
        // eRender, eConsole
        let status = call!(enumerator, 4, u32 => 0, u32 => 0, *mut Ptr => &mut object);
        let device = Com::take(status, object)?;
        let mut name: *mut u16 = null_mut();
        check(call!(device, 5, *mut *mut u16 => &mut name))?;
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let mut at = name;
        while !at.is_null() && *at != 0 {
            hash = (hash ^ u64::from(*at)).wrapping_mul(0x0100_0000_01b3);
            at = at.add(1);
        }
        CoTaskMemFree(name.cast());
        Ok((device, hash))
    }
}

struct Event(Ptr);

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: created by open() and closed once, after its stream.
        unsafe { CloseHandle(self.0) };
    }
}

// Fields drop in order: buffers first, then the client, then its event.
struct Stream {
    buffers: Com,
    client: Com,
    ready: Event,
    capacity: u32,
    device: u64,
}

impl Stream {
    fn open() -> Result<Self, i32> {
        const EVENT_DRIVEN: u32 = 0x0004_0000;
        const CONVERT: u32 = 0x8000_0000 | 0x0800_0000; // with the good resampler
        let format = Format {
            tag: 3, // WAVE_FORMAT_IEEE_FLOAT
            channels: 2,
            rate: openps::RATE as u32,
            bytes_per_second: (openps::RATE * size_of::<Frame>()) as u32,
            bytes_per_frame: size_of::<Frame>() as u16,
            bits: 32,
            extra: 0,
        };
        let (device, id) = default_device()?;
        // SAFETY: Signatures follow the SDK headers. All pointers stay valid
        // for the synchronous calls. The event outlives the client.
        unsafe {
            let mut object = null_mut();
            let status = call!(device, 3, *const Guid => &IAUDIO_CLIENT, u32 => 23,
                *const c_void => null(), *mut Ptr => &mut object);
            let client = Com::take(status, object)?;
            // A zero duration asks for the smallest glitch-free buffer.
            check(
                call!(client, 3, u32 => 0, u32 => EVENT_DRIVEN | CONVERT, i64 => 0, i64 => 0,
                *const Format => &format, *const Guid => null()),
            )?;
            let handle = CreateEventW(null(), 0, 0, null());
            if handle.is_null() {
                return Err(-1);
            }
            let ready = Event(handle);
            check(call!(client, 13, Ptr => ready.0))?;
            let mut capacity = 0;
            check(call!(client, 4, *mut u32 => &mut capacity))?;
            let mut object = null_mut();
            let status = call!(client, 14, *const Guid => &IAUDIO_RENDER_CLIENT,
                *mut Ptr => &mut object);
            let buffers = Com::take(status, object)?;
            Ok(Self {
                buffers,
                client,
                ready,
                capacity,
                device: id,
            })
        }
    }

    /// Top up the device buffer.
    fn fill(&self, render: &mut impl FnMut(&mut [Frame])) -> Result<(), i32> {
        // SAFETY: GetBuffer lends exclusive storage for exactly the requested
        // frames until ReleaseBuffer. Initialize it before making a slice.
        unsafe {
            let mut queued = 0;
            check(call!(self.client, 6, *mut u32 => &mut queued))?;
            let free = self.capacity.saturating_sub(queued);
            if free == 0 {
                return Ok(());
            }
            let mut data: *mut Frame = null_mut();
            check(call!(self.buffers, 3, u32 => free, *mut *mut Frame => &mut data))?;
            if data.is_null() || !data.is_aligned() {
                return Err(-1);
            }
            data.write_bytes(0, free as usize);
            render(std::slice::from_raw_parts_mut(data, free as usize));
            check(call!(self.buffers, 4, u32 => free, u32 => 0))
        }
    }

    /// Play until stopped, unplugged or no longer the default output.
    fn play(&self, shared: &Shared, render: &mut impl FnMut(&mut [Frame])) -> Result<(), i32> {
        self.fill(render)?;
        // SAFETY: Start and Stop take no arguments. The event is live.
        unsafe {
            check(call!(self.client, 10))?;
            while !shared.stop.load(Acquire) {
                let default = shared.default.load(Acquire);
                if default != 0 && default != self.device {
                    break;
                }
                WaitForSingleObject(self.ready.0, 200);
                self.fill(render)?;
            }
            check(call!(self.client, 11))
        }
    }
}

struct Shared {
    stop: AtomicBool,
    default: AtomicU64, // zero while unknown
}

struct Apartment(bool);

impl Apartment {
    fn new() -> Self {
        // SAFETY: Multithreaded COM on a thread we own, balanced by Drop.
        Self(unsafe { CoInitializeEx(null(), 0) } >= 0)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            CoUninitialize();
        }
    }
}

fn run(shared: &Shared, mut render: impl FnMut(&mut [Frame])) {
    let _com = Apartment::new();
    #[cfg(target_arch = "x86_64")]
    crate::fpu::flush_subnormals();
    let task: Vec<u16> = "Pro Audio\0".encode_utf16().collect();
    // SAFETY: The name is terminated. The class ends with the thread.
    unsafe { AvSetMmThreadCharacteristicsW(task.as_ptr(), &mut 0) };
    let mut unheard = [[0.; 2]; openps::RATE / 100];
    while !shared.stop.load(Acquire) {
        // Any error means the device went away or isn't there yet.
        if Stream::open()
            .and_then(|stream| stream.play(shared, &mut render))
            .is_err()
        {
            // Without an output the keys, player and recorder keep time.
            for _ in 0..50 {
                if shared.stop.load(Acquire) {
                    break;
                }
                render(&mut unheard);
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

// Asking for the default device can take milliseconds. Keep it off the
// audio thread, which only compares two numbers.
fn watch(shared: &Shared) {
    let _com = Apartment::new();
    while !shared.stop.load(Acquire) {
        shared
            .default
            .store(default_device().map_or(0, |(_, id)| id), Release);
        thread::park_timeout(Duration::from_secs(1));
    }
}

#[must_use = "dropping the output stops playback"]
pub struct Audio {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.shared.stop.store(true, Release);
        for thread in self.threads.drain(..) {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

/// Render 48 kHz stereo in device-sized blocks. The closure must be real-time
/// safe. It keeps running at the same pace when there is no audio device.
pub fn start(render: impl FnMut(&mut [[f32; 2]]) + Send + 'static) -> Result<Audio, String> {
    let shared = Arc::new(Shared {
        stop: AtomicBool::new(false),
        default: AtomicU64::new(0),
    });
    let mut audio = Audio {
        shared: shared.clone(),
        threads: Vec::new(),
    };
    let watched = shared.clone();
    for (name, body) in [
        (
            "openPS audio",
            Box::new(move || run(&shared, render)) as Box<dyn FnOnce() + Send>,
        ),
        ("openPS devices", Box::new(move || watch(&watched))),
    ] {
        let thread = thread::Builder::new()
            .name(name.into())
            .spawn(body)
            .map_err(|e| format!("Could not start {name}: {e}"))?;
        audio.threads.push(thread);
    }
    Ok(audio)
}
