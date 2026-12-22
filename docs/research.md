# Piano research log

Use this log to connect a listening observation to its sources, baseline revision, experiment, decision and remaining uncertainty. Keep recordings outside the build. Evidence about the response of one piano does not establish a target level for another.

## Earlier investigations

- [Simulation audit](audit.md) and [physical references](model.md#physical-references) cover hammer contact, the bridge, unisons, axial motion and radiation. The [solver description](model.md#what-the-solver-computes) links the model to further reading.
- [Bass transition](model.md#balance-at-the-wound-bass-break), [short treble strings](model.md#short-treble-strings) and [repeat strikes](model.md#repeated-notes-and-touch) document calibrations at those revisions.
- [Dry strikes](model.md#single-notes-at-the-bench), [action balance](model.md#action-balance-at-the-player) and [listening notes](progress.md#playing-from-the-bench) cover the earlier attack, release and undamped decay work. Older measurements refer to the versions described in those sections.

## 2026-12-22 · Upper-register touch and decay

Baseline `fd465f1`. At the bench, the highest notes stood out too easily and sounded plucked. The bass was a strength. The possible weakness in the middle was less certain. The two quiet strikes in the player's message had a strong component near 2.66 kHz, close to stretched E7. Use that pitch as a listening clue. The recording does not establish the MIDI velocity, playback gain or original sound pressure.

### Evidence and limits

- [Qu et al., ISMIR 2022, §§3 and 4.3](https://archives.ismir.net/ismir2022/paper/000112.pdf) recorded all pitches and velocities on two Yamaha Disklaviers with a fixed microphone, 300 ms holds and 1.3 s clips. Listeners compared nine pitches with A4. The grand in an anechoic chamber generally needed more velocity at higher pitches for comparable loudness. Results differed on the upright in a room. This informed the direction of the change. We did not obtain a controlled CFX recording or use their audio.
- [Goebl, 2003, Fig. 2.11](https://iwk.mdw.ac.at/goebl/papers/Goebl2003-Dissertation.pdf#page=44) compares peak pressure with hammer velocity by key. [Goebl and Bresin, Fig. 7](https://iwk.mdw.ac.at/goebl/papers/Goebl-Bresin_JASA2003_reproAccuracy.pdf#page=7) illustrates the mapping between MIDI and motion. Use equal MIDI velocities as reproducible inputs. They do not guarantee equal finger force, hammer speed or loudness.
- [University of Iowa, Steinway B](https://theremin.music.uiowa.edu/MISpiano.html) and [recording notes and usage terms](https://theremin.music.uiowa.edu/MIS.html). Compared isolated pp, mf and ff recordings on MIDI 84, 88, 89, 91, 93, 94, 96, 98, 100, 103 and 108. Auditioned selected pairs at similar early levels to hear the strike separately from level differences. The dynamics are performance markings. No mapping to an exact MIDI value is assumed. No reference recordings are packaged with openPS.
- [Yamaha on the front and rear duplex](https://www.yamaha.com/en/musical_instrument_guide/piano/mechanism/mechanism004.html) describes resonating segments beyond the speaking length. [Pfeifle, ASA presentation 4pMUa5](https://acousticalsociety.org/wp-content/uploads/2018/02/HI_full_program.pdf#page=410) discusses measurements of front duplex motion. Dimensions and offsets below are model estimates.
- Other libraries screened included [MAPS](https://zenodo.org/records/18160555) and [FreePats](https://freepats.zenvoid.org/Piano/acoustic-grand-piano.html). Neither was used for measurements or playback.

### Repeat the measurements

```sh
cargo run --release --offline --example diagnose -- --balance > target/balance.csv
cargo run --release --offline --example diagnose -- --releases
```

The first command produces 792 rows. Each row starts with a silent instrument, no pedals, Player, lid open, Room 0%, hardest felt and Volume 76%. It holds the key for 425 ms at 48 kHz. The six levels in dBFS are 10 log10 of the mean squared sample across both channels, referenced to amplitude 1. Column suffixes give the start and exclusive end in milliseconds from note-on. No per-note gain, room tail or release contributes. Compare matching key and velocity rows. To check ringing independently of level, subtract the 10–70 ms value from the later windows. The second command checks response after key release separately.

The acoustic comparison uses a different alignment. Locate the first 2 ms at least a tenth of the peak 10 ms RMS in the first second. Compare 70–190 and 180–300 ms against 8–70 ms from that point. E7 at velocity 70 in the baseline changed by +0.2 and −2.6 dB. The recorded mf E7 changed by −10.8 and −15.8 dB. Microphones, room, voicing and player differ. These are clues to the shape of the sound, not targets for a gain curve.
