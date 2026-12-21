//! Small original performance for comparing successive model changes.
//! The performance uses the same dry default settings as the app.
use openps::{Piano, RATE};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub fn demo(path: &Path) -> io::Result<()> {
    const BEAT: usize = RATE * 3 / 8;
    const FRAMES: usize = BEAT * 40;
    const BYTES: u32 = (FRAMES * 4) as u32;
    let mut file = BufWriter::new(File::create(path)?);
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + BYTES).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&(RATE as u32).to_le_bytes())?;
    file.write_all(&(RATE as u32 * 4).to_le_bytes())?;
    file.write_all(&4u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&BYTES.to_le_bytes())?;
    let mut piano = Piano::new();
    piano.configure(crate::standalone_settings());
    let mut buf = vec![[0.; 2]; BEAT];
    let sequence: [&[(u8, u8)]; 32] = [
        &[(38, 78), (57, 64)],
        &[(64, 72)],
        &[(65, 80)],
        &[(69, 83)],
        &[(76, 88)],
        &[(74, 79)],
        &[(57, 62), (65, 68), (72, 75)],
        &[(69, 65)],
        &[(34, 84), (53, 63), (62, 69)],
        &[(60, 59)],
        &[(65, 73), (69, 82)],
        &[(72, 69)],
        &[(77, 93)],
        &[(76, 74)],
        &[(69, 63), (74, 82)],
        &[],
        &[(41, 81), (57, 75), (64, 80)],
        &[(60, 64)],
        &[(67, 71)],
        &[(69, 82)],
        &[(72, 84), (76, 92)],
        &[(79, 88)],
        &[(69, 77), (77, 84)],
        &[(76, 70)],
        &[(36, 70), (55, 54), (64, 66), (74, 77)],
        &[(60, 51)],
        &[(67, 72)],
        &[(64, 60)],
        &[(38, 66), (50, 48), (57, 57), (65, 58), (69, 62), (76, 54)],
        &[],
        &[],
        &[],
    ];
    for beat in 0..40 {
        if [0, 8, 16, 24, 28, 34].contains(&beat) {
            piano.pedal(64, 0);
        }
        if let Some(notes) = sequence.get(beat) {
            for &(note, vel) in *notes {
                piano.note_on(note, vel);
            }
        }
        piano.render(&mut buf[..BEAT / 8]);
        if beat < 32 {
            piano.pedal(64, 127);
        }
        piano.render(&mut buf[BEAT / 8..]);
        if let Some(notes) = sequence.get(beat) {
            for &(note, _) in *notes {
                piano.note_off(note);
            }
        }
        for frame in &buf {
            for sample in frame {
                file.write_all(&((sample * 32767.).round() as i16).to_le_bytes())?;
            }
        }
    }
    file.flush()
}
