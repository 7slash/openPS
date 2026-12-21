//! Stereo integer PCM at the simulation rate. Offline scores use 16 bits.
//! A live take keeps 24 bits so quiet tails survive later level matching.
#![forbid(unsafe_code)]

use openps::RATE;
use std::io::{self, Write};

pub const fn max_frames(bits: u16) -> usize {
    // The RIFF length includes everything except its first eight bytes.
    let overhead = if bits == 16 { 36 } else { 60 };
    (u32::MAX as usize - overhead) / (bits as usize / 4)
}

pub fn header(out: &mut impl Write, frames: usize, bits: u16) -> io::Result<()> {
    if !matches!(bits, 16 | 24) || frames > max_frames(bits) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid WAV format or length",
        ));
    }
    let align = 2 * (bits / 8);
    let bytes = frames as u32 * u32::from(align);
    let (format, size) = if bits == 16 {
        (1u16, 16u32)
    } else {
        (0xfffe, 40)
    };
    out.write_all(b"RIFF")?;
    out.write_all(&(20 + size + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&size.to_le_bytes())?;
    out.write_all(&format.to_le_bytes())?;
    out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&(RATE as u32).to_le_bytes())?;
    out.write_all(&(RATE as u32 * u32::from(align)).to_le_bytes())?;
    out.write_all(&align.to_le_bytes())?;
    out.write_all(&bits.to_le_bytes())?;
    if bits == 24 {
        // WAVEFORMATEXTENSIBLE, front left/right, KSDATAFORMAT_SUBTYPE_PCM.
        out.write_all(&22u16.to_le_bytes())?;
        out.write_all(&bits.to_le_bytes())?;
        out.write_all(&3u32.to_le_bytes())?;
        out.write_all(&[1, 0, 0, 0, 0, 0, 16, 0, 128, 0, 0, 170, 0, 56, 155, 113])?;
    }
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riff_lengths_include_the_format_chunk_and_never_wrap() {
        for (bits, header_len) in [(16, 44), (24, 68)] {
            for n in [0, 1, RATE, max_frames(bits)] {
                let mut b = vec![];
                header(&mut b, n, bits).unwrap();
                assert_eq!(b.len(), header_len);
                let read = |at| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize;
                let data = n * (bits / 8) as usize * 2;
                assert_eq!(read(4), header_len - 8 + data);
                assert_eq!(read(header_len - 4), data);
            }
            assert!(header(&mut vec![], max_frames(bits) + 1, bits).is_err());
        }
    }
}
