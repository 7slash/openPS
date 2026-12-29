//! A decaying string spends most of its life below the smallest normal f32.
//! Intel and AMD cores take a slow microcode path for every such operand,
//! which costs this model up to five times its normal render time.

/// Treat subnormals as zero on the calling thread (MXCSR FTZ and DAZ). The
/// values lost are more than 700 dB below full scale.
pub fn flush_subnormals() {
    const DEFAULT: u32 = 0x1f80; // round to nearest, all exceptions masked
    let control: u32 = DEFAULT | 0x8000 | 0x0040;
    // SAFETY: SSE is part of every x86_64 target. The instruction reads one
    // aligned u32 and only changes this thread's floating-point mode.
    unsafe {
        std::arch::asm!("ldmxcsr [{}]", in(reg) &control, options(nostack, readonly));
    }
}
